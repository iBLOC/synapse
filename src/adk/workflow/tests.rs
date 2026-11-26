//! Real tests for the ADK 2.0 workflow engine.
//!
//! These are behavioural tests: they assert what the engine *does*, not what
//! it looks like. The routing tests are the regression guard for the bug the
//! old `compose::graph` engine had — both branches of a router ran.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;

use super::prelude::*;
use crate::adk::agent::{Agent, AgentInput, AgentOutput};
use crate::schema::Message;

fn log() -> Arc<Mutex<Vec<String>>> {
    Arc::new(Mutex::new(Vec::new()))
}

fn fn_node(name: &'static str, log: Arc<Mutex<Vec<String>>>, out: &'static str) -> Arc<dyn WorkflowNode> {
    Arc::new(FunctionNode::new(name, move |_ctx: NodeContext, _input: Value| {
        let log = log.clone();
        async move {
            log.lock().unwrap().push(name.to_string());
            Ok(Value::String(out.to_string()))
        }
    }))
}

fn router(route: &'static str) -> Arc<dyn WorkflowNode> {
    Arc::new(RouterNode::new("router", move |_ctx: NodeContext, _input: Value| async move {
        Ok((Value::Null, vec![route.to_string()]))
    }))
}

fn completed(output: Value, events: Vec<Event>) -> Value {
    let _ = events;
    output
}

#[tokio::test]
async fn chain_passes_output_downstream() {
    let log = log();
    let mut wf = Workflow::new("chain");
    wf.add_node("a", fn_node("a", log.clone(), "A"));
    wf.add_node("b", fn_node("b", log.clone(), "B"));
    wf.add_node("c", fn_node("c", log.clone(), "C"));
    wf.chain(&["a", "b", "c"]);

    let outcome = wf.run(Value::String("in".into())).await.expect("run");
    match outcome {
        RunOutcome::Completed { output, .. } => assert_eq!(output, Value::String("C".into())),
        other => panic!("expected completed, got {other:?}"),
    }
    let ran = log.lock().unwrap().clone();
    assert_eq!(ran, vec!["a", "b", "c"], "chain must run in order");
}

#[tokio::test]
async fn routing_activates_only_the_matching_branch() {
    let log = log();
    let mut wf = Workflow::new("routing");
    wf.add_node("router", router("BUG"));
    wf.add_node("bug", fn_node("bug", log.clone(), "bug"));
    wf.add_node("other", fn_node("other", log.clone(), "other"));
    wf.route(
        "router",
        vec![
            (Route::string("BUG"), "bug"),
            (Route::string("OTHER"), "other"),
        ],
    );

    let outcome = wf.run(Value::Null).await.expect("run");
    let output = match outcome {
        RunOutcome::Completed { output, .. } => output,
        other => panic!("expected completed, got {other:?}"),
    };
    assert_eq!(output, Value::String("bug".into()));
    let ran = log.lock().unwrap().clone();
    assert_eq!(
        ran,
        vec!["bug".to_string()],
        "only the matching branch may run — the losing branch must be skipped"
    );
}

#[tokio::test]
async fn default_route_catches_unmatched_values() {
    let log = log();
    let mut wf = Workflow::new("default-route");
    wf.add_node("router", router("WHATEVER"));
    wf.add_node("known", fn_node("known", log.clone(), "known"));
    wf.add_node("fallback", fn_node("fallback", log.clone(), "fallback"));
    wf.route("router", vec![(Route::string("BUG"), "known")]);
    wf.default_route("router", "fallback");

    let outcome = wf.run(Value::Null).await.expect("run");
    let output = match outcome {
        RunOutcome::Completed { output, .. } => output,
        other => panic!("expected completed, got {other:?}"),
    };
    assert_eq!(output, Value::String("fallback".into()));
    let ran = log.lock().unwrap().clone();
    assert_eq!(ran, vec!["fallback".to_string()]);
}

#[tokio::test]
async fn multi_route_dispatches_to_every_matching_branch() {
    let log = log();
    let mut wf = Workflow::new("multi-route");
    wf.add_node(
        "router",
        Arc::new(RouterNode::new("router", |_ctx: NodeContext, _input: Value| async move {
            Ok((
                Value::Null,
                vec!["A".to_string(), "B".to_string()],
            ))
        })),
    );
    wf.add_node("a", fn_node("a", log.clone(), "A"));
    wf.add_node("b", fn_node("b", log.clone(), "B"));
    wf.add_node("join", Arc::new(JoinNode::new("join")));
    wf.route(
        "router",
        vec![
            (Route::string("A"), "a"),
            (Route::string("B"), "b"),
        ],
    );
    wf.link("a", "join");
    wf.link("b", "join");

    let outcome = wf.run(Value::Null).await.expect("run");
    let output = match outcome {
        RunOutcome::Completed { output, .. } => output,
        other => panic!("expected completed, got {other:?}"),
    };
    let mut ran = log.lock().unwrap().clone();
    ran.sort();
    assert_eq!(ran, vec!["a".to_string(), "b".to_string()]);
    let merged = output.as_object().expect("join output is a map");
    assert_eq!(merged.get("a").and_then(|v| v.as_str()), Some("A"));
    assert_eq!(merged.get("b").and_then(|v| v.as_str()), Some("B"));
}

#[tokio::test]
async fn retry_policy_retries_until_success() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let seen_attempt = Arc::new(AtomicUsize::new(0));
    let (a, s) = (attempts.clone(), seen_attempt.clone());
    let mut node = FunctionNode::new("flaky", move |ctx: NodeContext, _input: Value| {
        let a = a.clone();
        let s = s.clone();
        async move {
            let n = a.fetch_add(1, Ordering::SeqCst) + 1;
            s.store(ctx.attempt as usize, Ordering::SeqCst);
            if n < 3 {
                return Err(WorkflowError::NodeFailed {
                    node: "flaky".into(),
                    message: format!("boom {n}"),
                });
            }
            Ok(Value::String("ok".into()))
        }
    });
    node.config_mut()
        .with_retry_config(RetryConfig::new(3).with_initial_delay(Duration::from_millis(1)));
    let mut wf = Workflow::new("retry");
    wf.add_node("flaky", Arc::new(node));
    let outcome = wf.run(Value::Null).await.expect("run");
    let output = completed(
        match outcome {
            RunOutcome::Completed { output, .. } => output,
            other => panic!("expected completed, got {other:?}"),
        },
        Vec::new(),
    );
    assert_eq!(output, Value::String("ok".into()));
    assert_eq!(attempts.load(Ordering::SeqCst), 3);
    assert_eq!(seen_attempt.load(Ordering::SeqCst), 3, "ctx.attempt must count retries");
}

#[tokio::test]
async fn retry_policy_exhausted_returns_the_error() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let a = attempts.clone();
    let mut node = FunctionNode::new("always-fails", move |_ctx: NodeContext, _input: Value| {
        let a = a.clone();
        async move {
            a.fetch_add(1, Ordering::SeqCst);
            Err(WorkflowError::NodeFailed {
                node: "always-fails".into(),
                message: "boom".into(),
            })
        }
    });
    node.config_mut()
        .with_retry_config(RetryConfig::new(2).with_initial_delay(Duration::from_millis(1)));
    let mut wf = Workflow::new("retry-exhausted");
    wf.add_node("always-fails", Arc::new(node));
    let err = wf.run(Value::Null).await.expect_err("must fail");
    assert!(matches!(err, WorkflowError::NodeFailed { .. }), "got {err:?}");
    assert_eq!(attempts.load(Ordering::SeqCst), 2, "max_attempts is the total");
}

#[tokio::test]
async fn node_timeout_fails_the_node() {
    let mut node = FunctionNode::new("slow", |_ctx: NodeContext, _input: Value| async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        Ok(Value::String("late".into()))
    });
    node.config_mut().with_timeout(Duration::from_millis(30));
    let mut wf = Workflow::new("timeout");
    wf.add_node("slow", Arc::new(node));
    let err = wf.run(Value::Null).await.expect_err("must time out");
    match err {
        WorkflowError::Timeout { node, .. } => assert_eq!(node, "slow"),
        other => panic!("expected timeout, got {other:?}"),
    }
}

#[tokio::test]
async fn human_node_interrupts_and_handoff_resumes() {
    let log = log();
    let mut wf = Workflow::new("hitl");
    wf.add_node("ask", Arc::new(HumanNode::new("ask", "Enter a number:")));
    wf.add_node("after", fn_node("after", log.clone(), "after"));
    wf.chain(&["ask", "after"]);

    let outcome = wf.run(Value::Null).await.expect("run");
    let checkpoint = match outcome {
        RunOutcome::Interrupted {
            request, checkpoint, ..
        } => {
            assert_eq!(request.message, "Enter a number:");
            checkpoint
        }
        other => panic!("expected interrupted, got {other:?}"),
    };
    assert!(log.lock().unwrap().is_empty(), "downstream must not run yet");

    let outcome = wf
        .resume(checkpoint, Value::String("42".into()))
        .await
        .expect("resume");
    let output = match outcome {
        RunOutcome::Completed { output, .. } => output,
        other => panic!("expected completed, got {other:?}"),
    };
    assert_eq!(output, Value::String("after".into()));
}

#[tokio::test]
async fn handoff_delivers_the_human_reply_to_the_next_node() {
    let mut wf = Workflow::new("hitl-value");
    let seen = Arc::new(Mutex::new(Value::Null));
    let s = seen.clone();
    wf.add_node(
        "ask",
        Arc::new(HumanNode::new("ask", "Enter a number:")),
    );
    wf.add_node(
        "after",
        Arc::new(FunctionNode::new("after", move |_ctx: NodeContext, input: Value| {
            let s = s.clone();
            async move {
                *s.lock().unwrap() = input.clone();
                Ok(input)
            }
        })),
    );
    wf.chain(&["ask", "after"]);

    let outcome = wf.run(Value::Null).await.expect("run");
    let checkpoint = match outcome {
        RunOutcome::Interrupted { checkpoint, .. } => checkpoint,
        other => panic!("expected interrupted, got {other:?}"),
    };
    let outcome = wf
        .resume(checkpoint, Value::String("42".into()))
        .await
        .expect("resume");
    match outcome {
        RunOutcome::Completed { output, .. } => assert_eq!(output, Value::String("42".into())),
        other => panic!("expected completed, got {other:?}"),
    }
    assert_eq!(*seen.lock().unwrap(), Value::String("42".into()));
}

#[tokio::test]
async fn dynamic_node_skips_children_that_already_finished() {
    let child_runs = Arc::new(AtomicUsize::new(0));
    let c = child_runs.clone();
    let mut wf = Workflow::new("dynamic");
    wf.add_node(
        "child",
        Arc::new(FunctionNode::new("child", move |_ctx: NodeContext, _input: Value| {
            let c = c.clone();
            async move {
                c.fetch_add(1, Ordering::SeqCst);
                Ok(Value::String("child-out".into()))
            }
        })),
    );
    wf.add_node(
        "orchestrator",
        Arc::new(DynamicNode::new("orchestrator", |mut ctx: DynamicCtx| async move {
            let first = ctx.run_node("child", Value::String("x".into())).await?;
            let second = ctx.run_node("child", Value::String("x".into())).await?;
            assert_eq!(first, second);
            Ok(Value::String("done".into()))
        })),
    );
    // The child is only ever called by the orchestrator — it must not be
    // treated as a top-level entry node.
    wf.entry("orchestrator");

    let outcome = wf.run(Value::Null).await.expect("run");
    match outcome {
        RunOutcome::Completed { output, .. } => assert_eq!(output, Value::String("done".into())),
        other => panic!("expected completed, got {other:?}"),
    }
    assert_eq!(
        child_runs.load(Ordering::SeqCst),
        1,
        "a finished child must be replayed, not re-run"
    );
}

#[tokio::test]
async fn state_is_shared_between_nodes() {
    let mut wf = Workflow::new("state");
    wf.add_node(
        "writer",
        Arc::new(FunctionNode::new("writer", |ctx: NodeContext, _input: Value| async move {
            ctx.state_set("k", Value::String("v".into()));
            Ok(Value::Null)
        })),
    );
    let seen = Arc::new(Mutex::new(Value::Null));
    let s = seen.clone();
    wf.add_node(
        "reader",
        Arc::new(FunctionNode::new("reader", move |ctx: NodeContext, _input: Value| {
            let s = s.clone();
            async move {
                let v = ctx.state_get("k").unwrap_or(Value::Null);
                *s.lock().unwrap() = v.clone();
                Ok(v)
            }
        })),
    );
    wf.chain(&["writer", "reader"]);

    let outcome = wf.run(Value::Null).await.expect("run");
    match outcome {
        RunOutcome::Completed { output, .. } => assert_eq!(output, Value::String("v".into())),
        other => panic!("expected completed, got {other:?}"),
    }
    assert_eq!(*seen.lock().unwrap(), Value::String("v".into()));
}

#[tokio::test]
async fn temp_state_keys_are_dropped_at_the_end_of_a_run() {
    let state = WorkflowState::new();
    state.set("temp:scratch", Value::String("x".into()));
    state.set("keep", Value::String("y".into()));
    assert!(WorkflowState::is_temp("temp:scratch"));
    state.clear_temp();
    assert!(state.get("temp:scratch").is_none());
    assert!(state.get("keep").is_some());
}

#[tokio::test]
async fn several_running_terminals_are_an_error_not_a_coin_flip() {
    let log = log();
    let mut wf = Workflow::new("ambiguous");
    wf.add_node("a", fn_node("a", log.clone(), "A"));
    wf.add_node("b", fn_node("b", log.clone(), "B"));
    let err = wf.run(Value::Null).await.expect_err("must be ambiguous");
    match err {
        WorkflowError::AmbiguousTerminal(nodes) => {
            let mut sorted = nodes.clone();
            sorted.sort();
            assert_eq!(sorted, vec!["a".to_string(), "b".to_string()]);
        }
        other => panic!("expected ambiguous terminals, got {other:?}"),
    }
}

#[tokio::test]
async fn cycles_are_reported_as_deadlock() {
    let log = log();
    let mut wf = Workflow::new("cycle");
    wf.add_node("a", fn_node("a", log.clone(), "A"));
    wf.add_node("b", fn_node("b", log.clone(), "B"));
    wf.link("a", "b");
    wf.link("b", "a");
    let err = wf.run(Value::Null).await.expect_err("must deadlock");
    assert!(matches!(err, WorkflowError::Deadlock(_)), "got {err:?}");
}

#[tokio::test]
async fn workflow_agent_runs_a_workflow_through_the_agent_trait() {
    let mut wf = Workflow::new("wf-agent");
    wf.add_node(
        "echo",
        Arc::new(FunctionNode::new("echo", |_ctx: NodeContext, input: Value| async move {
            Ok(Value::String(format!(
                "echo:{}",
                input.get("input").and_then(|v| v.as_str()).unwrap_or("")
            )))
        })),
    );
    let agent = WorkflowAgent::new(wf);
    let event = agent
        .run(AgentInput {
            messages: vec![Message::user("hi")],
            enable_streaming: false,
        })
        .await
        .expect("agent run");
    let AgentOutput { message, .. } = event.output;
    let rendered = message
        .map(|m| serde_json::to_string(&m).unwrap_or_default())
        .unwrap_or_default();
    assert!(rendered.contains("echo:"), "got {rendered}");
}

#[tokio::test]
async fn workflow_agent_reports_a_pause_as_an_interrupt() {
    let mut wf = Workflow::new("wf-agent-hitl");
    wf.add_node("ask", Arc::new(HumanNode::new("ask", "need input")));
    let agent = WorkflowAgent::new(wf);
    let event = agent
        .run(AgentInput {
            messages: vec![Message::user("hi")],
            enable_streaming: false,
        })
        .await
        .expect("agent run");
    let action = event.output.action.expect("must be interrupted");
    let interrupt = action.interrupted.expect("must carry the interrupt");
    assert_eq!(interrupt.message, "need input");
    assert!(!interrupt.checkpoint.is_empty(), "checkpoint must be carried");
}

// ── 暂停的**回答按 id 配对**（官方 `ctx.ResumedInput(id)` 那一族）────────
//
// ⚠️ **为什么这一族存在**：官方口径逐字（`workflow/state.go`）——
//   `NodeState.ResumedInputs` ＝ *「accumulates response payloads …
//   **keyed by its InterruptID**」*⇒ ⇒ **id 是配对的钥匙**⇒ ⇒ 回答一枚
//   **别的**提问 ⇒ ⇒ 配不回对 ⇒ ⇒ 不许默默跑下去（那会「跑得像成功、
//   其实答的不是那一次」）。

/// 跑一次暂停 ⇒ ⇒ 拿到那次提问的 checkpoint 与它等的那枚 id。
async fn paused_checkpoint(wf: &Workflow) -> (Checkpoint, String) {
    let outcome = wf.run(Value::Null).await.expect("run");
    match outcome {
        RunOutcome::Interrupted {
            request, checkpoint, ..
        } => {
            assert!(
                !request.interrupt_id.is_empty(),
                "引擎必须填一枚 id（官方口径：留空 ⇒ 引擎填新 UUID）"
            );
            (checkpoint, request.interrupt_id)
        }
        other => panic!("expected interrupted, got {other:?}"),
    }
}

/// 答**那一枚** id ⇒ ⇒ 续跑成功。
#[tokio::test]
async fn an_answer_carrying_the_pending_id_resumes_the_run() {
    let mut wf = Workflow::new("hitl-paired");
    wf.add_node("ask", Arc::new(HumanNode::new("ask", "Enter a number:")));
    wf.add_node("after", fn_node("after", log(), "after"));
    wf.chain(&["ask", "after"]);

    let (checkpoint, id) = paused_checkpoint(&wf).await;
    let outcome = wf
        .resume_answering(checkpoint, &id, Value::String("42".into()))
        .await
        .expect("配得上 ⇒ ⇒ 续跑成功");
    match outcome {
        RunOutcome::Completed { output, .. } => assert_eq!(output, Value::String("after".into())),
        other => panic!("expected completed, got {other:?}"),
    }
}

/// 答**别的** id ⇒ ⇒ **明确报错**（不许默默跑完 ⇒ ⇒ 那会「假装答对了」）。
#[tokio::test]
async fn an_answer_carrying_a_different_id_is_refused() {
    let mut wf = Workflow::new("hitl-mismatch");
    wf.add_node("ask", Arc::new(HumanNode::new("ask", "Enter a number:")));
    wf.add_node("after", fn_node("after", log(), "after"));
    wf.chain(&["ask", "after"]);

    let (checkpoint, id) = paused_checkpoint(&wf).await;
    let err = wf
        .resume_answering(checkpoint, "some-other-interrupt-id", Value::String("42".into()))
        .await
        .expect_err("配不上的 id 必须报错");
    match err {
        WorkflowError::InterruptIdMismatch { given, expected } => {
            assert_eq!(given, "some-other-interrupt-id");
            assert_eq!(expected, id, "诊断必须说清「在等的是哪一枚」");
        }
        other => panic!("expected InterruptIdMismatch, got {other:?}"),
    }
}

/// 空 id ⇒ ⇒ 同样配不上（官方 `ResumeEntry.interruptId` 是**必填**）。
#[tokio::test]
async fn an_answer_carrying_no_id_is_refused() {
    let mut wf = Workflow::new("hitl-empty-id");
    wf.add_node("ask", Arc::new(HumanNode::new("ask", "Enter a number:")));
    wf.add_node("after", fn_node("after", log(), "after"));
    wf.chain(&["ask", "after"]);

    let (checkpoint, _) = paused_checkpoint(&wf).await;
    let err = wf
        .resume_answering(checkpoint, "", Value::String("42".into()))
        .await
        .expect_err("空 id 必须报错");
    assert!(
        matches!(err, WorkflowError::InterruptIdMismatch { .. }),
        "expected InterruptIdMismatch, got {err:?}"
    );
}

/// ⚠️ **旧路不许被这一刀改掉**：不带 id 的续跑（没说要回答哪一次）⇒ ⇒
/// **照旧能跑**（那是既有行为，不是本刀该改的东西）。
#[tokio::test]
async fn a_resume_without_an_id_still_works() {
    let mut wf = Workflow::new("hitl-no-id");
    wf.add_node("ask", Arc::new(HumanNode::new("ask", "Enter a number:")));
    wf.add_node("after", fn_node("after", log(), "after"));
    wf.chain(&["ask", "after"]);

    let (checkpoint, _) = paused_checkpoint(&wf).await;
    let outcome = wf
        .resume(checkpoint, Value::String("42".into()))
        .await
        .expect("不带 id ⇒ ⇒ 旧行为照旧");
    assert!(matches!(outcome, RunOutcome::Completed { .. }));
}
