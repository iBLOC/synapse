//! Real tests for the ADK 2.0 **event outlet** (`EventSink`) and for the
//! `WorkflowAgent`'s bridge onto the **1.x event bus**.
//!
//! ⚠️ **为什么这一族是「兼容性的判据」**：AG-UI／A2UI／A2A 三面消费的是 1.x 的
//! `AgentStreamEvent` ⇒ ⇒ 如果 2.0 的工作流**只能**走 `run()`（trait 的默认
//! 实现会把整个 run 缓冲成**一条**终事件）⇒ ⇒ 那三面切到 2.0 之后**流式就没了**
//! ⇒ ⇒ 所以这里量的不是「跑通了」，是「**事件是不是在 run 结束之前就出去了**」。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::Value;

use super::prelude::*;
use crate::adk::agent::{Agent, AgentError, AgentInput, AgentStreamEvent};
use crate::schema::Message;

fn text_node(name: &'static str, out: &'static str) -> Arc<dyn WorkflowNode> {
    Arc::new(FunctionNode::new(name, move |_ctx: NodeContext, _input: Value| async move {
        Ok(Value::String(out.to_string()))
    }))
}

#[tokio::test]
async fn sink_fires_while_the_run_is_still_going() {
    // The second node reads the flag the sink sets ⇒ ⇒ if the engine only
    // handed the events back at the end, the flag would still be false here.
    let flag = Arc::new(AtomicBool::new(false));
    let seen = Arc::new(Mutex::new(Vec::new()));

    let mut wf = Workflow::new("sink_mid_run");
    wf.add_node("a", text_node("a", "A"));
    let probe = flag.clone();
    wf.add_node(
        "b",
        Arc::new(FunctionNode::new("b", move |_ctx: NodeContext, _input: Value| {
            let probe = probe.clone();
            async move { Ok(Value::Bool(probe.load(Ordering::SeqCst))) }
        })),
    );
    wf.chain(&["a", "b"]);

    let sink_flag = flag.clone();
    let sink_seen = seen.clone();
    let sink: EventSink = Arc::new(move |evt| {
        sink_flag.store(true, Ordering::SeqCst);
        sink_seen.lock().unwrap().push(evt.node_info.path.clone());
    });

    let outcome = wf
        .run_with_sink(Value::String("in".into()), Some(sink))
        .await
        .expect("run");
    match outcome {
        RunOutcome::Completed { output, .. } => assert_eq!(
            output,
            Value::Bool(true),
            "the sink must fire BEFORE the next node runs"
        ),
        other => panic!("expected completed, got {other:?}"),
    }
    assert_eq!(
        seen.lock().unwrap().clone(),
        vec!["a".to_string(), "b".to_string()],
        "the sink must see every node event, in order"
    );
}

#[tokio::test]
async fn workflow_agent_stream_is_not_one_buffered_final_event() {
    let mut wf = Workflow::new("stream_agent");
    wf.add_node("a", text_node("a", "hello"));
    let agent = WorkflowAgent::new(wf);

    let mut stream = agent
        .stream_run(AgentInput {
            messages: vec![Message::user("hi")],
            enable_streaming: true,
        })
        .await;

    let mut events = Vec::new();
    while let Some(ev) = stream.next().await {
        events.push(ev);
    }
    assert!(
        events.len() >= 2,
        "the stream must carry more than the terminal event: {events:?}"
    );
    assert!(
        matches!(events.last(), Some(AgentStreamEvent::Final { .. })),
        "the last event must be the terminal one: {events:?}"
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AgentStreamEvent::StepTransition { .. })),
        "the node progress must reach the 1.x bus: {events:?}"
    );
}

#[tokio::test]
async fn workflow_agent_stream_carries_the_node_text_as_a_delta() {
    let mut wf = Workflow::new("stream_delta");
    wf.add_node("a", text_node("a", "hello"));
    let agent = WorkflowAgent::new(wf);

    let mut stream = agent
        .stream_run(AgentInput {
            messages: vec![Message::user("hi")],
            enable_streaming: true,
        })
        .await;
    let mut events = Vec::new();
    while let Some(ev) = stream.next().await {
        events.push(ev);
    }
    let deltas: Vec<String> = events
        .iter()
        .filter_map(|e| match e {
            AgentStreamEvent::TokenDelta { delta, .. } => Some(delta.clone()),
            _ => None,
        })
        .collect();
    assert!(
        deltas.iter().any(|d| d.contains("hello")),
        "the node text must reach the 1.x bus as a delta: {deltas:?}"
    );
}

#[tokio::test]
async fn workflow_agent_stream_reports_a_pause_as_paused_with_the_engine_id() {
    let mut wf = Workflow::new("stream_pause");
    wf.add_node(
        "gate",
        Arc::new(FunctionNode::new("gate", |_ctx: NodeContext, _input: Value| async move {
            Err(WorkflowError::Interrupt(RequestInput::new("approve?")))
        })),
    );
    let agent = WorkflowAgent::new(wf);

    let mut stream = agent
        .stream_run(AgentInput {
            messages: vec![Message::user("hi")],
            enable_streaming: true,
        })
        .await;
    let mut events = Vec::new();
    while let Some(ev) = stream.next().await {
        events.push(ev);
    }
    // ⚠️ **暂停必须带着官方 `RequestInput` 上车**（不是裸 `Interrupted`）：
    //   引擎填的那枚 `interruptId` 得能流到消费者 ⇒ ⇒ 否则协议面只能现编。
    let last = events.last().expect("the stream must end with a terminal event");
    match last {
        AgentStreamEvent::Paused { request, .. } => {
            assert!(
                !request.interrupt_id.is_empty(),
                "引擎填的那枚 interruptId 必须跟着事件走: {request:?}"
            );
            assert_eq!(request.message, "approve?", "要问人的那句话原样带出");
        }
        other => panic!(
            "a pause must ride the bus as Paused (not an error, not a success): {other:?}"
        ),
    }
    assert!(
        !events.iter().any(|ev| matches!(
            ev,
            AgentStreamEvent::Error {
                error: AgentError::Interrupted,
                ..
            }
        )),
        "裸 `Interrupted` 不许再出现在流上（载荷全丢的那条旧路）"
    );
}
