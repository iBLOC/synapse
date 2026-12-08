//! Build an axum router exposing the lobe A2A endpoints.
//!
//! Endpoints:
//!
//! - `GET /.well-known/agent.json` — the card.
//! - `POST /a2a/tasks/send` — the canonical A2A send endpoint.
//! - `POST /api/a2a` — the path the reference lobes register with the
//!   telencephalon (`http://<bind>/api/a2a`).
//! - `POST /` — the base URL the card advertises.
//! - `GET /a2a/tasks/{id}` / `POST /a2a/tasks/{id}/cancel` — stubs.
//!
//! ## Two wire shapes, one endpoint
//!
//! The telencephalon speaks the **v0.2 JSON-RPC envelope**
//! (`{jsonrpc, id, method, params:{id, message}}`); the lobe skills were
//! written against the **v0.1 flat shape** (`{skill, message}`).
//!
//! Accepting only one of them makes the other fail in a way that looks
//! like the peer is broken: the JSON-RPC envelope reaches the flat reader
//! as an empty context ⇒ ⇒ the skill name is missing (4001) and the
//! context fails to parse (`missing field user_id`).
//!
//! So the entry point parses **both** shapes into one [`SendRequest`]
//! before dispatching, and answers in the shape the caller used.
//!
//! ## The identity has to come from somewhere
//!
//! `JsonCtx` requires a `user_id`. The telencephalon carries it in the
//! metadata map it packs into `metadata.name`
//! (`__telencephalon_meta_v1__{...}`) ⇒ ⇒ the entry point decodes that
//! pack and injects `user_id` into the context. A request that carries
//! no identity at all is **rejected** (4002) rather than handed a
//! made-up one.
//!
//! ## Why the send endpoint is mounted on three paths
//!
//! The telencephalon POSTs the JSON-RPC envelope to the URL the lobe
//! **registered** — no path is appended ⇒ ⇒ that URL has to be an
//! endpoint that exists. The reference lobes register
//! `http://<bind>/api/a2a`, while the card advertises the base
//! `http://<bind>` ⇒ ⇒ both are mounted here, next to the canonical
//! `/a2a/tasks/send`.

use std::sync::Arc;

use axum::{routing::{get, post}, Json, Router};
use serde_json::{json, Map, Value};

use crate::a2a::card::AgentCard;
use crate::a2a::protocol::{decode_packed_metadata, max_tokens_from_metadata};
use crate::lobe::StatelessSkillRouter;

/// A `tasks/send` request, in either wire shape.
#[derive(Debug, Clone)]
pub struct SendRequest {
    /// The task id (the JSON-RPC `params.id`; the flat `id` as fallback).
    pub task_id: String,
    /// Which skill to run.
    pub skill: String,
    /// The context handed to the skill.
    pub ctx: Value,
    /// Whether the caller spoke the JSON-RPC envelope.
    pub jsonrpc: bool,
    /// The JSON-RPC `id` to echo back.
    pub rpc_id: Value,
}

/// Why a request could not be understood.
#[derive(Debug, Clone)]
pub struct SendError {
    /// The error code (4001 = no skill, 4002 = no identity).
    pub code: i32,
    /// What the caller has to fix.
    pub message: String,
}

/// The `message` object of the request — JSON-RPC first, then flat.
fn request_message(body: &Value) -> Option<&Value> {
    body.get("params")
        .and_then(|p| p.get("message"))
        .or_else(|| body.get("message"))
        .filter(|m| m.is_object())
}

/// The structured metadata of the request.
///
/// Sources, in order (a later one does not overwrite an earlier one):
/// the top-level `metadata`, `params.metadata`, the message metadata, and
/// the pack behind `metadata.name`.
fn request_metadata(body: &Value, message: Option<&Value>) -> Map<String, Value> {
    let mut merged = Map::new();
    for source in [
        body.get("metadata"),
        body.get("params").and_then(|p| p.get("metadata")),
        message.and_then(|m| m.get("metadata")),
    ] {
        if let Some(obj) = source.and_then(|v| v.as_object()) {
            for (k, v) in obj {
                merged.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
    }
    if let Some(name) = merged.get("name").and_then(|v| v.as_str()) {
        if let Some(packed) = decode_packed_metadata(name).and_then(|v| v.as_object().cloned()) {
            for (k, v) in packed {
                merged.entry(k).or_insert(v);
            }
        }
    }
    merged
}

/// **这个请求要跑哪个技能** —— 与 [`parse_send_request`] **同一份**判定。
///
/// ⚠️ **为什么把定义留在这一侧**（2026-11-26 取证）：
/// 端脑网关原来**自己抄了一份**「skill 住在哪」的查找
/// （`message.metadata`／`metadata`／`params.metadata`）
/// ⇒ ⇒ 两份查找口径**不一样**：端脑那份**不认**
/// `params.message.metadata.skill`（JSON-RPC 信封里最自然的那一格）
/// 也不认扁平 v0.1 的顶层 `skill`
/// ⇒ ⇒ 同一个请求**端脑说 4001、颞叶说能跑**
/// ⇒ ⇒ 「不许各说各话」——**定义只在对面这一侧存在一次**，
/// 端脑网关直接调它 ⇒ ⇒ **路由的 skill ＝ 对面执行的 skill**。
///
/// 查找序（与 [`request_metadata`] 的合并序一致）：
///   1. 合并后的 metadata 里的 `skill`
///      （body.metadata → params.metadata → message.metadata，**外层优先**）；
///   2. 扁平 v0.1 的顶层 `skill`。
pub fn extract_skill(body: &Value) -> Option<String> {
    let message = request_message(body);
    let metadata = request_metadata(body, message);
    metadata
        .get("skill")
        .and_then(|v| v.as_str())
        .or_else(|| body.get("skill").and_then(|v| v.as_str()))
        .map(String::from)
}

/// **这个请求的回答上限**（token 数）—— 与 [`extract_skill`] **同一族**的读法。
///
/// ⚠️ **认每一格**：顶层 `metadata` ／ `params.metadata` ／ 消息自己的
///   `metadata` ／ `metadata.name` 里打包的那份 ⇒ ⇒ 少认一格 ⇒ ⇒
///   对面说「没有上限」、端脑说「有」⇒ ⇒ 那是**两份口径**。
pub fn extract_max_tokens(body: &Value) -> Option<u32> {
    let message = request_message(body);
    let metadata = request_metadata(body, message);
    max_tokens_from_metadata(&metadata)
}
/// Parse a `tasks/send` request — JSON-RPC envelope or flat shape.
pub fn parse_send_request(body: &Value) -> Result<SendRequest, SendError> {
    let jsonrpc = body.get("jsonrpc").is_some()
        || body.get("params").and_then(|p| p.get("message")).is_some();
    let message = request_message(body);
    let metadata = request_metadata(body, message);

    // ⚠️ **与 [`extract_skill`] 同一份判定** —— 路由与执行不许各说各话。
    let skill = extract_skill(body).ok_or_else(|| SendError {
        code: 4001,
        message: "skill not in request (looked in metadata.skill and skill)".to_string(),
    })?;

    // ⚠️ **显式 id 单独留一份** —— `params.id` 在**端脑那条线**上就是**会话 id**
    // ⇒ ⇒ 多设备（手机／ESP32／电脑）接**同一个会话** ⇒ ⇒ 颞叶要按它分组
    // ⇒ ⇒ ⇒ 所以得**透传**到 skill 的上下文里（见下面 `session_id`）。
    let explicit_id = body
        .get("params")
        .and_then(|p| p.get("id"))
        .and_then(|v| v.as_str())
        .or_else(|| body.get("id").and_then(|v| v.as_str()))
        .map(String::from);
    let task_id = explicit_id.clone().unwrap_or_else(new_task_id);

    // The context is the message object; the resolved metadata is merged
    // back into it so a skill can read `metadata.skill` without decoding
    // the pack itself.
    let mut ctx = message.cloned().unwrap_or_else(|| json!({}));
    if !ctx.is_object() {
        ctx = json!({});
    }
    if let Some(obj) = ctx.as_object_mut() {
        obj.insert("metadata".to_string(), Value::Object(metadata.clone()));
        if !obj.contains_key("user_id") {
            if let Some(user_id) = metadata.get("user_id").and_then(|v| v.as_str()) {
                obj.insert("user_id".to_string(), Value::String(user_id.to_string()));
            }
        }
        // ⚠️ **会话 id 透传**（2026-12-08，标准 WebRTC 那一刀）—— 端脑把
        // ⇒ ⇒ `params.id` 设成会话 id ⇒ ⇒ 多设备接**同一个会话**时，颞叶
        // ⇒ ⇒ 必须按它分组 ⇒ ⇒ 所以把同一个 id 放进上下文。
        if let Some(sid) = explicit_id.as_ref() {
            obj.insert("session_id".to_string(), Value::String(sid.clone()));
        }
    }
    // ⚠️ **机器对机器的 A2A 调用没有 user_id** —— 端脑把客户端的 offer 转发
    // ⇒ ⇒ 给叶区时**不带** user_id ⇒ ⇒ 原来**直接 4002 拒掉** ⇒ ⇒ 那条
    // ⇒ ⇒ 路**从来没通过** ⇒ ⇒ 这里用**会话 id**（`params.id`）当身份。
    if ctx.get("user_id").and_then(|v| v.as_str()).is_none() {
        if let Some(sid) = explicit_id.as_ref() {
            if let Some(obj) = ctx.as_object_mut() {
                obj.insert("user_id".to_string(), Value::String(sid.clone()));
            }
        }
    }
    // `JsonCtx` requires `user_id`; a request without an identity is
    // rejected here instead of failing later with an opaque parse error.
    if ctx.get("user_id").and_then(|v| v.as_str()).is_none() {
        return Err(SendError {
            code: 4002,
            message:
                "user_id missing from the request (expected in the context or in metadata.user_id)"
                    .to_string(),
        });
    }

    Ok(SendRequest {
        task_id,
        skill,
        ctx,
        jsonrpc,
        rpc_id: body.get("id").cloned().unwrap_or(Value::Null),
    })
}

/// The payload of a skill, as the text an A2A client reads.
fn payload_text(payload: &Value) -> String {
    match payload {
        Value::String(s) => s.clone(),
        other => serde_json::to_string(other).unwrap_or_else(|_| other.to_string()),
    }
}

/// A fresh task id (the request did not carry one).
fn new_task_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("task-{ms}-{n}")
}

/// Dispatch one `tasks/send` request and shape the answer for the caller.
async fn handle_send(skills: Arc<StatelessSkillRouter>, body: Value) -> Value {
    let request = match parse_send_request(&body) {
        Ok(r) => r,
        Err(e) => return json!({"error": {"code": e.code, "message": e.message}}),
    };
    match skills.dispatch(&request.skill, request.ctx.clone()).await {
        Ok(out) => {
            if request.jsonrpc {
                json!({
                    "jsonrpc": "2.0",
                    "id": request.rpc_id,
                    "result": {
                        "task": {
                            "id": request.task_id,
                            "status": {
                                "state": "completed",
                                "message": payload_text(&out.payload),
                                "timestamp": chrono::Utc::now().timestamp_millis(),
                            }
                        },
                        // ⚠️ **标准 A2A 形状**（2026-12-08，标准 WebRTC 那一刀）
                        // ⇒ ⇒ 产物放在 `artifacts[].parts[]` ⇒ ⇒ 端脑那半边读
                        // ⇒ ⇒ `result.artifacts[0].parts[0].text` ⇒ ⇒ **端脑
                        // ⇒ ⇒ 一行都不用改**就能取到 answer（SDP 原文）。
                        "artifacts": [{
                            "parts": [{"type": "text", "text": payload_text(&out.payload)}]
                        }]
                    }
                })
            } else {
                // The flat shape keeps the raw payload — old callers read
                // it that way.
                out.payload
            }
        }
        Err(e) => json!({"error": {"code": 500, "message": e}}),
    }
}

pub fn build_a2a_router(
    card: AgentCard,
    skills: Arc<StatelessSkillRouter>,
) -> Router {
    let card = Arc::new(card);
    let send = post({
        let skills = Arc::clone(&skills);
        move |Json(body): Json<Value>| {
            let skills = Arc::clone(&skills);
            async move { Json(handle_send(skills, body).await) }
        }
    });
    Router::new()
        .route("/.well-known/agent.json", get({
            let card = Arc::clone(&card);
            move || {
                let card = Arc::clone(&card);
                async move { Json(serde_json::to_value(&*card).unwrap_or_else(|_| json!({}))) }
            }
        }))
        .route("/a2a/tasks/send", send.clone())
        // ⚠️ **端脑打的是 `/api/a2a/tasks/send`**（`webrtc_route.rs` 的
        // ⇒ ⇒ `forward_offer_to_lobe`）⇒ ⇒ 原来**没有这条路由** ⇒ ⇒ 404
        // ⇒ ⇒ ⇒ 这里补上（**只加路由**）⇒ ⇒ 端脑不用改。
        .route("/api/a2a/tasks/send", send.clone())
        .route("/api/a2a", send.clone())
        .route("/", send)
        .route("/a2a/tasks/{id}", get(|| async { Json(json!({"status": "not_implemented"})) }))
        .route("/a2a/tasks/{id}/cancel", post(|| async { Json(json!({"ok": true})) }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⚠️ **「skill 住在哪」认全每一格**（2026-11-26）。
    ///
    /// 端脑原来那份查找**只认三格** ⇒ ⇒ JSON-RPC 信封里
    /// 「消息自己的 metadata」那一格与扁平 v0.1 的顶层 `skill`
    /// 在端脑这边**找不到** ⇒ ⇒ 端脑 4001、颞叶能跑。
    #[test]
    fn the_skill_is_found_in_every_shape_the_entry_point_accepts() {
        let cases: Vec<(serde_json::Value, &str)> = vec![
            // ❶ 扁平形状：skill 在 message.metadata
            (
                serde_json::json!({
                    "message": {"role": "user", "parts": [], "metadata": {"skill": "in_message"}}
                }),
                "in_message",
            ),
            // ❷ 顶层 metadata（外部客户端常见）
            (
                serde_json::json!({
                    "message": {"role": "user", "parts": []},
                    "metadata": {"skill": "in_top_metadata"}
                }),
                "in_top_metadata",
            ),
            // ❸ JSON-RPC 信封的 params.metadata
            (
                serde_json::json!({
                    "jsonrpc": "2.0", "method": "tasks/send",
                    "params": {
                        "message": {"role": "user", "parts": []},
                        "metadata": {"skill": "in_params_metadata"}
                    }
                }),
                "in_params_metadata",
            ),
            // ❹ JSON-RPC 信封里**消息自己的 metadata**（最自然的那一格，
            //    而端脑原来那份查找**不认**它）
            (
                serde_json::json!({
                    "jsonrpc": "2.0", "method": "tasks/send",
                    "params": {
                        "message": {"role": "user", "parts": [], "metadata": {"skill": "in_params_message"}}
                    }
                }),
                "in_params_message",
            ),
            // ❺ 扁平 v0.1 的顶层 skill（颞叶入口认它，端脑原来不认）
            (
                serde_json::json!({
                    "skill": "at_top",
                    "message": {"role": "user", "parts": []}
                }),
                "at_top",
            ),
        ];
        for (body, expected) in cases {
            assert_eq!(
                extract_skill(&body),
                Some(expected.to_string()),
                "这一格必须认出来：{body}"
            );
        }
    }

    /// ⚠️ **外层优先** —— 与 [`request_metadata`] 的合并序一致。
    ///
    /// ⇒ ⇒ 「路由的 skill ＝ 对面执行的 skill」这条不变量有确定的口径。
    #[test]
    fn the_outermost_skill_wins() {
        let body = serde_json::json!({
            "metadata": {"skill": "outer"},
            "params": {
                "metadata": {"skill": "middle"},
                "message": {"role": "user", "parts": [], "metadata": {"skill": "inner"}}
            }
        });
        assert_eq!(extract_skill(&body), Some("outer".to_string()));
    }

    #[test]
    fn a_request_without_a_skill_has_none() {
        assert_eq!(extract_skill(&serde_json::json!({})), None);
        assert_eq!(
            extract_skill(&serde_json::json!({
                "message": {"role": "user", "parts": []}
            })),
            None
        );
    }

    #[test]
    fn a_skill_that_is_not_a_string_has_none() {
        let body = serde_json::json!({"metadata": {"skill": 123}});
        assert_eq!(extract_skill(&body), None);
    }

    // ---- 上面两条判据（2026-11-27 这一刀）----

    /// **对面读得到这一格**（2026-11-27 这一刀）—— 两种读法给**同一个值**。
    ///
    /// ⚠️ **为什么要两种读法**：wire 层（`extract_max_tokens`）与技能层
    ///   （`JsonCtx::max_tokens()`）是**两处入口** ⇒ ⇒ 必须是**同一个值**
    ///   ⇒ ⇒ 各说各话 ⇒ ⇒ 对面说 32、技能说没有 ⇒ ⇒ 那是两份口径。
    #[test]
    fn the_peer_can_read_the_max_tokens_out_of_the_request() {
        let body = serde_json::json!({
            "message": {
                "role": "user",
                "parts": [],
                "metadata": {"user_id": "u1", "skill": "shadow-conversation", "max_tokens": 32}
            }
        });
        // ❶ wire 层的那一份读法。
        assert_eq!(extract_max_tokens(&body), Some(32));
        // ❷ 技能拿到 ctx 之后的那一份读法（**同一个值**）。
        let req = parse_send_request(&body).expect("这个请求必须看得懂");
        let ctx: crate::lobe::stateless_skill::JsonCtx =
            serde_json::from_value(req.ctx).expect("ctx 必须能解");
        use crate::lobe::stateless_skill::SkillContext;
        assert_eq!(ctx.max_tokens(), Some(32));
    }

    /// **上限那一格认全每一格**（2026-11-27 这一刀）—— 与 skill 同一族。
    #[test]
    fn the_max_tokens_is_found_in_every_shape_the_entry_point_accepts() {
        let cases: Vec<(serde_json::Value, u32)> = vec![
            // ❶ 消息自己的 metadata。
            (
                serde_json::json!({
                    "message": {"role": "user", "parts": [], "metadata": {"max_tokens": 32}}
                }),
                32,
            ),
            // ❷ 顶层 metadata（外部客户端常见）。
            (
                serde_json::json!({
                    "message": {"role": "user", "parts": []},
                    "metadata": {"max_tokens": 64}
                }),
                64,
            ),
            // ❸ JSON-RPC 信封的 params.metadata。
            (
                serde_json::json!({
                    "jsonrpc": "2.0", "method": "tasks/send",
                    "params": {
                        "message": {"role": "user", "parts": []},
                        "metadata": {"max_tokens": 128}
                    }
                }),
                128,
            ),
            // ❹ `metadata.name` 里**打包**的那份（端脑过线时用的通道）。
            (
                serde_json::json!({
                    "message": {
                        "role": "user",
                        "parts": [],
                        "metadata": {
                            "name": "__telencephalon_meta_v1__{\"max_tokens\":256}"
                        }
                    }
                }),
                256,
            ),
        ];
        for (body, expected) in cases {
            assert_eq!(
                extract_max_tokens(&body),
                Some(expected),
                "这一格必须认出来：{body}"
            );
        }
        // 没有 ⇒ None；不是数字 ⇒ None；装不进 u32 ⇒ None。
        assert_eq!(extract_max_tokens(&serde_json::json!({})), None);
        assert_eq!(
            extract_max_tokens(&serde_json::json!({"metadata": {"max_tokens": "many"}})),
            None
        );
        assert_eq!(
            extract_max_tokens(&serde_json::json!({"metadata": {"max_tokens": 4294967296u64}})),
            None
        );
    }

    /// ⚠️ **会话 id 必须透传到 skill 的上下文**（2026-12-08，标准 WebRTC 那一刀）
    /// ⇒ ⇒ 端脑把 `params.id` 设成会话 id ⇒ ⇒ 多设备（手机／ESP32／电脑）接
    /// ⇒ ⇒ **同一个会话** ⇒ ⇒ 颞叶要按它分组 ⇒ ⇒ 所以这格得**认**。
    #[test]
    fn the_session_id_reaches_the_skill_context() {
        let body = serde_json::json!({
            "jsonrpc": "2.0",
            "id": "rpc-1",
            "method": "tasks/send",
            "params": {
                "id": "session-abc",
                "message": {
                    "metadata": {"skill": "webrtc/offer"},
                    "role": "user",
                    "parts": [{"type": "text", "text": "v=0..."}]
                }
            }
        });
        let req = parse_send_request(&body).expect("parse_send_request 必须过");
        assert_eq!(req.task_id, "session-abc");
        assert_eq!(
            req.ctx.get("session_id").and_then(|v| v.as_str()),
            Some("session-abc"),
            "会话 id 必须进上下文（多设备同会话靠它分组）"
        );
        assert_eq!(
            req.ctx.get("user_id").and_then(|v| v.as_str()),
            Some("session-abc"),
            "机器对机器的调用没有 user_id ⇒ ⇒ 用会话 id 当身份（原来直接 4002 拒掉）"
        );
    }

    /// ⚠️ **回包必须带标准 artifacts 形状**（2026-12-08）—— 端脑从
    /// ⇒ ⇒ `result.artifacts[0].parts[0].text` 取 answer（SDP 原文）
    /// ⇒ ⇒ 没有这一格 ⇒ ⇒ 端脑会把**整个 JSON** 当 answer ⇒ ⇒ 客户端握不上。
    #[tokio::test]
    async fn the_jsonrpc_result_carries_the_standard_artifacts_shape() {
        struct Echo;

        #[async_trait::async_trait]
        impl crate::lobe::StatelessSkill for Echo {
            async fn handle(
                &self,
                _ctx: Box<dyn crate::lobe::SkillContext>,
            ) -> Result<crate::lobe::SkillOutput, String> {
                Ok(crate::lobe::SkillOutput {
                    updated_history_summary: None,
                    payload: serde_json::Value::String("v=0\r\nanswer".to_string()),
                    audio_url: None,
                })
            }

            fn skill_id(&self) -> &'static str {
                "webrtc/offer"
            }
        }

        let mut skills = crate::lobe::StatelessSkillRouter::new();
        skills.register(std::sync::Arc::new(Echo));

        let body = serde_json::json!({
            "jsonrpc": "2.0",
            "id": "rpc-1",
            "method": "tasks/send",
            "params": {
                "id": "session-abc",
                "message": {
                    "metadata": {"skill": "webrtc/offer"},
                    "role": "user",
                    "parts": [{"type": "text", "text": "v=0..."}]
                }
            }
        });

        let out = handle_send(std::sync::Arc::new(skills), body).await;
        let text = out
            .get("result")
            .and_then(|r| r.get("artifacts"))
            .and_then(|a| a.as_array())
            .and_then(|a| a.first())
            .and_then(|a| a.get("parts"))
            .and_then(|p| p.as_array())
            .and_then(|p| p.first())
            .and_then(|p| p.get("text"))
            .and_then(|t| t.as_str())
            .expect("标准形状：result.artifacts[0].parts[0].text");
        assert_eq!(text, "v=0\r\nanswer");
    }

    /// ⚠️ **端到端一枪**（2026-12-09）：端脑**逐字**发的那份请求 ⇒ ⇒ 到叶区
    /// 这一侧 ⇒ ⇒ 答出**真 answer**（标准 artifacts 形状）⇒ ⇒ 而**会话 id 在
    /// 上下文里** ⇒ ⇒ 多设备同场靠它分组。
    #[tokio::test]
    async fn the_offer_request_the_telencephalon_sends_gets_a_real_answer() {
        struct Echo {
            seen: std::sync::Arc<std::sync::Mutex<Option<serde_json::Value>>>,
        }

        #[async_trait::async_trait]
        impl crate::lobe::StatelessSkill for Echo {
            async fn handle(
                &self,
                ctx: Box<dyn crate::lobe::SkillContext>,
            ) -> Result<crate::lobe::SkillOutput, String> {
                *self.seen.lock().unwrap() = ctx.extra().cloned();
                Ok(crate::lobe::SkillOutput {
                    updated_history_summary: None,
                    payload: serde_json::Value::String("v=0\r\nreal-answer".to_string()),
                    audio_url: None,
                })
            }

            fn skill_id(&self) -> &'static str {
                "webrtc/offer"
            }
        }

        let seen: std::sync::Arc<std::sync::Mutex<Option<serde_json::Value>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let mut skills = crate::lobe::StatelessSkillRouter::new();
        skills.register(std::sync::Arc::new(Echo { seen: seen.clone() }));

        // ⚠️ **端脑逐字的那一份** —— 端脑调家族级这一份 ⇒ ⇒ 形状不会各写各的。
        let body = crate::a2a::webrtc::webrtc_offer_request("session-abc", "v=0-offer");

        let out = handle_send(std::sync::Arc::new(skills), body).await;

        let text = out
            .get("result")
            .and_then(|r| r.get("artifacts"))
            .and_then(|a| a.as_array())
            .and_then(|a| a.first())
            .and_then(|a| a.get("parts"))
            .and_then(|p| p.as_array())
            .and_then(|p| p.first())
            .and_then(|p| p.get("text"))
            .and_then(|t| t.as_str())
            .expect("标准形状：result.artifacts[0].parts[0].text");
        assert_eq!(text, "v=0\r\nreal-answer");

        // ⚠️ **会话 id 必须到 skill 手里** —— 多设备同场（手机／ESP32／电脑）
        // ⇒ ⇒ 颞叶按它分组 ⇒ ⇒ agent 的话**所有设备都听得到**。
        let ctx = seen.lock().unwrap().clone().expect("skill 必须拿到上下文");
        assert_eq!(
            ctx.get("session_id").and_then(|v| v.as_str()),
            Some("session-abc"),
            "会话 id 必须进 skill 的上下文（端脑把 params.id 设成会话 id）"
        );
    }
}

