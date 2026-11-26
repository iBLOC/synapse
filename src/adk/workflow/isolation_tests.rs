//! Isolation (`isolationScope`) — ADK 2.0's parallel-branch isolation.
//!
//! ADK 2.0 (Go 2.0 announcement, verbatim): *"isolate parallel branches so
//! one branch's chatter never leaks into another's LLM prompt history"*.

use super::engine::{IsolationMode, RunOutcome, Workflow};
use super::node::{FunctionNode, JoinNode, NodeContext, WorkflowNode};
use serde_json::Value;
use std::sync::Arc;

/// A node that writes one key into the workflow state.
fn writer(name: &str, key: &'static str, value: &'static str) -> Arc<dyn WorkflowNode> {
    Arc::new(FunctionNode::new(
        name,
        move |ctx: NodeContext, _input: Value| {
            let key = key.to_string();
            let value = Value::String(value.to_string());
            async move {
                ctx.state_set(key, value.clone());
                Ok(value)
            }
        },
    ))
}

/// A node that reads one key from the workflow state (null when absent).
fn reader(name: &str, key: &'static str) -> Arc<dyn WorkflowNode> {
    Arc::new(FunctionNode::new(
        name,
        move |ctx: NodeContext, _input: Value| {
            let key = key.to_string();
            async move { Ok(ctx.state_get(&key).unwrap_or(Value::Null)) }
        },
    ))
}

/// A node that reads two keys and returns them as an object.
fn reader2(name: &str, a: &'static str, b: &'static str) -> Arc<dyn WorkflowNode> {
    Arc::new(FunctionNode::new(
        name,
        move |ctx: NodeContext, _input: Value| {
            let a = a.to_string();
            let b = b.to_string();
            async move {
                Ok(serde_json::json!({
                    "a": ctx.state_get(&a).unwrap_or(Value::Null),
                    "b": ctx.state_get(&b).unwrap_or(Value::Null),
                }))
            }
        },
    ))
}

/// START fans out into two branches; each branch writes its own key and then
/// reads the **other** branch's key — that read is the isolation probe.
fn fanout_workflow(isolation: IsolationMode) -> Workflow {
    let mut wf = Workflow::new("isolation_demo");
    wf.with_isolation(isolation);
    wf.add_node("a_write", writer("a_write", "a", "1"));
    wf.add_node("b_write", writer("b_write", "b", "2"));
    wf.add_node("a_read", reader("a_read", "b"));
    wf.add_node("b_read", reader("b_read", "a"));
    wf.add_node("join", Arc::new(JoinNode::new("join")));
    wf.entry("a_write");
    wf.entry("b_write");
    wf.link("a_write", "a_read");
    wf.link("b_write", "b_read");
    wf.link("a_read", "join");
    wf.link("b_read", "join");
    wf
}

async fn output_of(wf: &Workflow) -> Value {
    match wf.run(Value::Null).await.expect("run") {
        RunOutcome::Completed { output, .. } => output,
        other => panic!("expected completion, got {other:?}"),
    }
}

#[tokio::test]
async fn branch_isolation_hides_a_sibling_branch_write() {
    let wf = fanout_workflow(IsolationMode::Branch);
    let out = output_of(&wf).await;
    assert_eq!(
        out["a_read"],
        Value::Null,
        "the a branch must not see the b branch's write"
    );
    assert_eq!(
        out["b_read"],
        Value::Null,
        "the b branch must not see the a branch's write"
    );
}

#[tokio::test]
async fn shared_mode_lets_a_sibling_branch_write_leak() {
    let wf = fanout_workflow(IsolationMode::Shared);
    let out = output_of(&wf).await;
    assert_eq!(out["a_read"], Value::String("2".into()));
    assert_eq!(out["b_read"], Value::String("1".into()));
}

#[tokio::test]
async fn join_merges_the_branch_states_into_the_parent_scope() {
    let mut wf = fanout_workflow(IsolationMode::Branch);
    wf.add_node("final", reader2("final", "a", "b"));
    wf.link("join", "final");
    let out = output_of(&wf).await;
    assert_eq!(
        out["a"],
        Value::String("1".into()),
        "the join must merge the a branch's write into the parent scope"
    );
    assert_eq!(
        out["b"],
        Value::String("2".into()),
        "the join must merge the b branch's write into the parent scope"
    );
}

#[tokio::test]
async fn events_report_the_isolation_scope() {
    let wf = fanout_workflow(IsolationMode::Branch);
    let outcome = wf.run(Value::Null).await.expect("run");
    let RunOutcome::Completed { events, .. } = outcome else {
        panic!("expected completion");
    };
    let scope_of = |node: &str| {
        events
            .iter()
            .find(|e| e.node_info.path == node)
            .and_then(|e| e.isolation_scope.clone())
    };
    let a = scope_of("a_write").expect("a_write must report a scope");
    let b = scope_of("b_write").expect("b_write must report a scope");
    assert_ne!(a, b, "two parallel branches must live in different scopes");
    assert_eq!(
        scope_of("join").as_deref(),
        Some("root"),
        "the join runs in the parent scope"
    );
}

#[tokio::test]
async fn shared_mode_reports_no_isolation_scope() {
    let wf = fanout_workflow(IsolationMode::Shared);
    let outcome = wf.run(Value::Null).await.expect("run");
    let RunOutcome::Completed { events, .. } = outcome else {
        panic!("expected completion");
    };
    assert!(
        events.iter().all(|e| e.isolation_scope.is_none()),
        "shared mode has no scopes to report"
    );
}
