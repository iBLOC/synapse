use crate::schema::Message;
use async_trait::async_trait;

// ⚠️ **P4a 刀（分期表记 2026-11-20；落地提交 `dc76107` 的作者日期是 2026-11-27）**：这一族原来还挂着 `react/`（GraphReAct 那一族）
// ⇒ ⇒ 它是旧 BSP 图引擎**唯一的**消费方 ⇒ ⇒ 随 `compose::graph` 一起退休
// ⇒ ⇒ **现在 `Agent` 那个 trait 在这里是独一份**（没有第二个 agent 运行时）。
pub use crate::adk::stream::{AgentStream, AgentStreamEvent};

pub type AgentResult<T> = Result<T, AgentError>;

#[derive(Debug, Clone, thiserror::Error)]
pub enum AgentError {
    #[error("agent error: {0}")]
    Agent(String),
    #[error("max iterations exceeded")]
    MaxIterationsExceeded,
    #[error("tool error: {0}")]
    ToolError(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("interrupted")]
    Interrupted,
}

pub struct AgentInput {
    pub messages: Vec<Message>,
    pub enable_streaming: bool,
}

pub struct AgentOutput {
    pub message: Option<Message>,
    pub action: Option<AgentAction>,
}

pub struct AgentAction {
    pub exit: bool,
    pub transfer_to: Option<String>,
    pub interrupted: Option<InterruptInfo>,
}

pub struct InterruptInfo {
    pub message: String,
    pub checkpoint: Vec<u8>,
}

pub struct AgentEvent {
    pub agent_name: String,
    pub output: AgentOutput,
    pub error: Option<AgentError>,
}

#[async_trait]
pub trait Agent: Send + Sync {
    fn name(&self) -> String;
    fn description(&self) -> String;

    async fn run(&self, input: AgentInput) -> AgentResult<AgentEvent>;

    /// Stream execution events. Default implementation buffers `run()` and
    /// emits a single terminal [`AgentStreamEvent::Final`] (or
    /// [`AgentStreamEvent::Error`]). Concrete agents with incremental output
    /// (e.g. `ChatModelAgent`) override for true token-level streaming.
    async fn stream_run(&self, input: AgentInput) -> AgentStream {
        let name = self.name();
        let agent_name = name.clone();
        let result = self.run(input).await;
        let (writer, reader) = crate::stream::StreamReader::<AgentStreamEvent>::new(8);
        tokio::spawn(async move {
            match result {
                Ok(event) => {
                    let _ = writer
                        .send(AgentStreamEvent::Final {
                            agent: agent_name,
                            message: event
                                .output
                                .message
                                .unwrap_or_else(|| Message::user("")),
                        })
                        .await;
                }
                Err(err) => {
                    let _ = writer
                        .send(AgentStreamEvent::Error {
                            agent: agent_name,
                            error: err,
                        })
                        .await;
                }
            }
        });
        reader
    }

    async fn resume(&self, checkpoint: Vec<u8>, info: ResumeInfo) -> AgentResult<AgentEvent>;
}

/// What the caller brings to a **resume** — the human's answer plus the
/// **id of the interrupt it answers**.
///
/// ⚠️ **为什么多一个 id 槽**：官方口径逐字（`workflow/state.go`）——
///   `NodeState.ResumedInputs` ＝ *「accumulates response payloads …
///   **keyed by its InterruptID**」*⇒ ⇒ **id 是配对的钥匙**⇒ ⇒ 官方
///   `ResumeEntry.interruptId` 逐字：*「The interrupt being answered.」*
///   ⇒ ⇒ 没有 id ⇒ ⇒ 「答的是哪一次」就丢了 ⇒ ⇒ 那种形状是
///   「**跑得像成功、其实答的不是那一次**」。
///
/// ⚠️ **`None` 的含义**：调用方**没有**要回答某一枚 interrupt（例如
///   旧客户端那条不带 id 的路）⇒ ⇒ 那时**不校验**（保持旧行为）⇒ ⇒
///   但**带了一个错的 id** ⇒ ⇒ **必须报错**（配不上 ⇒ ⇒ 别假装答对了）。
#[derive(Debug, Clone, Default)]
pub struct ResumeInfo {
    pub user_input: String,
    /// The **id of the interrupt** this answer is for (`None` ＝ 不指定).
    pub interrupt_id: Option<String>,
}
