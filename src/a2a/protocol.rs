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

// ── 「上限住在哪」这一格的**形状清单**（2026-12-03 第十一刀）────────────
//
// ⚠️ **为什么这份清单住在 synapse（定义那一步）**：这一格的**定义**
//   （上限住在哪、怎么读）**只能有一份** ⇒ ⇒ 它的**形状覆盖**
//   （哪几档元数据都认）必须钉在**定义那一步** ⇒ ⇒ 否则别处再抄一份时，
//   **没有任何判据**钉着「还认这几档」。
//
// ⚠️ **三档形状**：
//   ❶ **直接键** `metadata.max_tokens`（叶区节点那条路：参数摊成直接键）
//   ❷ **前缀打包** `metadata.name`（shadow API / A2A 过线那条路）
//      —— 两个前缀都认（新拼写 `__telencephalon_meta_v1__` ＋ 旧拼写
//      `__cortex_meta_v1__`）
//   ❸ **裸 JSON 对象**直接放进 `metadata.name`（对等端这么放也认）
//
// ⚠️ **不许猜**：值装不进 `u32` ⇒ ⇒ `None`（不给上游发错数字）。
#[cfg(test)]
mod tests {
    use super::*;

    fn message_with_metadata(entries: &[(&str, serde_json::Value)]) -> Message {
        let mut metadata = std::collections::HashMap::new();
        for (k, v) in entries {
            metadata.insert((*k).to_string(), v.clone());
        }
        Message {
            role: MessageRole::User,
            parts: vec![MessagePart::Text {
                text: "hi".to_string(),
            }],
            metadata: Some(metadata),
        }
    }

    /// **❶ 直接键**那一档（叶区节点那条路）。
    #[test]
    fn the_direct_metadata_key_is_the_cap() {
        let m = message_with_metadata(&[("max_tokens", serde_json::json!(64))]);
        assert_eq!(extract_max_tokens(&m), Some(64));
    }

    /// **❷ 前缀打包**那一档 —— 两个前缀都认。
    #[test]
    fn both_packed_prefixes_are_the_cap() {
        for prefix in [TELENCEPHALON_META_PREFIX, CORTEX_META_PREFIX] {
            let payload = serde_json::json!({ "max_tokens": 128 }).to_string();
            let name = format!("{}{}", prefix, payload);
            let m = message_with_metadata(&[("name", serde_json::json!(name))]);
            assert_eq!(
                extract_max_tokens(&m),
                Some(128),
                "前缀 {} 那一档必须认",
                prefix
            );
        }
    }

    /// **❸ 裸 JSON 对象**那一档（对等端直接把结构化元数据放进 `name`）。
    ///
    /// ⚠️ **这一档端脑的自抄漏掉了** ⇒ ⇒ 同一个上限，对面生效、端脑不生效。
    #[test]
    fn a_bare_json_object_in_the_name_is_the_cap() {
        let name = serde_json::json!({ "max_tokens": 128 }).to_string();
        let m = message_with_metadata(&[("name", serde_json::json!(name))]);
        assert_eq!(extract_max_tokens(&m), Some(128));
    }

    /// **没有 ⇒ None**（且不许 panic）。
    #[test]
    fn no_cap_reads_as_none() {
        // 没有元数据。
        let bare = Message {
            role: MessageRole::User,
            parts: vec![MessagePart::Text {
                text: "hi".to_string(),
            }],
            metadata: None,
        };
        assert_eq!(extract_max_tokens(&bare), None);

        // 有元数据但没有那一格。
        let other = message_with_metadata(&[("skill", serde_json::json!("chat"))]);
        assert_eq!(extract_max_tokens(&other), None);

        // `name` 不是 JSON。
        let not_json = message_with_metadata(&[("name", serde_json::json!("hello"))]);
        assert_eq!(extract_max_tokens(&not_json), None);

        // `name` 是 JSON 但不是对象。
        let not_object = message_with_metadata(&[("name", serde_json::json!("[1,2]"))]);
        assert_eq!(extract_max_tokens(&not_object), None);

        // 值不是数字。
        let not_number = message_with_metadata(&[("max_tokens", serde_json::json!("eighty"))]);
        assert_eq!(extract_max_tokens(&not_number), None);
    }

    /// **装不进 `u32` ⇒ 不猜**（不给上游发错数字）。
    #[test]
    fn a_cap_that_does_not_fit_u32_is_not_guessed() {
        let too_big = message_with_metadata(&[("max_tokens", serde_json::json!(u64::MAX))]);
        assert_eq!(extract_max_tokens(&too_big), None);

        let negative = message_with_metadata(&[("max_tokens", serde_json::json!(-1))]);
        assert_eq!(extract_max_tokens(&negative), None);
    }

    /// **`decode_packed_metadata` 自己的形状清单**（2026-12-03 第十二刀）。
    ///
    /// ⚠️ **为什么单独钉这一层**：端脑那份「怎么读打包元数据」的旧口径
    ///   （只认两个前缀）**删掉了** ⇒ ⇒ 「哪几档形状算数」**只有这一份**
    ///   ⇒ ⇒ 它的形状清单必须**钉在定义的所在地**（这里）。
    #[test]
    fn the_decoder_reads_both_prefixes_and_a_bare_object() {
        // ❶ 前缀 ＋ 对象：两个前缀都认。
        for prefix in [TELENCEPHALON_META_PREFIX, CORTEX_META_PREFIX] {
            let name = format!("{}{}", prefix, serde_json::json!({ "a": 1 }));
            let decoded = decode_packed_metadata(&name).expect("前缀那一档必须认");
            assert_eq!(decoded.get("a").and_then(|v| v.as_u64()), Some(1));
        }
        // ❷ 裸 JSON 对象：对面也认这一档。
        let bare = serde_json::json!({ "a": 2 }).to_string();
        let decoded = decode_packed_metadata(&bare).expect("裸 JSON 对象那一档必须认");
        assert_eq!(decoded.get("a").and_then(|v| v.as_u64()), Some(2));
    }

    #[test]
    fn the_decoder_rejects_what_is_not_a_packed_object() {
        // ❸ 不是 JSON（普通函数名）。
        assert!(decode_packed_metadata("plain function name").is_none());
        // ❹ 空串。
        assert!(decode_packed_metadata("").is_none());
        // ❺ 裸 JSON 但**不是对象**（数组／标量）⇒ ⇒ 不算打包好的元数据。
        assert!(decode_packed_metadata("[1,2]").is_none());
        assert!(decode_packed_metadata("42").is_none());
        // ❻ 前缀 ＋ 解析不出来的载荷。
        assert!(decode_packed_metadata(&format!("{}not-json", TELENCEPHALON_META_PREFIX)).is_none());
        assert!(decode_packed_metadata(&format!("{}not-json", CORTEX_META_PREFIX)).is_none());
    }

    /// **前缀 ＋ 非对象载荷**这一档是「wire 层看得见、取 map 的那层看不见」。
    ///
    /// ⚠️ **为什么钉住这一档**：它是两层之间的**边界** ⇒ ⇒ 谁把它改成
    ///   「wire 层也滤掉」，端脑那一侧的行为**一字未变**；谁把它改成
    ///   「端脑也照收」，端脑那一侧**会**多认一档 ⇒ ⇒ ⇒ 所以这一档必须
    ///   **有判据**，不许靠「顺手」改。
    #[test]
    fn a_prefixed_non_object_payload_is_visible_here_but_not_a_map() {
        let name = format!("{}42", TELENCEPHALON_META_PREFIX);
        let decoded = decode_packed_metadata(&name).expect("前缀 ＋ 标量载荷：wire 层看得见");
        assert!(decoded.is_number(), "这一档不是 map ⇒ ⇒ 是标量本身");
        assert!(decoded.as_object().is_none(), "取 map 的那一层会把它滤掉");
    }
}
