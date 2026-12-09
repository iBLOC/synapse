//! **ADK 2.0 的 workflow 运行时** —— 本仓的可执行事实源之一。
//!
//! ## 为什么要有这个示例
//!
//! ⚠️ ADK 2.0 那一族（`synapse::adk::workflow`）是本仓**唯一**的 agent 运行时
//!   （旧的 BSP 图引擎一族已随 P4a 刀整体退休）⇒ ⇒ 但 `examples/` 里
//!   **一个**能跑它的例子都没有 ⇒ ⇒ 「对外说支持」与「能跑起来」之间
//!   **没有那道桥**。
//! ⇒ ⇒ 这个示例把那座桥补上：**零依赖、零网络、零模型** ⇒ ⇒
//!   `cargo run --example adk2_workflow` 直接就能跑完。
//!
//! ## 它演示什么（逐条对着 ADK 2.0 的官方语义）
//!
//! · **路由真生效** —— 节点发出路由值，只有命中的那条边被激活
//!   （旧引擎的病灶：两个分支全跑）。
//! · **节点级重试** —— `RetryConfig` 挂在节点上，不是挂在整张图上。
//! · **HITL 暂停与恢复** —— 人工节点把图**暂停**，`interruptId` 把
//!   「这次提问」与「这次回答」配对；**配不上就报错**。
//! · **官方事件形状** —— 线上字段名是官方那一份（`nodeInfo`／`invocationId`／
//!   `actions` …），不是我们自造的那一套。
//!
//! ## 跑法
//!
//! ```bash
//! cargo run --example adk2_workflow
//! ```
//!
//! ⚠️ **不需要任何 key** ⇒ ⇒ CI 可跑（`cargo build --examples` 编译它）。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::Value;

use synapse::adk::workflow::prelude::*;

/// 一个**会失败两次才成功**的节点 —— 用来演示节点级重试。
///
/// ⚠️ 重试挂在**节点**上（`RetryConfig`）⇒ ⇒ 不是整张图重跑。
async fn flaky_node(_ctx: NodeContext, _input: Value) -> Result<Value, WorkflowError> {
    static ATTEMPTS: AtomicUsize = AtomicUsize::new(0);
    let n = ATTEMPTS.fetch_add(1, Ordering::SeqCst) + 1;
    println!("  [flaky] 第 {n} 次尝试");
    if n < 3 {
        Err(WorkflowError::NodeFailed {
            node: "flaky".to_string(),
            message: "transient failure (on purpose)".to_string(),
        })
    } else {
        Ok(Value::String("FLAKY_OK".to_string()))
    }
}

/// 一个**发路由值**的节点 —— 演示「路由真生效」。
async fn router_node(_ctx: NodeContext, _input: Value) -> Result<(Value, Vec<String>), WorkflowError> {
    Ok((Value::Null, vec!["BUG".to_string()]))
}

/// 一个只记名字的普通节点。
async fn named_node(name: &'static str, _ctx: NodeContext, _input: Value) -> Result<Value, WorkflowError> {
    Ok(Value::String(name.to_string()))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // ── 场景一：路由 ＋ 重试 ────────────────────────────────────────
    println!("=== 场景一：路由真生效 ＋ 节点级重试 ===");
    let mut wf = Workflow::new("adk2-demo");
    wf.with_invocation_id("demo-invocation-1");
    wf.add_node(
        "router",
        Arc::new(RouterNode::new("router", |ctx, input| router_node(ctx, input))),
    );
    let mut flaky = FunctionNode::new("flaky", |ctx, input| flaky_node(ctx, input));
    flaky.config_mut().with_retry_config(
        RetryConfig::new(3).with_initial_delay(std::time::Duration::from_millis(20)),
    );
    wf.add_node("flaky", Arc::new(flaky));
    wf.add_node(
        "bug",
        Arc::new(FunctionNode::new("bug", |ctx, input| named_node("BUG", ctx, input))),
    );
    wf.add_node(
        "other",
        Arc::new(FunctionNode::new("other", |ctx, input| named_node("OTHER", ctx, input))),
    );
    wf.route(
        "router",
        vec![
            (Route::string("BUG"), "flaky"),
            (Route::string("OTHER"), "other"),
        ],
    );
    wf.link("flaky", "bug");

    let outcome = wf.run(Value::Null).await?;
    match outcome {
        RunOutcome::Completed { output, events } => {
            println!("  输出：{output}");
            println!("  事件数：{}", events.len());
            // ⚠️ 线上字段名是**官方那一份** ⇒ ⇒ 这里能直接看到
            //   `invocationId`／`nodeInfo`／`actions`。
            if let Some(first) = events.first() {
                let json = serde_json::to_value(first)?;
                println!("  首条事件的字段：{:?}", json.as_object().map(|o| o.keys().collect::<Vec<_>>()));
            }
        }
        RunOutcome::Interrupted { .. } => {
            println!("  （不该走到这里：这一段没有人工节点）");
        }
    }

    // ── 场景二：HITL 暂停与恢复 ─────────────────────────────────────
    println!();
    println!("=== 场景二：HITL 暂停与恢复（interruptId 配对）===");
    let mut hitl = Workflow::new("adk2-hitl");
    hitl.add_node("ask", Arc::new(HumanNode::new("ask", "approve?")));
    hitl.add_node(
        "after",
        Arc::new(FunctionNode::new("after", |ctx, input| named_node("AFTER", ctx, input))),
    );
    hitl.link("ask", "after");

    let outcome = hitl.run(Value::Null).await?;
    let (request, checkpoint) = match outcome {
        RunOutcome::Interrupted {
            request,
            checkpoint,
            ..
        } => (request, checkpoint),
        other => {
            println!("  意外：{other:?}");
            return Ok(());
        }
    };
    println!("  暂停了，要人回答：{}", request.message);
    println!("  这一枚 interruptId：{}", request.interrupt_id);

    // ⚠️ **答错 id ⇒ ⇒ 报错**（那才是「假装答对了」的同族）。
    let wrong = hitl
        .resume_answering(checkpoint.clone(), "wrong-id", Value::String("yes".into()))
        .await;
    println!("  用错 id 恢复：{}", match &wrong {
        Err(e) => format!("报错（{e}）"),
        Ok(_) => "居然成功了（这是 bug）".to_string(),
    });

    let resumed = hitl
        .resume_answering(
            checkpoint,
            &request.interrupt_id,
            Value::String("yes".into()),
        )
        .await?;
    match resumed {
        RunOutcome::Completed { output, .. } => println!("  恢复后的输出：{output}"),
        RunOutcome::Interrupted { .. } => println!("  仍然暂停着"),
    }

    Ok(())
}
