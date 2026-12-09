//! **WebRTC 信令那一跳的契约** —— 端脑发、颞叶收。
//!
//! ## 这一格归谁
//!
//! ⚠️ 「发侧形状」只有端脑一个使用者 ⇒ ⇒ 它**自己手搓**了一份 `json!` ⇒ ⇒
//! ⇒ 那份把 `params.id` 设成**随机 task id** ⇒ ⇒ 颞叶按会话分组的那一格
//! ⇒ ⇒ **在真链路上是空的** ⇒ ⇒ 多设备同场 ⇒ ⇒ 各听各的。
//! ⇒ ⇒ 所以「发侧形状」归**家族级 crate**（这里）⇒ ⇒ 端脑**调它** ⇒ ⇒
//! ⇒ ⇒ 「不许各写各的」这一族**结构上**不可能复发。
//!
//! ## 三份形状
//!
//! · [`webrtc_offer_request`] —— 转发 offer 给叶区的那份（`params.id` ＝ **会话 id**）
//! · [`webrtc_ice_request`] —— 转发 ICE candidate 的那份（同一个会话 id）
//! · [`extract_answer_sdp`] —— 从叶区回包里取**纯 SDP**（只认标准形状）
//!
//! ## ⚠️ 不许有 echo 兜底
//!
//! 叶区没答 ⇒ ⇒ **没有 answer** ⇒ ⇒ 端脑必须**响亮报错**
//! （`SignalingMessage::Error`）⇒ ⇒ 把客户端自己的 SDP 当 answer 发回去 ⇒ ⇒
//! ⇒ 客户端握不上 ⇒ ⇒ 而端脑日志还写「forwarded offer to lobe」⇒ ⇒
//! ⇒ **失败长得像成功**。

use serde_json::{json, Value};

/// 叶区那一侧的 skill 名（颞叶的 `webrtc/offer` 别名 —— 端脑一行都不用改）。
pub const OFFER_SKILL: &str = "webrtc/offer";

/// ICE candidate 那一侧的 skill 名。
pub const ICE_SKILL: &str = "webrtc/ice";

/// **转发 offer 给叶区的那份请求** —— 端脑逐字用它。
///
/// ⚠️ **`params.id` ＝ 会话 id**（不是随机 task id）—— 叶区把 `params.id`
/// 当**会话 id** 注入 skill 上下文（`session_id`）⇒ ⇒ 多设备（手机／ESP32／电脑）
/// 接**同一个会话** ⇒ ⇒ 颞叶按它分组 ⇒ ⇒ agent 的话**所有设备都听得到**。
pub fn webrtc_offer_request(session_id: &str, sdp: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": session_id,
        "method": "tasks/send",
        "params": {
            "id": session_id,
            "message": {
                "metadata": { "skill": OFFER_SKILL },
                "role": "user",
                "parts": [{ "type": "text", "text": sdp }]
            }
        }
    })
}

/// **转发 ICE candidate 的那份请求** —— 同一个会话 id。
pub fn webrtc_ice_request(session_id: &str, candidate: &Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": session_id,
        "method": "tasks/send",
        "params": {
            "id": session_id,
            "message": {
                "metadata": { "skill": ICE_SKILL },
                "role": "user",
                "parts": [{ "type": "text", "text": candidate.to_string() }]
            }
        }
    })
}

/// **从叶区回包里取纯 SDP** —— 只认**标准形状**。
///
/// ⚠️ **不许兜底成整段 JSON** —— 端脑原来那句 `body.to_string()` ⇒ ⇒
/// ⇒ 客户端把一坨 JSON 当 SDP ⇒ ⇒ 握不上 ⇒ ⇒ **失败长得像成功**。
///
/// ⚠️ **认两格**（标准 artifacts ＋ 旧的扁平 parts）⇒ ⇒ 但**只认**这两格 ⇒ ⇒
/// ⇒ 别的形状一律 `None` ⇒ ⇒ 端脑据此**响亮报错**。
pub fn extract_answer_sdp(body: &Value) -> Option<String> {
    let result = body.get("result")?;
    if let Some(text) = result
        .get("artifacts")?
        .as_array()?
        .first()?
        .get("parts")?
        .as_array()?
        .first()?
        .get("text")?
        .as_str()
    {
        return Some(text.to_string());
    }
    result
        .get("parts")?
        .as_array()?
        .first()?
        .get("text")?
        .as_str()
        .map(|s| s.to_string())
}


/// **叶区地址 ⇒ ⇒ A2A 入口** —— 端脑转发时要用的那个**完整 endpoint**。
///
/// ⚠️ **两种形状都在真链路上出现过**：
/// · 叶区公布的 url **含** `/api/a2a`（AgentCard 的语义＝**入口**）⇒ ⇒ 补 `/tasks/send`；
/// · 叶区公布的 url 是 **base**（不含 `/api/a2a`）⇒ ⇒ 补 `/api/a2a/tasks/send`。
/// ⇒ ⇒ 不许各写各的（端脑一处拼一次、别处拼一次 ⇒ ⇒ 形状迟早对不上）
/// ⇒ ⇒ 这一族**归这里**。
pub fn a2a_tasks_send_endpoint(lobe_url: &str) -> String {
    let base = lobe_url.trim_end_matches('/');
    if base.ends_with("/api/a2a") {
        format!("{base}/tasks/send")
    } else {
        format!("{base}/api/a2a/tasks/send")
    }
}

/// **叶区对 ICE 候选的回执** —— 候选**真的**被用起来没有。
///
/// ⚠️ **这一格是「失败要说真话」的落点** —— 端脑原来把 ICE 转发出去
/// ⚠️ ⇒ ⇒ 完全静默（只写日志）⇒ ⇒ 客户端不知道候选到达了没到
/// ⚠️ ⇒ ⇒ ⇒ 不知道「加进 peer connection 了没」⇒ ⇒ ⇒ ⇒ 现在额叶把结果**吐出来**
/// ⚠️ ⇒ ⇒ ⇒ 端脑把它**转述**给客户端⇒ ⇒ ⇒ 判据才能站在接收方。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IceAck {
    /// 候选**真的**加进 peer connection 了没有。
    pub applied: bool,
    /// 加进了几个参与者（多设备同场 ⇒ ⇒ 不止一个）。
    pub applied_participants: u64,
    /// 叶区说的失败原因（如有）。
    pub apply_error: Option<String>,
}

/// **从叶区回包里取 ICE 回执** —— 只认**标准形状**。
///
/// ⚠️ **回包的文本是额叶 payload 的 JSON**（A2A 层把非字符串的
/// ⚠️ payload 序列化成字符串）⇒ ⇒ 它是 `{"candidate_applied":…}`
/// ⚠️ ⇒ ⇒ 而不是纯 SDP ⇒ ⇒ 两种文本的**取法不同**⇒ ⇒ 分开写。
///
/// ⚠️ **叶区没给回执 ⇒ ⇒ `None`** ⇒ ⇒ 端脑据此**响声报错**（不许默认「成功」）。
pub fn extract_ice_ack(body: &Value) -> Option<IceAck> {
    let text = body
        .get("result")?
        .get("artifacts")?
        .as_array()?
        .first()?
        .get("parts")?
        .as_array()?
        .first()?
        .get("text")?
        .as_str()
        .or_else(|| {
            body.get("result")?
                .get("parts")?
                .as_array()?
                .first()?
                .get("text")?
                .as_str()
        })?;
    let payload: Value = serde_json::from_str(text).ok()?;
    let applied = payload.get("candidate_applied")?.as_bool()?;
    Some(IceAck {
        applied,
        applied_participants: payload
            .get("applied_participants")
            .and_then(|v| v.as_u64())
            .unwrap_or(0),
        apply_error: payload
            .get("apply_error")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    })
}

// ── 媒体面那一族（端脑 ⇄ 叶区 的媒体通道）────────────────────────────────
//
// ⚠️ **为什么媒体面的线形也归家族级**（2026-12-09，媒体面搬进端脑那一刀）
// ⇒ ⇒ 用户逐字：「webrtc服务在大脑中 大脑那边的webrtc客户端也在大脑中
// ⇒ ⇒ 音频转发给颞叶 ……」⇒ ⇒ **端脑持 peer connection**，颞叶只做大脑那一侧
// ⇒ ⇒ ⇒ 两边之间要有一条**媒体通道** ⇒ ⇒ 那条通道的**线形**不许各写各的
// ⇒ ⇒ ⇒ 端脑一份、颞叶一份 ⇒ ⇒ 形状迟早对不上 ⇒ ⇒ ⇒ 归这里。

/// 媒体面 skill 名 —— 端脑让叶区**接上媒体通道**的那一腿。
pub const MEDIA_SKILL: &str = "webrtc/media";

/// 帧的种类：**音频**（裸 Opus 载荷）。
pub const FRAME_KIND_OPUS: u8 = 1;
/// 帧的种类：**事件**（这一轮怎么了 —— JSON 文本）。
pub const FRAME_KIND_EVENT: u8 = 2;
/// 帧的种类：**回执**（收到几帧音频 —— 判据站在接收方）。
pub const FRAME_KIND_ACK: u8 = 3;

/// 一帧最多多少字节 —— **离谱的帧长当协议错误**（不许拿它当内存炸弹）。
pub const MAX_MEDIA_FRAME: usize = 1 << 20;

/// 端脑让叶区**接上媒体通道**的那份请求 —— 同一个会话 id。
pub fn webrtc_media_request(session_id: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": session_id,
        "method": "tasks/send",
        "params": {
            "id": session_id,
            "message": {
                "metadata": { "skill": MEDIA_SKILL },
                "role": "user",
                "parts": [{ "type": "text", "text": session_id }]
            }
        }
    })
}

/// 媒体帧的线形 —— **[kind: u8][len: u32 大端][payload]**。
pub fn encode_media_frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + payload.len());
    out.push(kind);
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
    out
}

/// 从缓冲区里**解出**若干帧 —— 解不完整的**留在缓冲区里**等下一段。
///
/// ⚠️ **帧长离谱 ⇒ ⇒ 协议错误** —— 不许拿一个 4 GB 的帧长去分配内存。
pub fn decode_media_frames(buf: &mut Vec<u8>) -> Result<Vec<(u8, Vec<u8>)>, String> {
    let mut out = Vec::new();
    loop {
        if buf.len() < 5 {
            break;
        }
        let kind = buf[0];
        let len = u32::from_be_bytes([buf[1], buf[2], buf[3], buf[4]]) as usize;
        if len > MAX_MEDIA_FRAME {
            buf.clear();
            return Err(format!("媒体帧长离谱（{len} 字节）⇒ ⇒ 这一格判不了"));
        }
        if buf.len() < 5 + len {
            break;
        }
        let payload = buf[5..5 + len].to_vec();
        buf.drain(..5 + len);
        out.push((kind, payload));
    }
    Ok(out)
}

#[cfg(test)]
mod media_tests {
    use super::*;

    /// ⚠️ **承重**：一帧**编得进、解得出** ⇒ ⇒ 字节逐字相同。
    #[test]
    fn a_media_frame_survives_the_round_trip() {
        let payload = vec![7u8; 1234];
        let frame = encode_media_frame(FRAME_KIND_OPUS, &payload);
        assert_eq!(frame.len(), 5 + payload.len());
        let mut buf = frame.clone();
        let frames = decode_media_frames(&mut buf).expect("必须解得出");
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].0, FRAME_KIND_OPUS);
        assert_eq!(frames[0].1, payload);
        assert!(buf.is_empty(), "解完必须把缓冲区掏空");
    }

    /// ⚠️ **半帧不许被当成整帧** —— 解不完整的**留在缓冲区里**。
    #[test]
    fn a_half_frame_waits_for_the_rest() {
        let payload = vec![1u8, 2, 3, 4, 5];
        let frame = encode_media_frame(FRAME_KIND_OPUS, &payload);
        let mut buf = frame[..frame.len() - 2].to_vec();
        let frames = decode_media_frames(&mut buf).expect("半帧不是错误");
        assert!(frames.is_empty(), "半帧不许被解成整帧");
        assert_eq!(buf.len(), frame.len() - 2, "半帧必须原样留在缓冲区里");
    }

    /// ⚠️ **负控**：离谱的帧长 ⇒ ⇒ **协议错误** ⇒ ⇒ 不许去分配内存。
    #[test]
    fn an_absurd_frame_length_is_a_protocol_error() {
        let mut buf = vec![FRAME_KIND_OPUS, 0xFF, 0xFF, 0xFF, 0xFF];
        let err = decode_media_frames(&mut buf).expect_err("离谱帧长必须报错");
        assert!(err.contains("离谱"), "{err}");
    }

    /// ⚠️ **两帧连着来** ⇒ ⇒ 按顺序解出两帧。
    #[test]
    fn two_frames_in_a_row_come_out_in_order() {
        let mut buf = encode_media_frame(FRAME_KIND_OPUS, b"a");
        buf.extend(encode_media_frame(FRAME_KIND_EVENT, b"{}"));
        let frames = decode_media_frames(&mut buf).expect("必须解得出");
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0], (FRAME_KIND_OPUS, b"a".to_vec()));
        assert_eq!(frames[1], (FRAME_KIND_EVENT, b"{}".to_vec()));
    }

    /// ⚠️ **请求的形状** —— 端脑与颞叶共用这一份 ⇒ ⇒ skill 名不许各写各的。
    #[test]
    fn the_media_request_names_the_family_skill() {
        let body = webrtc_media_request("session-media-1");
        assert_eq!(body["params"]["message"]["metadata"]["skill"], MEDIA_SKILL);
        assert_eq!(body["params"]["id"], "session-media-1");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobe::a2a_server::parse_send_request;

    /// ⚠️ **承重**：会话 id 必须是 `params.id` —— 多设备同场靠它分组。
    #[test]
    fn the_offer_request_carries_the_session_id_as_the_task_id() {
        let body = webrtc_offer_request("session-abc", "v=0-offer");
        assert_eq!(
            body.get("params")
                .and_then(|p| p.get("id"))
                .and_then(|v| v.as_str()),
            Some("session-abc"),
            "params.id 必须是会话 id（随机 task id ＝ 多设备各分各的）"
        );
        assert_eq!(
            body.get("id").and_then(|v| v.as_str()),
            Some("session-abc"),
            "JSON-RPC 的 id 也得是同一个会话 id"
        );
        assert_eq!(
            body.get("params")
                .and_then(|p| p.get("message"))
                .and_then(|m| m.get("metadata"))
                .and_then(|m| m.get("skill"))
                .and_then(|v| v.as_str()),
            Some(OFFER_SKILL),
            "skill 名得是 webrtc/offer（颞叶那边注册的是别名）"
        );
        assert_eq!(
            body.get("params")
                .and_then(|p| p.get("message"))
                .and_then(|m| m.get("parts"))
                .and_then(|p| p.as_array())
                .and_then(|a| a.first())
                .and_then(|p| p.get("text"))
                .and_then(|v| v.as_str()),
            Some("v=0-offer"),
            "SDP 必须逐字进去"
        );
    }

    /// ⚠️ **承重**：这一份请求到了叶区 ⇒ ⇒ 上下文里必须带着**同一个**会话 id。
    #[test]
    fn the_offer_request_reaches_the_skill_context_with_that_session_id() {
        let body = webrtc_offer_request("session-abc", "v=0-offer");
        let req = parse_send_request(&body).expect("叶区那一侧必须能解析这一份");
        assert_eq!(req.skill, OFFER_SKILL);
        assert_eq!(req.task_id, "session-abc");
        assert_eq!(
            req.ctx.get("session_id").and_then(|v| v.as_str()),
            Some("session-abc"),
            "会话 id 必须进上下文（多设备同场靠它分组）"
        );
        assert_eq!(
            req.ctx.get("user_id").and_then(|v| v.as_str()),
            Some("session-abc"),
            "机器对机器没有 user_id ⇒ ⇒ 用会话 id 当身份"
        );
    }

    /// ICE 那一份必须是**同一个**会话 id —— 两处不一致 ⇒ ⇒ 候选进错会话。
    #[test]
    fn the_ice_request_carries_the_same_session_id() {
        let body = webrtc_ice_request("session-abc", &json!({"candidate": "c1"}));
        assert_eq!(
            body.get("params")
                .and_then(|p| p.get("id"))
                .and_then(|v| v.as_str()),
            Some("session-abc"),
            "ICE 那份的 params.id 必须是同一个会话 id"
        );
        assert_eq!(
            body.get("params")
                .and_then(|p| p.get("message"))
                .and_then(|m| m.get("metadata"))
                .and_then(|m| m.get("skill"))
                .and_then(|v| v.as_str()),
            Some(ICE_SKILL),
        );
    }

    /// 标准形状：answer 在 `result.artifacts[0].parts[0].text`。
    #[test]
    fn the_answer_is_read_from_the_standard_artifacts_shape() {
        let body = json!({
            "result": {
                "artifacts": [{ "parts": [{ "type": "text", "text": "v=0-answer" }] }]
            }
        });
        assert_eq!(extract_answer_sdp(&body).as_deref(), Some("v=0-answer"));
    }


    /// ⚠️ **承重**：叶区公布的 url **含** `/api/a2a`（AgentCard 语义＝入口）
    /// ⇒ ⇒ 不许**再拼一次** `/api/a2a` ⇒ ⇒ 那会打成 /api/a2a/api/a2a/… ⇒ ⇒ 404。
    #[test]
    fn an_entry_url_is_not_given_the_api_a2a_prefix_twice() {
        assert_eq!(
            a2a_tasks_send_endpoint("http://127.0.0.1:9100/api/a2a"),
            "http://127.0.0.1:9100/api/a2a/tasks/send"
        );
    }

    /// ⚠️ **承重**：叶区公布的 url 是 **base**（老形状）⇒ ⇒ 照样补全。
    #[test]
    fn a_base_url_gets_the_full_path() {
        assert_eq!(
            a2a_tasks_send_endpoint("http://127.0.0.1:9100"),
            "http://127.0.0.1:9100/api/a2a/tasks/send"
        );
    }

    /// 尾部斜杠不许造出**双斜杠**。
    #[test]
    fn a_trailing_slash_does_not_double() {
        assert_eq!(
            a2a_tasks_send_endpoint("http://127.0.0.1:9100/"),
            "http://127.0.0.1:9100/api/a2a/tasks/send"
        );
        assert_eq!(
            a2a_tasks_send_endpoint("http://127.0.0.1:9100/api/a2a/"),
            "http://127.0.0.1:9100/api/a2a/tasks/send"
        );
    }

    /// ⚠️ **承重**：颞叶说「候选加进了」⇒ ⇒ 端脑得能把这个事实**转述**给客户端。
    #[test]
    fn the_ice_ack_is_read_from_the_lobe_payload() {
        let payload = json!({
            "session_id": "session-abc",
            "candidates_stored": 1,
            "candidate_applied": true,
            "applied_participants": 2,
            "apply_error": null,
            "status": "ok"
        });
        let body = json!({
            "result": {
                "artifacts": [{ "parts": [{ "type": "text", "text": payload.to_string() }] }]
            }
        });
        let ack = extract_ice_ack(&body).expect("标准形状必须能取到回执");
        assert!(ack.applied, "颞叶说加进了 ⇒ ⇒ 就得说加进了");
        assert_eq!(ack.applied_participants, 2);
        assert_eq!(ack.apply_error, None);
    }

    /// ⚠️ **负控**：颞叶说**没加进**⇒ ⇒ 回执就得说**没加进**（不许默认成功）。
    #[test]
    fn a_lobe_that_did_not_apply_the_candidate_says_so() {
        let payload = json!({
            "candidate_applied": false,
            "applied_participants": 0,
            "apply_error": "no remote description"
        });
        let body = json!({
            "result": {
                "artifacts": [{ "parts": [{ "type": "text", "text": payload.to_string() }] }]
            }
        });
        let ack = extract_ice_ack(&body).expect("回执必须取得到");
        assert!(!ack.applied);
        assert_eq!(ack.applied_participants, 0);
        assert_eq!(
            ack.apply_error.as_deref(),
            Some("no remote description"),
            "失败原因得转述出来（不许吞掉）"
        );
    }

    /// ⚠️ **负控**：颞叶**没给回执**⇒ ⇒ `None`⇒ ⇒ 端脑据此**响声报错**。
    #[test]
    fn a_lobe_without_an_ack_is_not_an_ack() {
        assert_eq!(extract_ice_ack(&json!({})), None);
        assert_eq!(
            extract_ice_ack(&json!({"result": {"artifacts": [{"parts": [{"type": "text", "text": "v=0-answer"}]}]}})),
            None,
            "纯 SDP 不是回执（那是 answer 那一族）"
        );
        assert_eq!(
            extract_ice_ack(&json!({"result": {"artifacts": [{"parts": [{"type": "text", "text": "{\"status\":\"ok\"}"}]}]}})),
            None,
            "没有 candidate_applied ⇒ ⇒ 就是没有回执（不许把「有回包」当「有回执」）"
        );
    }

    /// ⚠️ **负控**：一坨 JSON **不是** answer —— 端脑原来那句 `body.to_string()`
    /// ⇒ ⇒ 客户端拿它当 SDP ⇒ ⇒ 握不上 ⇒ ⇒ **失败长得像成功**。
    #[test]
    fn a_json_blob_is_not_an_answer() {
        assert_eq!(extract_answer_sdp(&json!({})), None);
        assert_eq!(extract_answer_sdp(&json!({"result": {}})), None);
        assert_eq!(extract_answer_sdp(&json!({"result": {"artifacts": []}})), None);
        assert_eq!(
            extract_answer_sdp(&json!({"error": {"code": 500, "message": "boom"}})),
            None
        );
        assert_eq!(
            extract_answer_sdp(&json!({"result": {"foo": "bar"}})),
            None,
            "没有标准形状 ⇒ ⇒ 就是没有 answer（不许拿整段 JSON 顶）"
        );
    }
}
