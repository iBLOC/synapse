//! A workflow is also an agent — ADK 2.0's "unified node runtime".
//!
//! ADK 2.0 makes a bare agent and a whole graph run on the same engine.
//! `WorkflowAgent` is our bridge: it implements the existing
//! `crate::adk::agent::Agent` trait, so a workflow can be used wherever an
//! agent is expected — including as a node inside another workflow.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;

use crate::adk::agent::{Agent, AgentAction, AgentError, AgentEvent, AgentInput, AgentOutput, AgentResult, AgentStream, AgentStreamEvent, InterruptInfo, ResumeInfo};
use crate::adk::workflow::engine::{Checkpoint, EventSink, RunOutcome, Workflow};
use crate::adk::workflow::event::Event;
use crate::schema::Message;

/// Wrap a workflow so it can be driven through the `Agent` trait.
pub struct WorkflowAgent {
    workflow: Arc<Workflow>,
}

impl WorkflowAgent {
    pub fn new(workflow: Workflow) -> Self {
        Self {
            workflow: Arc::new(workflow),
        }
    }
    pub fn workflow(&self) -> &Workflow {
        &self.workflow
    }
}

/// Best-effort extraction of the text carried by a message.
fn message_text(message: &Message) -> String {
    let v = serde_json::to_value(message).unwrap_or(Value::Null);
    if let Some(content) = v.get("content") {
        if let Some(text) = content.as_str() {
            return text.to_string();
        }
        if let Some(text) = content.get("text").and_then(|t| t.as_str()) {
            return text.to_string();
        }
        if let Some(parts) = content.get("parts").and_then(|p| p.as_array()) {
            let joined: Vec<String> = parts
                .iter()
                .filter_map(|p| p.get("text").and_then(|t| t.as_str()).map(|s| s.to_string()))
                .collect();
            if !joined.is_empty() {
                return joined.join("");
            }
        }
    }
    v.to_string()
}

fn output_to_text(output: &Value) -> String {
    match output {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Map one ADK 2.0 node event onto the **1.x event vocabulary**.
///
/// ⚠️ **映射口径（诚实记账）**：2.0 的事件是**节点级**的（一次一个节点），
/// 而 1.x 的 `TokenDelta` 是**token 级**的 ⇒ ⇒ 这里把「节点的文本输出」映成
/// **一条** `TokenDelta` ⇒ ⇒ **粒度粗了，但没丢**。
/// ⇒ ⇒ 真正的 token 级增量要由 2.0 的 **agent/LLM 节点自己**往 sink 里吐。
fn map_workflow_event(agent: &str, evt: Event, step: usize) -> Vec<AgentStreamEvent> {
    let mut out = Vec::new();
    // A pause has no 1.x counterpart in the event bus — the runner reports it.
    if evt.requested_input.is_some() {
        return out;
    }
    out.push(AgentStreamEvent::StepTransition {
        agent: agent.to_string(),
        from: String::new(),
        // ⚠️ 节点身份走**官方**的 `nodeInfo.path`（官方没有 `node_id` 字段）
        //   ⇒ ⇒ `step` 用**事件序号**（1.x 的 `step` 本来就是「第几步」；
        //   官方把「第几次尝试」放在**运行记账**里，不在事件上）。
        to: evt.node_info.path.clone(),
        step,
    });
    if let Some(serde_json::Value::String(text)) = evt.output {
        if !text.is_empty() {
            out.push(AgentStreamEvent::TokenDelta {
                agent: agent.to_string(),
                delta: text,
            });
        }
    }
    out
}

#[async_trait]
impl Agent for WorkflowAgent {
    fn name(&self) -> String {
        self.workflow.name.clone()
    }

    fn description(&self) -> String {
        format!("workflow:{}", self.workflow.name)
    }

    async fn run(&self, input: AgentInput) -> AgentResult<AgentEvent> {
        let text = input
            .messages
            .first()
            .map(message_text)
            .unwrap_or_default();
        let outcome = self
            .workflow
            .run(serde_json::json!({ "input": text }))
            .await
            .map_err(|e| AgentError::Agent(e.to_string()))?;
        let agent_name = self.workflow.name.clone();
        match outcome {
            RunOutcome::Completed { output, .. } => Ok(AgentEvent {
                agent_name,
                output: AgentOutput {
                    message: Some(Message::assistant(output_to_text(&output))),
                    action: None,
                },
                error: None,
            }),
            RunOutcome::Interrupted {
                request, checkpoint, ..
            } => {
                let bytes = serde_json::to_vec(&checkpoint).unwrap_or_default();
                Ok(AgentEvent {
                    agent_name,
                    output: AgentOutput {
                        message: None,
                        action: Some(AgentAction {
                            exit: false,
                            transfer_to: None,
                            interrupted: Some(InterruptInfo {
                                message: request.message,
                                checkpoint: bytes,
                            }),
                        }),
                    },
                    error: None,
                })
            }
        }
    }

    /// Stream the workflow's events onto the **1.x event bus**.
    ///
    /// ⚠️ **这一格是「协议面能不能切到 ADK 2.0」的关键**：AG-UI／A2UI／A2A
    /// 三面消费的是 1.x 的 `AgentStreamEvent`（`adk::stream`）⇒ ⇒ 如果 2.0 的
    /// 工作流**只能**走 `run()`（trait 的默认实现会把整个 run 缓冲成**一条**
    /// 终事件）⇒ ⇒ 那三面切到 2.0 之后**流式就没了**（只剩一条终消息）
    /// ⇒ ⇒ 这一格把 2.0 的**节点事件**映射回 1.x 的事件词汇 ⇒ ⇒ 兼容。
    async fn stream_run(&self, input: AgentInput) -> AgentStream {
        let (writer, reader) = crate::stream::StreamReader::<AgentStreamEvent>::new(16);
        let workflow = self.workflow.clone();
        let agent_name = self.workflow.name.clone();
        tokio::spawn(async move {
            // The sink is **sync** ⇒ ⇒ it cannot await on the writer ⇒ ⇒ an
            // unbounded channel plus a forwarder task does the hand-off.
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<AgentStreamEvent>();
            let fwd_writer = writer.clone();
            let forwarder = tokio::spawn(async move {
                while let Some(ev) = rx.recv().await {
                    if !fwd_writer.send(ev).await {
                        break;
                    }
                }
            });
            let sink_tx = tx.clone();
            let sink_agent = agent_name.clone();
            let step = Arc::new(AtomicUsize::new(0));
            let sink: EventSink = Arc::new(move |evt| {
                let n = step.fetch_add(1, Ordering::SeqCst) + 1;
                for ev in map_workflow_event(&sink_agent, evt, n) {
                    let _ = sink_tx.send(ev);
                }
            });
            let text = input
                .messages
                .first()
                .map(message_text)
                .unwrap_or_default();
            let outcome = workflow
                .run_with_sink(serde_json::json!({ "input": text }), Some(sink))
                .await;
            match outcome {
                Ok(RunOutcome::Completed { output, .. }) => {
                    let _ = tx.send(AgentStreamEvent::Final {
                        agent: agent_name.clone(),
                        message: Message::assistant(output_to_text(&output)),
                    });
                }
                Ok(RunOutcome::Interrupted { request, .. }) => {
                    // ⚠️ **总线上有了暂停事件**：官方 `RequestInput` 原样上车
                    // ⇒ ⇒ 引擎在暂停那一刻填的那枚 `interruptId` 不再丢在
                    // 总线上 ⇒ ⇒ 消费者报出的 `Interrupt.id` 就是 resume
                    // 要带的那个 id（官方口径：resume entries 按 id 配对）。
                    // （以前只能表达成 `AgentError::Interrupted` ⇒ ⇒ 载荷
                    // 全丢 ⇒ ⇒ 协议面只能现编一枚 id。）
                    let _ = tx.send(AgentStreamEvent::Paused {
                        agent: agent_name.clone(),
                        request,
                    });
                }
                Err(e) => {
                    let _ = tx.send(AgentStreamEvent::Error {
                        agent: agent_name.clone(),
                        error: AgentError::Agent(e.to_string()),
                    });
                }
            }
            drop(tx);
            let _ = forwarder.await;
        });
        reader
    }

    async fn resume(&self, checkpoint: Vec<u8>, info: ResumeInfo) -> AgentResult<AgentEvent> {
        let parsed: Checkpoint = serde_json::from_slice(&checkpoint)
            .map_err(|e| AgentError::Agent(format!("invalid checkpoint: {e}")))?;
        // ⚠️ **带 id ⇒ ⇒ 按 id 配对**（官方 `ctx.ResumedInput(req.InterruptID)`
        //   ＝ 取**特定 id** 那条）⇒ ⇒ 配不上 ⇒ ⇒ **报错**，不许默默跑。
        //   不带 id ⇒ ⇒ 旧行为（不校验）——那是**没说要回答哪一次**的调用方。
        let outcome = match info.interrupt_id.as_deref() {
            Some(id) => self
                .workflow
                .resume_answering(parsed, id, serde_json::json!({ "input": info.user_input }))
                .await,
            None => {
                self.workflow
                    .resume(parsed, serde_json::json!({ "input": info.user_input }))
                    .await
            }
        }
        .map_err(|e| AgentError::Agent(e.to_string()))?;
        let agent_name = self.workflow.name.clone();
        match outcome {
            RunOutcome::Completed { output, .. } => Ok(AgentEvent {
                agent_name,
                output: AgentOutput {
                    message: Some(Message::assistant(output_to_text(&output))),
                    action: None,
                },
                error: None,
            }),
            RunOutcome::Interrupted {
                request, checkpoint, ..
            } => {
                let bytes = serde_json::to_vec(&checkpoint).unwrap_or_default();
                Ok(AgentEvent {
                    agent_name,
                    output: AgentOutput {
                        message: None,
                        action: Some(AgentAction {
                            exit: false,
                            transfer_to: None,
                            interrupted: Some(InterruptInfo {
                                message: request.message,
                                checkpoint: bytes,
                            }),
                        }),
                    },
                    error: None,
                })
            }
        }
    }
}
