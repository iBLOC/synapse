//! ADK 2.0's **official wire shape** —— 「我们与官方同名」的第二道判据。
//!
//! ⚠️ **为什么要有这一族**：名字对齐这件事，**说了不算** ⇒ ⇒ 官方一手快照在
//!   父仓（`fixtures/adk2/adk2_official_vocab.json`，脚本产物）⇒ ⇒ 父仓的闸
//!   `scripts/check-adk2-official-names.mjs` 对着它判；这一族是**同一件事的
//!   Rust 侧那半** ⇒ ⇒ 直接把线上的字段名钉住 ⇒ ⇒ 谁改回去，谁当场红。
//!
//! ⚠️ **形状不许只测「有值的字段」** —— 官方的形状是**稀疏**的（没值就不出场）
//!   ⇒ ⇒ 一个「只填一个字段」的夹具**看不见**其余字段被改名 ⇒ ⇒ 这一族
//!   **每个字段都填满**，再判「不多不少」。

use std::sync::Arc;

use serde_json::Value;

use super::prelude::*;

/// 官方 `session.Event` 上我们实现的那几个 wire 名
/// （一手：`google/adk-go` main，commit `dfe94f9…`，2026-11-18）。
const OFFICIAL_EVENT_WIRE: &[&str] = &[
    "id",
    "timestamp",
    "invocationId",
    "author",
    "actions",
    "nodeInfo",
    "output",
    "routes",
    "isolationScope",
    "requestedInput",
];

/// 官方 `session.NodeInfo` 的 wire 名（**就这三个**）。
const OFFICIAL_NODE_INFO_WIRE: &[&str] = &["path", "messageAsOutput", "outputFor"];

/// 官方 `session.RequestInput` 的 wire 名（**就这四个**）。
const OFFICIAL_REQUEST_INPUT_WIRE: &[&str] = &[
    "interruptId",
    "message",
    "responseSchema",
    "payload",
];

/// 一个**每个字段都在场**的 `NodeInfo`（官方形状的稀疏性由「没值就不出场」
/// 保证，**不是**靠少填 ⇒ ⇒ 判据要看得见每一个字段）。
fn full_node_info() -> NodeInfo {
    NodeInfo {
        path: "a".into(),
        message_as_output: Some(true),
        output_for: Some(vec!["a".into()]),
    }
}

/// 一个**每个字段都在场**的 `RequestInput`。
fn full_request_input() -> RequestInput {
    let mut req = RequestInput::new("approve?");
    req.ensure_interrupt_id();
    req.response_schema = Some(serde_json::json!({"type": "string"}));
    req.payload = Some(serde_json::json!({"k": "v"}));
    req
}

/// 线上字段名逐字是官方那一份 ⇒ ⇒ 旧名（`node_info` 那种）不许回来。
#[test]
fn the_event_uses_the_official_wire_names() {
    let evt = Event {
        node_info: full_node_info(),
        output: Some(Value::String("ok".into())),
        routes: vec!["BUG".into()],
        isolation_scope: Some("root".into()),
        requested_input: Some(full_request_input()),
        ..Event::new("inv-1", "a")
    };
    let json = serde_json::to_value(&evt).expect("serialize");
    let obj = json.as_object().expect("event is an object");
    for key in obj.keys() {
        assert!(
            OFFICIAL_EVENT_WIRE.contains(&key.as_str()),
            "线上的字段名必须是官方的：{key}"
        );
    }
    // ⚠️ **不多不少** ⇒ ⇒ 十个都在场（都填满了）⇒ ⇒ 少一个/多一个都红。
    let mut keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
    keys.sort();
    assert_eq!(
        keys,
        vec![
            "actions",
            "author",
            "id",
            "invocationId",
            "isolationScope",
            "nodeInfo",
            "output",
            "requestedInput",
            "routes",
            "timestamp"
        ],
        "线上的字段名必须**不多不少**是我们实现的那十个官方字段"
    );
    assert!(!obj.contains_key("node_info"), "旧名 node_info 不许回来");
    assert!(!obj.contains_key("isolation_scope"), "旧名 isolation_scope 不许回来");
    assert!(!obj.contains_key("requested_input"), "旧名 requested_input 不许回来");
}

/// 官方 `Event` 的**五个必上线字段**必须上线（`id`／`timestamp`／
/// `invocationId`／`author`／`actions`）—— 官方那五个**不带 `omitempty`**
/// ⇒ ⇒ 缺席＝官方消费者读到**零值** ⇒ ⇒ 而 adk-python 那边 `actions` 里的
/// 两个 dict 是 **non-Optional** ⇒ ⇒ **缺席 ⇒ 整条事件被带走**。
#[test]
fn the_required_official_fields_are_always_on_the_wire() {
    let evt = Event::new("inv-1", "a");
    let json = serde_json::to_value(&evt).expect("serialize");
    let obj = json.as_object().expect("event is an object");
    for key in ["id", "timestamp", "invocationId", "author", "actions"] {
        assert!(obj.contains_key(key), "官方必上线字段必须在场：{key}");
    }
    assert!(
        !obj["id"].as_str().unwrap_or_default().is_empty(),
        "id 不许是空串"
    );
    assert!(
        obj["timestamp"].as_str().is_some(),
        "timestamp 是 RFC3339 字符串"
    );
    // 官方 `NewEvent` 分配了两个 delta map ⇒ ⇒ 线上是 `{}` 而不是缺席。
    let actions = obj["actions"].as_object().expect("actions is an object");
    assert!(
        actions.contains_key("stateDelta"),
        "stateDelta 不许缺席（缺席＝官方消费者校验失败）"
    );
    assert!(
        actions.contains_key("artifactDelta"),
        "artifactDelta 不许缺席（缺席＝官方消费者校验失败）"
    );
}

/// `NodeInfo` 的线上形状就是官方那三个（**同名不同义**的治法）。
#[test]
fn the_node_info_is_the_official_one() {
    let json = serde_json::to_value(full_node_info()).expect("serialize");
    let obj = json.as_object().expect("nodeInfo is an object");
    for key in obj.keys() {
        assert!(
            OFFICIAL_NODE_INFO_WIRE.contains(&key.as_str()),
            "NodeInfo 的线上字段必须是官方的：{key}"
        );
    }
    let mut keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
    keys.sort();
    assert_eq!(
        keys,
        vec!["messageAsOutput", "outputFor", "path"],
        "NodeInfo 的线上字段必须**不多不少**是官方那三个"
    );
    assert_eq!(obj.get("path").and_then(|v| v.as_str()), Some("a"));
}

/// `RequestInput` 的线上形状就是官方那四个。
#[test]
fn the_request_input_is_the_official_one() {
    let json = serde_json::to_value(full_request_input()).expect("serialize");
    let obj = json.as_object().expect("requestedInput is an object");
    for key in obj.keys() {
        assert!(
            OFFICIAL_REQUEST_INPUT_WIRE.contains(&key.as_str()),
            "RequestInput 的线上字段必须是官方的：{key}"
        );
    }
    let mut keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
    keys.sort();
    assert_eq!(
        keys,
        vec!["interruptId", "message", "payload", "responseSchema"],
        "RequestInput 的线上字段必须**不多不少**是官方那四个"
    );
    assert!(
        obj.contains_key("interruptId"),
        "官方要求 interruptId 必填（它把请求与回答对上）"
    );
    assert!(
        !obj.contains_key("response_schema"),
        "旧名 response_schema 不许回来"
    );
    // ⚠️ **官方说 `interruptId` 必填** ⇒ ⇒ 哪怕它还是空的，线上也**必须**
    //   有那个键 ⇒ ⇒ 不许被 `skip_serializing_if` 吃掉。
    let empty = RequestInput::new("approve?");
    let json = serde_json::to_value(&empty).expect("serialize");
    assert!(
        json.get("interruptId").is_some(),
        "官方要求 interruptId 必填 ⇒ ⇒ 空值也得上线那个键：{json}"
    );
}

/// 暂停时引擎会填一枚**新的** interruptId（官方口径）⇒ ⇒ 两次运行两枚 id。
///
/// ⚠️ **别复用同一个定值** —— 客户端按 id 记账 ⇒ ⇒ 复用会让后来的运行
///   **不再弹框** ⇒ ⇒ 「暂停长得像成功」的一种。
#[tokio::test]
async fn a_pause_carries_a_fresh_official_interrupt_id() {
    let mut ids = Vec::new();
    for _ in 0..2 {
        let mut wf = Workflow::new("hitl-official");
        wf.add_node("ask", Arc::new(HumanNode::new("ask", "approve?")));
        let outcome = wf.run(Value::Null).await.expect("run");
        let RunOutcome::Interrupted { request, events, .. } = outcome else {
            panic!("expected interrupted");
        };
        assert!(!request.interrupt_id.is_empty(), "引擎必须填一枚 interruptId");
        let on_wire = events
            .iter()
            .find_map(|e| e.requested_input.as_ref())
            .expect("the pause event carries the request");
        assert_eq!(
            on_wire.interrupt_id, request.interrupt_id,
            "事件上的 id 与调用方拿到的是同一枚"
        );
        ids.push(request.interrupt_id);
    }
    assert_ne!(ids[0], ids[1], "两次运行必须是两枚不同的 id");
}

/// 线上的 `routes` 是**字符串数组**（官方 `[]string`）⇒ ⇒ 产出侧**本来就是**
/// 官方那枚字符串 ⇒ ⇒ 上线**不用**再转换一层。
#[tokio::test]
async fn the_routes_on_the_wire_are_strings() {
    let mut wf = Workflow::new("routes-official");
    wf.add_node(
        "router",
        Arc::new(RouterNode::new("router", |_ctx: NodeContext, _input: Value| async move {
            Ok((Value::Null, vec!["1".to_string()]))
        })),
    );
    wf.add_node("a", Arc::new(FunctionNode::new("a", |_ctx: NodeContext, _i: Value| async move {
        Ok(Value::Null)
    })));
    wf.route("router", vec![(Route::int(1), "a")]);
    let outcome = wf.run(Value::Null).await.expect("run");
    let RunOutcome::Completed { events, .. } = outcome else {
        panic!("expected completed");
    };
    let json = serde_json::to_value(&events).expect("serialize");
    let routes = &json[0]["routes"];
    assert!(routes.is_array(), "routes 是数组：{routes}");
    for v in routes.as_array().expect("array") {
        assert!(v.is_string(), "官方的 routes 是 []string：{v}");
    }
    assert_eq!(routes[0].as_str(), Some("1"), "路由值上线是官方那枚字符串");
}

/// 官方 `invocationId`：**一次 run 一枚**；调用方指定了就**逐字**用它。
///
/// ⚠️ 官方口径（逐字）：*「history is attributed to a run by invocation ID, not
///   by this name」* ⇒ ⇒ 官方消费者按它归并历史 ⇒ ⇒ 一次运行**只能有一枚**
///   ⇒ ⇒ 否则「形状对了语义错了」。
#[tokio::test]
async fn the_invocation_id_is_one_per_run_and_honours_the_caller() {
    let mut wf = Workflow::new("invocation-id");
    wf.with_invocation_id("inv-caller-1");
    wf.add_node(
        "a",
        Arc::new(FunctionNode::new("a", |_ctx: NodeContext, _i: Value| async move {
            Ok(Value::Null)
        })),
    );
    let outcome = wf.run(Value::Null).await.expect("run");
    let RunOutcome::Completed { events, .. } = outcome else {
        panic!("expected completed");
    };
    assert!(!events.is_empty());
    for e in &events {
        assert_eq!(
            e.invocation_id, "inv-caller-1",
            "调用方指定的 invocationId 必须逐字到线上"
        );
    }
    // ⚠️ 没指定 ⇒ ⇒ 引擎自己生成一枚 ⇒ ⇒ **一次 run 一枚**（不是每条一枚）。
    let mut wf2 = Workflow::new("invocation-id-auto");
    wf2.add_node(
        "a",
        Arc::new(FunctionNode::new("a", |_ctx: NodeContext, _i: Value| async move {
            Ok(Value::Null)
        })),
    );
    let outcome2 = wf2.run(Value::Null).await.expect("run");
    let RunOutcome::Completed { events: ev2, .. } = outcome2 else {
        panic!("expected completed");
    };
    let first = &ev2[0].invocation_id;
    assert!(!first.is_empty(), "引擎必须生成一枚 invocationId");
    for e in &ev2 {
        assert_eq!(&e.invocation_id, first, "一次 run 只能有一枚 invocationId");
    }
}

/// 一枚**确定性的** platform：每次调用给同一串值 ⇒ ⇒ 重放得到同一串。
fn deterministic_platform() -> Platform {
    let counter = Arc::new(std::sync::atomic::AtomicU64::new(0));
    Platform::new()
        .with_uuid_provider(Arc::new({
            let counter = counter.clone();
            move || {
                let n = counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                format!("evt-{n:04}")
            }
        }))
        .with_time_provider(Arc::new(|| {
            use chrono::TimeZone;
            chrono::Utc
                .timestamp_opt(1_767_225_600, 0)
                .single()
                .expect("固定时间")
        }))
}

/// 跑一次 run，拿回那串事件的「指纹」（id ＋ 时间戳）。
async fn event_fingerprints(platform: Platform) -> Vec<(String, String)> {
    let mut wf = Workflow::new("replay");
    wf.with_platform(platform);
    wf.add_node(
        "a",
        Arc::new(FunctionNode::new("a", |_ctx: NodeContext, _i: Value| async move {
            Ok(Value::Null)
        })),
    );
    let outcome = wf.run(Value::Null).await.expect("run");
    let RunOutcome::Completed { events, .. } = outcome else {
        panic!("expected completed");
    };
    events
        .iter()
        .map(|e| (e.id.clone(), e.timestamp.to_rfc3339()))
        .collect()
}

/// 官方那个「时间／UUID provider 可注入」的口子 —— 注入之后**重放同一份输入 ⇒ ⇒
/// 得到逐字相同的一串事件**。
///
/// ⚠️ 官方注释逐字：*「This lets callers such as workflow engines produce
///   **deterministic, replay-safe events**.」* ⇒ ⇒ 不装它 ⇒ ⇒ 同一个输入重放
///   两遍 ⇒ ⇒ 得到**两串不同**的 id 与时间戳 ⇒ ⇒ 事件**不可 diff、不可回放**
///   ⇒ ⇒ 「跑得出来」但**对不上**。
#[tokio::test]
async fn the_official_platform_makes_events_replayable() {
    let a = event_fingerprints(deterministic_platform()).await;
    let b = event_fingerprints(deterministic_platform()).await;
    assert!(!a.is_empty(), "这次 run 必须有事件");
    assert_eq!(
        a, b,
        "注入官方那个 provider 之后 ⇒ ⇒ 两次重放必须得到**逐字相同**的一串事件（官方：deterministic, replay-safe）"
    );
    // ⚠️ **默认档不许被带坏**：官方默认是墙钟 ＋ 随机 UUID ⇒ ⇒ 两次**不该**相同。
    let c = event_fingerprints(Platform::new()).await;
    let d = event_fingerprints(Platform::new()).await;
    assert_ne!(
        c, d,
        "默认档是墙钟 ＋ 随机 UUID ⇒ ⇒ 两次不该逐字相同（官方默认口径）"
    );
}

/// 官方 `Route` 家族：**两种声明命中同一个事件** —— 官方 `matchRoute` 把路由值
/// 一律当**字符串**比（`slices.Contains(event.Routes, routeValue)`）⇒ ⇒
/// `StringRoute("1")` 与 `IntRoute(1)` **都命中**那个 "1"。
///
/// ⚠️ **这一条钉的是「比官方严」那个病灶**：我们以前按**类型相等**比 ⇒ ⇒
/// `IntRoute(1)` 碰不上 "1" ⇒ ⇒ 分支该走没走（失败长得像「没有匹配的分支」）。
#[test]
fn official_routes_match_by_string_not_by_type() {
    let emitted = vec!["1".to_string()];
    assert!(
        Route::string("1").matches(&emitted),
        "官方 StringRoute 按字符串比"
    );
    assert!(
        Route::int(1).matches(&emitted),
        "官方 IntRoute 按十进制字符串比（fmt.Sprint）"
    );
    assert!(!Route::int(2).matches(&emitted), "别的整数不命中");
}

/// 官方 `BoolRoute` 按 `"true"`/`"false"` 比（官方 `fmt.Sprint`）。
#[test]
fn official_bool_route_matches_the_string_form() {
    assert!(Route::bool(true).matches(&["true".to_string()]));
    assert!(Route::bool(false).matches(&["false".to_string()]));
    assert!(!Route::bool(true).matches(&["false".to_string()]));
}

/// 官方 `MultiRoute[T]`：列表里**任意一个**命中即命中。
#[test]
fn official_multi_route_matches_any_of_its_values() {
    let m = Route::multi(["a", "b"]);
    assert!(m.matches(&["b".to_string()]));
    assert!(!m.matches(&["c".to_string()]));
}

/// 官方 `Default` 哨兵：**自己永远不匹配**（官方 `defaultRoute.Matches` 恒 false）
/// ⇒ ⇒ 兜底那条只能由**调度器**单独认出。
#[test]
fn official_default_sentinel_never_matches_itself() {
    let d = Route::default_route();
    assert!(!d.matches(&["anything".to_string()]));
    assert!(d.is_default());
    assert!(!Route::string("anything").is_default());
}

/// 引擎级：节点发出 `"1"` ⇒ 官方 `IntRoute(1)` 那条分支**必须走**
/// （官方口径：路由值一律按字符串比 ⇒ ⇒ 整数声明命中同一个事件）。
#[tokio::test]
async fn the_engine_takes_the_int_route_branch_for_a_string_route_value() {
    let ran = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let log2 = ran.clone();
    let mut wf = Workflow::new("int-route");
    wf.add_node(
        "router",
        Arc::new(RouterNode::new("router", |_ctx: NodeContext, _input: Value| async move {
            Ok((Value::Null, vec!["1".to_string()]))
        })),
    );
    wf.add_node(
        "a",
        Arc::new(FunctionNode::new("a", move |_ctx: NodeContext, _i: Value| {
            let log2 = log2.clone();
            async move {
                log2.lock().unwrap().push("a".to_string());
                Ok(Value::String("A".into()))
            }
        })),
    );
    wf.route("router", vec![(Route::int(1), "a")]);
    let outcome = wf.run(Value::Null).await.expect("run");
    let RunOutcome::Completed { output, .. } = outcome else {
        panic!("expected completed");
    };
    assert_eq!(output, Value::String("A".into()));
    assert_eq!(ran.lock().unwrap().clone(), vec!["a".to_string()]);
}
