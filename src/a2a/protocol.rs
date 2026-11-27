use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::a2a::card::AgentCard;

pub const JSONRPC_VERSION: &str = "2.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: serde_json::Value,
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
}

impl JsonRpcRequest {
    pub fn new(method: impl Into<String>, params: Option<serde_json::Value>) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_string(),
            id: serde_json::Value::Number(1.into()),
            method: method.into(),
            params,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

impl JsonRpcResponse {
    pub fn success(id: serde_json::Value, result: serde_json::Value) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn error(id: serde_json::Value, error: JsonRpcError) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_string(),
            id,
            result: None,
            error: Some(error),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl JsonRpcError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }

    pub fn with_data(mut self, data: serde_json::Value) -> Self {
        self.data = Some(data);
        self
    }
}

pub const ERR_PARSE_ERROR: i32 = -32700;
pub const ERR_INVALID_REQUEST: i32 = -32600;
pub const ERR_METHOD_NOT_FOUND: i32 = -32601;
pub const ERR_INVALID_PARAMS: i32 = -32602;
pub const ERR_INTERNAL_ERROR: i32 = -32603;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: MessageRole,
    pub parts: Vec<MessagePart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}
// ── 「回答上限」那一格（2026-11-27 第六刀）────────────────────────────
//
// ⚠️ **为什么住在 wire 这一层**：这一格的**定义**（上限住在哪、怎么读）
//   **只能有一份** ⇒ ⇒ 对面读得懂的形状由 **wire** 定义
//   ⇒ ⇒ 端脑只管把它送过来；对面（大脑／叶区）**共用**这一个读法
//   ⇒ ⇒ 不许每一边各写一份「怎么找 max_tokens」。

/// The prefix the telencephalon packs its metadata map under
/// (`metadata.name`).
pub const TELENCEPHALON_META_PREFIX: &str = "__telencephalon_meta_v1__";
/// The pre-rename spelling of the same channel.
pub const CORTEX_META_PREFIX: &str = "__cortex_meta_v1__";

/// Decode the metadata map the telencephalon packs into `metadata.name`.
///
/// ⚠️ A peer that puts the structured metadata straight into `name`
///   (no prefix) is accepted too.
pub fn decode_packed_metadata(name: &str) -> Option<serde_json::Value> {
    if let Some(payload) = name
        .strip_prefix(TELENCEPHALON_META_PREFIX)
        .or_else(|| name.strip_prefix(CORTEX_META_PREFIX))
    {
        return serde_json::from_str::<serde_json::Value>(payload).ok();
    }
    let parsed = serde_json::from_str::<serde_json::Value>(name).ok()?;
    if parsed.is_object() { Some(parsed) } else { None }
}

/// **值 → 上限** —— **唯一一份**「怎么把这一格变成数字」的读法。
///
/// ⚠️ **值装不进 `u32` ⇒ ⇒ 不猜**（不给上游发错数字）。
/// ⚠️ **为什么单独一份**：两种 map（`std::collections::HashMap` 与
///   `serde_json::Map`）**类型不同** ⇒ ⇒ 「查表」按形状分，
///   而「这个值是多少」**只有这一处说了算**。
pub fn cap_from_value(v: &serde_json::Value) -> Option<u32> {
    v.as_u64().and_then(|n| u32::try_from(n).ok())
}

/// **回答的上限**（token 数）—— 从**一份** `serde_json::Map` 里读出来。
pub fn max_tokens_from_metadata(
    metadata: &serde_json::Map<String, serde_json::Value>,
) -> Option<u32> {
    metadata.get("max_tokens").and_then(cap_from_value)
}

/// **这一轮回答的上限** —— 从**消息自己的**元数据里读出来。
///
/// ⚠️ **两读法**：**直接键** `max_tokens`（端脑过线时摊进 `metadata` 的那一格）
///   ＋ **`metadata.name` 里打包**的那一份 ⇒ ⇒ 少认一个 ⇒ ⇒ 「有的路径生效、
///   有的路径不生效」。
///
/// ⚠️ **上限是「回答」的上限** ⇒ ⇒ 分类那一跳**不继承**它。
pub fn extract_max_tokens(message: &Message) -> Option<u32> {
    let metadata = message.metadata.as_ref()?;
    if let Some(cap) = metadata.get("max_tokens").and_then(cap_from_value) {
        return Some(cap);
    }
    let name = metadata.get("name").and_then(|v| v.as_str())?;
    let packed = decode_packed_metadata(name)?;
    cap_from_value(packed.get("max_tokens")?)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    User,
    Agent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MessagePart {
    Text { text: String },
    File { file: FilePart },
    Data { data: serde_json::Value },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePart {
    pub mime_type: String,
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub status: TaskStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<Vec<Artifact>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStatus {
    pub state: TaskState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum TaskState {
    Submitted,
    Working,
    InputRequired,
    Completed,
    Failed,
    Canceled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub parts: Vec<MessagePart>,
    pub index: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub append: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushNotificationConfig {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskSendParams {
    pub id: String,
    pub message: Message,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub push_notification: Option<PushNotificationConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskGetParams {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskCancelParams {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentsGetParams {
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentsPublishParams {
    pub agent: AgentCard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushNotificationConfigParams {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}
