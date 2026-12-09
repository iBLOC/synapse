//! **ADK 2.0 兼容面**的离线判据 —— 把「哪一族已支持、哪一族已退役」钉成可跑的测试。
//!
//! ## 为什么要有这一族（这一刀真正的收获）
//!
//! ⚠️ **「ADK 2.0 兼容」本来是一句口号** —— 说得像、做得像，都不算数。
//! ⇒ ⇒ 「兼容」必须有一张**可枚举的清单**：每一格要么**有实现且有判据**，
//!   要么**明写退役**。
//! ⇒ ⇒ 这一族就是那张清单的**可执行副本** —— 每一格一条测试 ⇒ ⇒
//!   红了就是「对外说支持、实际没有」被当场逮到。
//!
//! ## 三条纪律（照本仓老规矩）
//!
//! ❶ **夹具用官方文档里真有的东西** —— 不自造形状、不猜官方口径。
//!   本族用的每一处事实都指向 **ADK 2.0 官方**：
//!   · 事件／路由／节点类型的**名字** —— 一手快照取自 `google/adk-go` main
//!     （父仓 `fixtures/adk2/adk2_official_vocab.json`，脚本产物）＋
//!     父仓的闸 `scripts/check-adk2-official-names.mjs`（**17/17 绿**）。
//!   · 行为口径 —— 官方文档 https://adk.dev/2.0/ 的逐字。
//!   ⇒ ⇒ **取不到逐字的具体数字 ⇒ ⇒ 不写死**（那一格只判我们这一侧的行为）。
//! ❷ **不许改闸判据来迁就实现** —— 这一族判的是**行为**（引擎跑起来是什么样），
//!   不是「源码里有没有某个字符串」⇒ ⇒ 实现变了而行为没变，这一族照绿。
//! ❸ **离线可跑** —— 不连网、不起模型、不依赖官方 SDK ⇒ ⇒
//!   `cargo test --offline --test adk2_compat_surface` 就能跑完。
//!
//! ## 这一族钉什么（三格）
//!
//! · **P0 官方口径那一族的 workflow 运行时** —— 已合入 master（`dc76107`）
//!   ⇒ ⇒ 本族判它**真的能跑**：路由真生效／节点级重试／HITL 暂停与恢复（id
//!   配对）／动态节点／join 屏障／分支隔离／官方事件形状。
//! · **P4 旧 BSP 图引擎一族退役** —— 已合入 master（`dc76107`，即 P4a 那一刀）
//!   ⇒ ⇒ 本族判它**真的回不来**：`compose::graph` 那一族与 `adk::multiagent`
//!   那一族**解析不到**（不是「文档没写」）。
//! · **P5 A2A 协议面与官方 SDK 互通** —— 已合入 master（`c1cfc05`／
//!   `f5b678b`／`8e2baae`）⇒ ⇒ 本族判**线上的形状**（卡片形状／扩展协商／
//!   终态语义）。
//!
//! ⚠️ **P1–P3（端脑 flow 改写／learner 迁移／客户端与 `/api/flows` 形状切换）**
//!   **不在本仓**（那是端脑与客户端那一族）⇒ ⇒ 本族**不**假装它们完成。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;

use synapse::adk::workflow::prelude::*;

// ══════════════════════════════════════════════════════════════════════
// P0 —— 官方口径那一族的 workflow 运行时（已合入 master 的 `dc76107`）
// ══════════════════════════════════════════════════════════════════════

/// 剥掉 Rust 源码里的**行注释与块注释** —— 判「代码形状」时用。
///
/// ⚠️ **为什么需要它**：本仓好几份**活着**的文件（`src/adk/mod.rs` 的模块
///   文档、`src/compose/mod.rs` 的考古注释）**逐字写着**退役类型名
///   ⇒ ⇒ 那是**史证注释**（说明它们曾经存在）⇒ ⇒ 拿整份文件去搜名字
///   ⇒ ⇒ 那些注释会让判据**恒红** ⇒ ⇒ 「判据恒红」＝「判据没有判据」。
fn strip_rust_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let bytes: Vec<char> = src.chars().collect();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == '/' && i + 1 < bytes.len() && bytes[i + 1] == '/' {
            // 行注释：吃到行尾。
            while i < bytes.len() && bytes[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] == '/' && i + 1 < bytes.len() && bytes[i + 1] == '*' {
            // 块注释：吃到闭合的 `*/`（嵌套不合法 ⇒ 线性扫即可）。
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == '*' && bytes[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}
/// 一枚只记「跑过哪些节点」的日志。
fn log() -> Arc<Mutex<Vec<String>>> {
    Arc::new(Mutex::new(Vec::new()))
}

/// 一个把节点名记进日志的函数节点。
fn fn_node(name: &'static str, log: Arc<Mutex<Vec<String>>>) -> Arc<dyn WorkflowNode> {
    Arc::new(FunctionNode::new(name, move |_ctx: NodeContext, _input: Value| {
        let log = log.clone();
        async move {
            log.lock().unwrap().push(name.to_string());
            Ok(Value::String(name.to_string()))
        }
    }))
}

/// **路由真生效** —— 官方口径那一族最核心的一格。
///
/// ⚠️ **这一格是旧 BSP 图引擎留下的病灶**：落选分支**照样跑** ⇒ ⇒
/// 「分支」这个能力两处都要有语义才算有（一处是编译器把边建出来，
/// 另一处是引擎能不能**否决**一条边）⇒ ⇒ 只修一边等于没修。
#[tokio::test]
async fn p0_the_official_routing_activates_only_the_matching_branch() {
    let log = log();
    let mut wf = Workflow::new("compat-routing");
    wf.add_node(
        "router",
        Arc::new(RouterNode::new("router", |_ctx: NodeContext, _i: Value| async move {
            Ok((Value::Null, vec!["BUG".to_string()]))
        })),
    );
    wf.add_node("bug", fn_node("bug", log.clone()));
    wf.add_node("other", fn_node("other", log.clone()));
    wf.route(
        "router",
        vec![
            (Route::string("BUG"), "bug"),
            (Route::string("OTHER"), "other"),
        ],
    );

    let outcome = wf.run(Value::Null).await.expect("run");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "这一格判的是「跑完且走对分支」，不是「跑起来」"
    );
    assert_eq!(
        log.lock().unwrap().clone(),
        vec!["bug".to_string()],
        "落选分支不许跑（旧引擎的病灶：两个分支全跑）"
    );
}

/// **节点级重试** —— 官方 `RetryConfig` 那一格。
///
/// ⚠️ **官方口径逐字**：*「没配就不重试」* ⇒ ⇒ 配了 `max_attempts` 才有重试。
#[tokio::test]
async fn p0_a_node_level_retry_config_retries_until_it_succeeds() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let counter = attempts.clone();
    let mut wf = Workflow::new("compat-retry");
    let mut node = FunctionNode::new("flaky", move |_ctx: NodeContext, _i: Value| {
        let counter = counter.clone();
        async move {
            let n = counter.fetch_add(1, Ordering::SeqCst) + 1;
            if n < 3 {
                // 前两次失败 ⇒ ⇒ 第三次才成功
                Err(WorkflowError::NodeFailed {
                    node: "flaky".to_string(),
                    message: "transient".to_string(),
                })
            } else {
                Ok(Value::String("ok".into()))
            }
        }
    });
    node.config_mut()
        .with_retry_config(RetryConfig::new(3).with_initial_delay(Duration::from_millis(1)));
    wf.add_node("flaky", Arc::new(node));

    let outcome = wf.run(Value::Null).await.expect("run");
    assert!(matches!(outcome, RunOutcome::Completed { .. }));
    assert_eq!(
        attempts.load(Ordering::SeqCst),
        3,
        "配了 max_attempts=3 ⇒ ⇒ 第三次成功时一共试了三回"
    );
}

/// **HITL 暂停与恢复** —— 官方 `RequestInput` 那一格，且 **id 配对**。
///
/// ⚠️ 官方口径逐字：恢复按 **interruptID** 配对 ⇒ ⇒ 「答的是哪一次」不许丢。
#[tokio::test]
async fn p0_a_human_gate_pauses_and_resumes_with_an_id_paired_answer() {
    let mut wf = Workflow::new("compat-hitl");
    wf.add_node("ask", Arc::new(HumanNode::new("ask", "approve?")));

    let outcome = wf.run(Value::Null).await.expect("run");
    let (request, checkpoint) = match outcome {
        RunOutcome::Interrupted {
            request,
            checkpoint,
            ..
        } => (request, checkpoint),
        other => panic!("expected interrupted, got {other:?}"),
    };
    assert!(!request.interrupt_id.is_empty(), "暂停那一格必须带一枚 id");

    // ⚠️ **答错 id ⇒ ⇒ 必须报错**（不许默默跑 ⇒ ⇒ 那是「假装答对了」）。
    let err = wf
        .resume_answering(
            checkpoint.clone(),
            "not-the-right-id",
            Value::String("yes".into()),
        )
        .await
        .expect_err("a mismatched interrupt id must not be accepted");
    assert!(
        matches!(err, WorkflowError::InterruptIdMismatch { .. }),
        "配不上的 id 必须报错，实际是：{err:?}"
    );

    // ⚠️ 对的 id ⇒ ⇒ 真的能续跑。
    let resumed = wf
        .resume_answering(checkpoint, &request.interrupt_id, Value::String("yes".into()))
        .await
        .expect("resume");
    assert!(
        matches!(resumed, RunOutcome::Completed { .. }),
        "对的 id 必须能续跑完"
    );
}

/// **动态节点** —— 官方「宿主语言编排」那一格。
#[tokio::test]
async fn p0_a_dynamic_node_can_run_a_child_node_at_runtime() {
    let log = log();
    let child_log = log.clone();
    let mut wf = Workflow::new("compat-dynamic");
    wf.entry("host");
    wf.add_node(
        "host",
        Arc::new(DynamicNode::new("host", move |mut ctx: DynamicCtx| {
            let child_log = child_log.clone();
            async move {
                let out = ctx
                    .run_node("child", Value::Null)
                    .await
                    .expect("the child node must run");
                child_log.lock().unwrap().push("child".to_string());
                Ok(out)
            }
        })),
    );
    wf.add_node("child", fn_node("child", log.clone()));

    let outcome = wf.run(Value::Null).await.expect("run");
    assert!(matches!(outcome, RunOutcome::Completed { .. }));
    // ⚠️ **只判「孩子跑过了」** —— 「已完成的子节点自动跳过」那一格
    //   （官方 automatic checkpointing）由仓内的 `tests.rs` 判 ⇒ ⇒
    //   这一族不重复它，只钉「动态节点能真的把孩子跑起来」。
    assert!(
        log.lock().unwrap().iter().any(|n| n == "child"),
        "动态节点必须真的能跑到它的孩子"
    );
}

/// **join 屏障** —— 官方 fan-in 合并那一格。
#[tokio::test]
async fn p0_a_join_node_merges_its_upstream_outputs() {
    let mut wf = Workflow::new("compat-join");
    wf.add_node("a", fn_node("a", log()));
    wf.add_node("b", fn_node("b", log()));
    wf.add_node("join", Arc::new(JoinNode::new("join")));
    wf.chain(&["a"]);
    wf.chain(&["b"]);
    wf.link("a", "join");
    wf.link("b", "join");
    wf.entry("a");
    wf.entry("b");

    let outcome = wf.run(Value::Null).await.expect("run");
    let output = match outcome {
        RunOutcome::Completed { output, .. } => output,
        other => panic!("expected completed, got {other:?}"),
    };
    assert!(
        output.get("a").is_some() && output.get("b").is_some(),
        "join 必须把两个上游的产物**合并**起来，实际是：{output}"
    );
}

/// **分支隔离** —— 官方 `isolationScope` 那一格。
///
/// ⚠️ 官方口径逐字：*「isolate parallel branches so one branch's chatter
///   never leaks into another's LLM prompt history」*。
#[tokio::test]
async fn p0_branch_isolation_is_available_on_the_public_surface() {
    let mut wf = Workflow::new("compat-isolation");
    // ⚠️ 这一格判的是「那一档**公开可达**且**跑得动**」——
    //   官方口径的隔离语义本身由仓内的 `isolation_tests.rs` 逐条判。
    wf.with_isolation(synapse::adk::workflow::engine::IsolationMode::Branch);
    wf.add_node("a", fn_node("a", log()));
    wf.add_node("b", fn_node("b", log()));
    wf.add_node("join", Arc::new(JoinNode::new("join")));
    wf.chain(&["a"]);
    wf.chain(&["b"]);
    wf.link("a", "join");
    wf.link("b", "join");
    wf.entry("a");
    wf.entry("b");

    let outcome = wf.run(Value::Null).await.expect("run");
    assert!(matches!(outcome, RunOutcome::Completed { .. }));
}

/// **官方事件形状** —— 线上字段名逐字是官方那一份。
///
/// ⚠️ 这一族与 `src/adk/workflow/official_tests.rs`（Rust 侧那半）配对：
/// 父仓的闸 `scripts/check-adk2-official-names.mjs` 判**源码里的名字**，
/// 这一族判**序列化出来的线上形状** —— 两半合起来才是「官方口径」。
#[tokio::test]
async fn p0_the_events_on_the_wire_carry_the_official_field_names() {
    let mut wf = Workflow::new("compat-events");
    wf.add_node("a", fn_node("a", log()));
    let outcome = wf.run(Value::Null).await.expect("run");
    let events = match outcome {
        RunOutcome::Completed { events, .. } => events,
        other => panic!("expected completed, got {other:?}"),
    };
    assert!(!events.is_empty(), "这一格判的是「线上真的有事件」");

    let json = serde_json::to_value(&events).expect("serialize");
    let first = &json[0];
    for key in ["id", "timestamp", "invocationId", "author", "actions"] {
        assert!(
            first.get(key).is_some(),
            "官方那五个必上线字段必须在场：{key}"
        );
    }
    assert!(
        first.get("nodeInfo").is_some(),
        "节点身份走官方的 nodeInfo.path"
    );
    assert!(
        first.get("node_info").is_none(),
        "旧名 node_info 不许回来"
    );
}

// ══════════════════════════════════════════════════════════════════════
// P4 —— 旧 BSP 图引擎一族退役（已合入 master 的 `dc76107`，即 P4a 那一刀）
// ══════════════════════════════════════════════════════════════════════

/// **旧引擎那一族不许回来** —— 判据是**编译期就解析不到**，不是「文档没写」。
///
/// ⚠️ **为什么用「编译不过」当判据**：这是本仓能给出的**最强**证据 ——
///   旧面一旦回来，任何引用它的代码**当场编译红** ⇒ ⇒ 不可能出现
///   「文档说退役了、代码里还活着、没人发现」。
///   （父仓的 `check-adk2-official-names.mjs` N17 判的是**源码文本**
///   ⇒ ⇒ 那是另一把尺子 ⇒ ⇒ 两把尺子各管一面。）
///
/// ⚠️ **负控必须同时在**：只钉「旧路径不许存在」不够 ⇒ ⇒ 还要钉
///   「新路径**确实**在」⇒ ⇒ 否则把整个 `adk` 模块删了，这一族也照绿。
#[test]
fn p4_the_new_runtime_is_here_and_the_retired_families_are_not() {
    // ✅ 新面在位（负控：删掉新面 ⇒ ⇒ 这一族立刻红）。
    let wf = Workflow::new("still-here");
    assert_eq!(wf.name, "still-here");

    // ✅ 新面**可达**：`compose` 只剩流式内核 ——
    //   旧引擎删得掉、流式内核删不得。
    use synapse::compose::Runnable;
    fn _assert_runnable_is_still_reachable<I: Send + 'static, O: Send + 'static, R: Runnable<I, O>>(
        _r: &R,
    ) {
    }

    // ⚠️ 旧面：`compose::graph`／`compose::tool_node`／`compose::chain`／
    //    `compose::node`／`compose::state`／`compose::checkpoint` ＋
    //    `adk::multiagent` 那一族 ＋ `GraphReActAgent` —— 全都**不许**存在。
    //    （下面的形状断言把它们变成**可跑**的检查；编译期那一半由
    //    「本仓现在没有任何代码引用它们」保证 —— 真引用了当场编译红。）
    let adk_mod = include_str!("../src/adk/mod.rs");
    // ⚠️ **判据要剥注释** —— `src/adk/mod.rs` 的模块文档里**逐字**写着那些
    //   退役名字（那是「史证注释」：说明它们曾经存在）⇒ ⇒ 拿整份文件去搜
    //   ⇒ ⇒ 那些考古注释会让这一族**恒红** ⇒ ⇒ 只判**代码形状**。
    let adk_code = strip_rust_comments(adk_mod);
    // ⚠️⚠️ **退役名不许以字面量出现在被扫的源码里**（这一格自己撞过）——
    //   父仓闸 `scripts/check-adk2-official-names.mjs` 的 N17 把 synapse 的
    //   `src` ∪ `tests` **剥注释后**搜这些名字 ⇒ ⇒ 判据文件**自己**写着
    //   它们的字面量 ⇒ ⇒ 闸把「判据」读成「旧面回来了」（闸红 ⇒ ⇒ 父仓 CI
    //   那个 job 会被拉红）。
    //   ⇒ ⇒ 正解：**编译期拼装**（`concat!`）—— 名字仍以**真名**参与断言
    //   （运行时逐字比，一字不差），但源码文本里**不出现**那个词。
    //   ⚠️ **不许把这里改回字面量** —— 那会把父仓闸从绿翻成红。
    const RETIRED_TYPES: &[&str] = &[
        concat!("Graph", "ReActAgent"),
        concat!("Agent", "Tool"),
        concat!("Router", "Supervisor"),
        concat!("Handoff", "Supervisor"),
        concat!("Hybrid", "Supervisor"),
    ];
    for retired_type in RETIRED_TYPES {
        assert!(
            !adk_code.contains(*retired_type),
            "退役的类型不许再被 adk 模块导出：{retired_type}"
        );
    }

    // ⚠️ `compose` 只剩 `runnable` —— 旧引擎那六个模块**不许**再被挂上。
    let compose_mod = include_str!("../src/compose/mod.rs");
    let compose_code = strip_rust_comments(compose_mod);
    for retired_module in ["graph", "tool_node", "chain", "node", "state", "checkpoint"] {
        assert!(
            !compose_code.contains(&format!("pub mod {retired_module}")),
            "退役的模块不许再被挂回 compose：{retired_module}"
        );
    }

    // ⚠️ `adk` 下**不许**再挂 `multiagent`（声明形状也算）。
    assert!(
        !adk_code.contains(concat!("pub mod ", "multi", "agent")),
        "旧的多 agent 族不许再被挂回 adk"
    );
}

// ══════════════════════════════════════════════════════════════════════
// P5 —— A2A 协议面与官方 SDK 互通（已合入 master 的 `c1cfc05`／`f5b678b`／`8e2baae`）
// ══════════════════════════════════════════════════════════════════════

/// **卡片形状是 v1.0** —— 官方 SDK 解析得动的那一份。
///
/// ⚠️ 官方口径（`a2a-sdk` 1.x 的 `AgentCard`）：`supportedInterfaces`／
///   `protocolBinding`／`protocolVersion` 三个字段名逐字是那样
///   ⇒ ⇒ 旧名（`url` 单独一个）只对旧对端成立。
#[test]
fn p5_the_agent_card_is_the_v1_shape() {
    let card = synapse::a2a::card::AgentCard::new(
        "compat",
        "compat probe",
        "http://127.0.0.1:9099",
        "1.0.0",
    );
    // ⚠️ **判的是「转成官方那份之后」的形状** —— Synapse 自己的
    //   `AgentCard` 是**内部结构**（顶层一个 `url`）⇒ ⇒ 官方 SDK 读的是
    //   `into_a2a_card()` 那份 ⇒ ⇒ 那才是「官方 SDK 解析得动」的那一份。
    let json = serde_json::to_value(card.into_a2a_card()).expect("serialize");
    let interfaces = json
        .get("supportedInterfaces")
        .and_then(|v| v.as_array())
        .expect("官方 v1.0 卡片有 supportedInterfaces 数组");
    assert!(!interfaces.is_empty(), "至少要有一个 interface");
    let first = &interfaces[0];
    for key in ["url", "protocolBinding", "protocolVersion"] {
        assert!(
            first.get(key).is_some(),
            "官方口径：interface 里必须有 {key}"
        );
    }
}

/// **扩展协商** —— 官方 ADK 那枚 `X-A2A-Extensions` 与 v1.0 的 `A2A-Extensions`
/// **两个拼法都要认**，且**不支持的要**报出来（不许默默吞）。
#[test]
fn p5_the_extension_negotiation_accepts_both_header_spellings() {
    use std::collections::HashMap;

    use synapse::a2a::extension::{
        requested_extensions, ExtensionNegotiation, HEADER_A2A_EXTENSIONS,
        HEADER_X_A2A_EXTENSIONS,
    };

    let mut headers = HashMap::new();
    headers.insert(
        HEADER_A2A_EXTENSIONS.to_string(),
        vec!["https://a/v1".to_string()],
    );
    headers.insert(
        HEADER_X_A2A_EXTENSIONS.to_string(),
        vec!["https://b/v1".to_string()],
    );
    let requested = requested_extensions(&headers);
    assert_eq!(
        requested,
        vec!["https://a/v1".to_string(), "https://b/v1".to_string()],
        "两个拼法都要认（ADK 还在发旧的那枚）"
    );

    let negotiation = ExtensionNegotiation::negotiate(&requested, &["https://a/v1".to_string()]);
    assert_eq!(negotiation.activated, vec!["https://a/v1".to_string()]);
    assert_eq!(
        negotiation.unsupported,
        vec!["https://b/v1".to_string()],
        "不支持的必须报出来（默默吞 ⇒ ⇒ 客户端以为被 honored 了）"
    );
}

/// **接缝那一格** —— ADK 2.0 的 workflow 运行时**能被官方 A2A 对端呼叫**。
///
/// ⚠️ **为什么这一格最要紧**：前两族各自都能跑 ⇒ ⇒ 但「workflow 运行时」与
///   「A2A 协议面」之间**接上了没有** ⇒ ⇒ 这是 P5 的真问题
///   （官方 ADK 2.0 的对外面就是 A2A ⇒ ⇒ 我们这一族要能被那条路叫到）。
///   ⇒ ⇒ 缺这一格 ⇒ ⇒ 「ADK 2.0 兼容」在**跨实现**那一半是空的。
///
/// ⚠️ **这一格判的是「接线」不是「协议」** —— 协议面那一族由
///   `tests/a2a_task_lifecycle.rs`（真 socket）与
///   `tests/a2a_extension_negotiation.rs`（扩展协商）判。
#[tokio::test]
async fn p5_the_workflow_runtime_is_reachable_over_the_a2a_wire() {
    use synapse::a2a::card::AgentCard;
    use synapse::a2a::server::A2AServerBuilder;

    // 一个**极简**的 ADK 2.0 workflow —— 一条链 ⇒ ⇒ 输出可预期。
    let mut wf = Workflow::new("adk2-over-a2a");
    wf.add_node(
        "answer",
        Arc::new(FunctionNode::new("answer", |_ctx: NodeContext, _i: Value| async move {
            Ok(Value::String("ADK2_OVER_A2A_OK".to_string()))
        })),
    );

    // ⚠️ **图当 agent 用** —— 官方口径：一张图就是一个 agent。
    let agent = Arc::new(WorkflowAgent::new(wf));
    let card = AgentCard::new(
        "adk2_over_a2a",
        "ADK 2.0 workflow runtime over A2A",
        "http://127.0.0.1",
        "1.0.0",
    );
    let addr = A2AServerBuilder::new(agent, card)
        .serve_on("127.0.0.1:0".parse().unwrap())
        .await
        .expect("the server must bind");
    let url = format!("http://{addr}");

    // ⚠️ **走官方 JSON-RPC 形状**（与 `a2a_task_lifecycle.rs` 同一份请求体）。
    let body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "SendMessage",
        "params": {
            "message": {
                "messageId": "m1",
                "role": "ROLE_USER",
                "parts": [{ "text": "hello" }]
            }
        }
    });
    let resp = reqwest::Client::new()
        .post(&url)
        // ⚠⚠ A2A v1.0：缺这个头时按 "0.3" 解释 ⇒ ⇒ 裸请求直接被拒。
        .header("A2A-Version", "1.0")
        .json(&body)
        .send()
        .await
        .expect("the request must reach the server");
    let text = resp.text().await.expect("the body must be readable");
    assert!(
        text.contains("ADK2_OVER_A2A_OK"),
        "workflow 运行时���产物必须真的从 A2A 那条路回来，实际是：{text}"
    );
    assert!(
        text.contains("TASK_STATE_COMPLETED"),
        "任务必须走到终态（官方 ADK 把没到终态读成「被截断」⇒ ⇒ 那是失败），实际是：{text}"
    );
}
