//! ADK 2.0's **official** event shape.
//!
//! ⚠️ **名字逐字用官方的**（用户指令，逐字：「adk2.0兼容尽量与官方一致使用官方
//! 相同的名词」）。
//!
//! 官方一手（`google/adk-go` main，commit `dfe94f9…`，2026-11-18 取）：
//!   · 事件类型叫 **`Event`**（`session.Event`；adk-python 是 `google.adk.Event`）
//!     ⇒ ⇒ 我们的旧名 `WorkflowEvent` **退场**。
//!   · 事件的 wire 名是 **camelCase**，而且官方有**五个必上线**的字段
//!     （官方那五个**不带 `omitempty`**）：`id` / `timestamp` / `invocationId` /
//!     `author` / `actions` ⇒ ⇒ 缺席＝官方消费者读到**零值** ⇒ ⇒ 而
//!     adk-python 那边 `actions` 里的两个 dict 是 **non-Optional** ⇒ ⇒
//!     **缺席 ⇒ 整个 `EventActions` 校验失败 ⇒ ⇒ 整条事件被带走** ⇒ ⇒
//!     「失败长得像成功」的同族（对我们是绿的）。⇒ ⇒ 我们照抄。
//!     其余（`nodeInfo` / `output` / `routes` / `isolationScope` /
//!     `requestedInput`）官方是**稀疏**的 ⇒ ⇒ 没值就不出场。
//!   · `NodeInfo` = `path` / `messageAsOutput` / `outputFor`
//!     ⇒ ⇒ 我们的旧 `NodeInfo` 与官方**同名不同义**（我们的是「谁 / 哪个
//!     workflow / 第几次」）⇒ ⇒ 字段集合改成官方那一份，**不多不少**。
//!   · `RequestInput` = `interruptId`（**必填**）/ `message` /
//!     `responseSchema` / `payload`。
//!   · `routes` 是 **`[]string`**（官方的匹配也是按字符串比）。
//!
//! ⚠️ **真相源在父仓**：`fixtures/adk2/adk2_official_vocab.json`（**脚本产物**，
//!   一手取自 `google/adk-go`）⇒ ⇒ 闸 `scripts/check-adk2-official-names.mjs`
//!   对着它判 ⇒ ⇒ 「我们与官方一致」不是口号，是**有判据的**。

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::adk::workflow::platform::Platform;

/// ADK 2.0's `NodeInfo` — **官方那三个字段，不多不少**。
///
/// ⚠️ **同名不同义的治法**：我们的旧 `NodeInfo` 带的是「节点 id / 节点名 /
///   workflow 名 / 第几次尝试」⇒ ⇒ 那**不是**官方的 `NodeInfo` ⇒ ⇒ 节点身份
///   走官方的 `path`，其余的**不冒充官方**（见 `Event` 的字段说明）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NodeInfo {
    /// 官方 `path`：这次激活里发出事件的节点路径。
    ///
    /// ⚠️ 官方口径：顶层静态节点**为空**，动态子节点是
    ///   `<parent_path>/<child_name>@<run_id>` ⇒ ⇒ 我们把**节点 id** 当路径
    ///   （在我们的图里节点 id 就是它的路径）⇒ ⇒ 语义落在同一件事上。
    #[serde(rename = "path", default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    /// 官方 `messageAsOutput`：这条事件的内容**就是**节点的输出。
    #[serde(rename = "messageAsOutput", default, skip_serializing_if = "Option::is_none")]
    pub message_as_output: Option<bool>,
    /// 官方 `outputFor`：这条事件的 Output 替哪几个节点路径作数。
    #[serde(rename = "outputFor", default, skip_serializing_if = "Option::is_none")]
    pub output_for: Option<Vec<String>>,
}

impl NodeInfo {
    /// 官方语义的便捷构造：**顶层静态节点**的路径就是它的节点 id。
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message_as_output: None,
            output_for: None,
        }
    }
}

/// A request for human input — pauses the workflow (ADK 2.0 `RequestInput`).
///
/// ⚠️ **官方那四个字段，不多不少**：`interruptId`（**必填**）/ `message` /
///   `responseSchema` / `payload`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestInput {
    /// 官方 `interruptId` — **必填**：它把这次请求与「回复它的那次回答」对上。
    ///
    /// ⚠️ 官方口径（逐字）：*「leave it empty and the engine fills in a fresh
    ///   UUID (the recommended default)」*，而且**不要在同一个会话里跨多次运行
    ///   复用同一个定值**（客户端按它记账 ⇒ ⇒ 复用会让后来的运行**不再弹框**）。
    ///   ⇒ ⇒ 引擎在暂停那一刻填一枚新 UUID（见 `ensure_interrupt_id`）。
    #[serde(rename = "interruptId", default)]
    pub interrupt_id: String,
    /// 官方 `message`：要问人的那句话（人读的那句）。
    #[serde(rename = "message", default, skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// 官方 `responseSchema`：回答必须符合的 JSON schema。
    #[serde(rename = "responseSchema", default, skip_serializing_if = "Option::is_none")]
    pub response_schema: Option<serde_json::Value>,
    /// 官方 `payload`：UI 可以顺手渲染的上下文（引擎不解释它）。
    #[serde(rename = "payload", default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Value>,
}

impl RequestInput {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            interrupt_id: String::new(),
            message: message.into(),
            response_schema: None,
            payload: None,
        }
    }
    pub fn with_payload(mut self, payload: serde_json::Value) -> Self {
        self.payload = Some(payload);
        self
    }
    pub fn with_response_schema(mut self, schema: serde_json::Value) -> Self {
        self.response_schema = Some(schema);
        self
    }
    /// 官方口径：**空 ⇒ 填一枚新 UUID**（引擎在暂停那一刻调它）。
    ///
    /// ⚠️ **别复用同一个定值** —— 客户端（官方 Dev UI 那一族）按 id 记账，
    ///   复用会让后来的运行**不再弹框** ⇒ ⇒ 「暂停长得像成功」的一种。
    pub fn ensure_interrupt_id(&mut self) {
        if self.interrupt_id.is_empty() {
            self.interrupt_id = uuid::Uuid::new_v4().to_string();
        }
    }
}

impl fmt::Display for RequestInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// 官方 `EventActions` —— 事件带的**动作**（官方 `session.EventActions`）。
///
/// ⚠️ **我们只装官方的两个必上线字段**：`stateDelta` / `artifactDelta`。
///   官方另外六个（`requestedToolConfirmations` / `requestedAuthConfigs` /
///   `skipSummarization` / `transferToAgent` / `escalate` / `compaction`）
///   **故意不装** —— 装了＝冒充官方语义。
///
/// ⚠️ **为什么这两个不许被 skip 掉**：官方 `NewEvent` **分配了**它们
///   （`make(map[string]any)` / `make(map[string]int64)`）⇒ ⇒ 官方线上是
///   `{"stateDelta":{},"artifactDelta":{}}`；官方 `EventActions.MarshalJSON`
///   的口径是「**nil 才省略；已分配但空 ⇒ ⇒ 写成 `{}`**」⇒ ⇒ 而 adk-python
///   那边这两个是 **non-Optional dict** ⇒ ⇒ **缺席 ⇒ 整个 `EventActions`
///   校验失败** ⇒ ⇒ **整条事件被带走**。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventActions {
    /// 官方 `StateDelta`（`json:"stateDelta"`）—— 这条事件改动了哪些状态。
    ///
    /// ⚠️ **不写 `skip_serializing_if`** ⇒ ⇒ 空的时候也出场成 `{}`
    ///   ⇒ ⇒ 与官方 `NewEvent` 的「已分配但空」那一档**逐字一致**。
    #[serde(rename = "stateDelta", default)]
    pub state_delta: BTreeMap<String, serde_json::Value>,
    /// 官方 `ArtifactDelta`（`json:"artifactDelta"`）—— 产物的版本增量。
    #[serde(rename = "artifactDelta", default)]
    pub artifact_delta: BTreeMap<String, i64>,
}

/// ADK 2.0's **event** —— 官方就叫 `Event`。
///
/// ⚠️ **字段就是官方那十个**（`id`／`timestamp`／`invocationId`／`author`／
///   `actions` —— 官方那五个**必上线** —— ＋ `nodeInfo`／`output`／`routes`／
///   `isolationScope`／`requestedInput`）：我们的旧事件多带了「workflow 名 /
///   第几次尝试」
///   —— 官方**没有**这两个字段（官方把它们放在**运行记账**里：`NodeState.Attempt`、
///   workflow 名在 run state）⇒ ⇒ **我们的运行记账不进官方字段位** ⇒ ⇒ 事件
///   的 wire 形状**只留官方字段**；那两个值改由**信封那一层**带（端脑的
///   `FlowEvent` / `FlowTraceEvent`）⇒ ⇒ 一份信息都没丢。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// 官方 `ID`（`json:"id"`，**必上线**）—— 这条事件的唯一 id。
    ///
    /// ⚠️ 官方口径：`NewEvent` 用 **UUID**（且官方把时间与 UUID 做成**可注入**
    ///   的 provider，为了 deterministic / replay-safe）⇒ ⇒ 我们用 UUID v4。
    #[serde(rename = "id", default)]
    pub id: String,
    /// 官方 `Timestamp`（`json:"timestamp"`，**必上线**）—— 事件发生的时间。
    ///
    /// ⚠️ 官方是 `time.Time` ⇒ ⇒ 线上是 **RFC3339** ⇒ ⇒ 我们用
    ///   `chrono::DateTime<Utc>`（serde 逐字输出 RFC3339）。
    #[serde(rename = "timestamp", default = "now_utc")]
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// 官方 `InvocationID`（`json:"invocationId"`，**必上线**）—— **本次运行**那一枚。
    ///
    /// ⚠️ 官方口径（逐字）：*「history is attributed to a run by invocation ID,
    ///   not by this name」* ⇒ ⇒ 我们的 **run id** 就是它。
    #[serde(rename = "invocationId", default)]
    pub invocation_id: String,
    /// 官方 `isolationScope`：这条事件属于哪个分支作用域。
    #[serde(rename = "isolationScope", default, skip_serializing_if = "Option::is_none")]
    pub isolation_scope: Option<String>,
    /// 官方 `author`：发出这条事件的名字（我们的节点名）。
    #[serde(rename = "author", default)]
    pub author: String,
    /// 官方 `actions`（**必上线**）—— 事件带的动作。
    #[serde(rename = "actions", default)]
    pub actions: EventActions,
    /// 官方 `routes` — **字符串数组**（官方匹配也按字符串比）。
    #[serde(rename = "routes", default, skip_serializing_if = "Vec::is_empty")]
    pub routes: Vec<String>,
    /// 官方 `requestedInput`：非空 ⇒ 这个节点在**等人回答**，马上要暂停。
    #[serde(rename = "requestedInput", default, skip_serializing_if = "Option::is_none")]
    pub requested_input: Option<RequestInput>,
    /// 官方 `output`：节点产出的东西。
    #[serde(rename = "output", default, skip_serializing_if = "Option::is_none")]
    pub output: Option<serde_json::Value>,
    /// 官方 `nodeInfo`：这次激活里是哪个节点发的。
    #[serde(rename = "nodeInfo")]
    pub node_info: NodeInfo,
}

/// 缺时间戳时的兜底（官方是 provider 注入的 ⇒ ⇒ 我们用「现在」）。
fn now_utc() -> chrono::DateTime<chrono::Utc> {
    chrono::Utc::now()
}

impl Event {
    /// 官方 `NewEvent(ctx, invocationID)` 的形状 —— **出厂就带**那四样：
    /// `id`（UUID）／`timestamp`（RFC3339）／`invocationId`／`actions`
    /// （两个 delta map **都被分配** ⇒ ⇒ 线上是 `{}` 而不是缺席）。
    /// ⚠️ **默认档**：官方 `NewEvent` 从 **ctx** 上取时间／id ⇒ ⇒ ctx 没装
    ///   provider ⇒ ⇒ 官方回落**墙钟 ＋ 随机 UUID v4** ⇒ ⇒ 我们这一档**逐字
    ///   一致**（`Platform::default()`）。
    pub fn new(invocation_id: impl Into<String>, author: impl Into<String>) -> Self {
        Self::new_with(&Platform::default(), invocation_id, author)
    }

    /// 官方 `NewEvent(ctx, invocationID)` —— **ctx 那一格换成 `Platform`**。
    ///
    /// ⚠️ **官方为什么要留这个口子**（逐字）：*「a time or UUID provider installed
    ///   on ctx … controls them. This lets callers such as workflow engines
    ///   produce deterministic, replay-safe events.」* ⇒ ⇒ 注入 ⇒ ⇒ **同一份
    ///   输入重放两遍 ⇒ ⇒ 得到逐字相同的一串事件**（可 diff、可回放、可当
    ///   金标准）⇒ ⇒ 不注入 ⇒ ⇒ 每次重放得到**另一串** id 与时间戳。
    pub fn new_with(
        platform: &Platform,
        invocation_id: impl Into<String>,
        author: impl Into<String>,
    ) -> Self {
        Self {
            id: platform.new_uuid(),
            timestamp: platform.now(),
            invocation_id: invocation_id.into(),
            isolation_scope: None,
            author: author.into(),
            actions: EventActions::default(),
            routes: Vec::new(),
            requested_input: None,
            output: None,
            node_info: NodeInfo::new(""),
        }
    }
}
