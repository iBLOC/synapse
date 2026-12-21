use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use super::{ChatOptions, Content, ContentPart, LLMError, LLMProvider, LLMResult, Message, Stream};

/// **向量模型的兜底名**（此前写死在请求体里的那枚）。
///
/// ⚠️ 它只是**兜底** —— 「用哪枚向量模型」由 [OpenAIProvider::with_embedding_model]
/// 决定 ⇒ ⇒ 这一枚**不许**再被当成「唯一的那枚」。
pub const DEFAULT_EMBEDDING_MODEL: &str = "text-embedding-3-small";

pub struct OpenAIProvider {
    client: reqwest::Client,
    api_key: String,
    /// **底址（运行时可换）** —— 「换一个底址就换一个 provider」那一格。
    ///
    /// ⚠️ **为什么不再是普通字段**（2026-12-21）：底址**不许**再是启动那一刻的
    /// 快照 ⇒ ⇒ 脑面每次重启换一个口 ⇒ ⇒ 冻住的底址失联 ⇒ ⇒ 请求失败
    /// ⇒ ⇒ 静默回落 hash-bag（失败长得像成功）⇒ ⇒ 这一格必须是**活的**。
    base_url: Arc<RwLock<String>>,
    default_model: String,
    /// **向量模型**（`/v1/embeddings` 请求体里那个 `model` 字段）。
    ///
    /// ⚠️ **为什么它不许写死**（2026-11-23）：此前请求体里写的是
    /// `text-embedding-3-small` ⇒ ⇒ 「用户在界面上选的那枚向量模型」
    /// **永远到不了**这一步 ⇒ ⇒ 那个下拉**存得进去、没人用**
    /// （失败长得像成功）。
    ///
    /// ⚠️ **这一格只影响 embeddings** —— 对话模型那枚仍是 `default_model`。
    embedding_model: String,
    /// 额外请求头 —— 「大脑那张面」要的是 **admin token 头**
    /// （`x-admin-token`），而 OpenAI 兼容协议只会发 `Authorization: Bearer`
    /// ⇒ ⇒ 没有这一格，「本地推理由大脑提供」那条路根本走不通（⇒ ⇒ 401）。
    ///
    /// ⚠️ **不进日志、不进错误信息** —— 这里装的是凭据。
    /// **额外请求头（运行时可换）** —— 与底址同一个道理：换了底址，门头也得换。
    extra_headers: Arc<RwLock<Vec<(String, String)>>>,
}

impl OpenAIProvider {
    pub fn new(api_key: String) -> Self {
        Self {
            // Bounded timeouts: an unreachable embedding/LLM endpoint must
            // surface as an error instead of hanging callers for minutes.
            client: reqwest::Client::builder()
                .connect_timeout(std::time::Duration::from_secs(5))
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            api_key,
            base_url: Arc::new(RwLock::new("https://api.openai.com/v1".to_string())),
            default_model: "gpt-4o".to_string(),
            embedding_model: DEFAULT_EMBEDDING_MODEL.to_string(),
            extra_headers: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        *self.base_url.write().unwrap_or_else(|e| e.into_inner()) = base_url.into();
        self
    }

    /// **运行时换底址** —— 「换一个底址就换一个 provider」那一格。
    ///
    /// ⚠️ **这一格是海马体那把「活的底址」的落点**（2026-12-21）：宿主在
    /// 运行时把脑面**当前**的地址递进来 ⇒ ⇒ 脑面换口不必重启海马体。
    pub fn set_base_url(&self, base_url: impl Into<String>) {
        let base = base_url.into();
        *self.base_url.write().unwrap_or_else(|e| e.into_inner()) = base;
    }

    /// **此刻的底址**（用时取）。
    pub fn base_url(&self) -> String {
        self.base_url
            .read()
            .map(|base| base.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    /// **运行时换头** —— 同名**替换**（不是追加第二份）。
    ///
    /// ⚠️ 为什么需要：底址换到脑面 ⇒ ⇒ 门头（x-admin-token）也得跟着换
    /// ⇒ ⇒ 留着旧的那把钥匙 ⇒ ⇒ 401（而不是「门没钥匙」的真话）。
    pub fn set_extra_header(&self, name: impl Into<String>, value: impl Into<String>) {
        let name = name.into();
        let value = value.into();
        let mut headers = self.extra_headers.write().unwrap_or_else(|e| e.into_inner());
        match headers.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => entry.1 = value,
            None => headers.push((name, value)),
        }
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.default_model = model.into();
        self
    }

    /// **指定向量模型**（`/v1/embeddings` 请求体里那个 `model` 字段）。
    ///
    /// ⚠️ 这一格是「**用哪枚向量模型**」这件事**唯一的落点** ⇒ ⇒
    /// 大脑把「界面上选的那枚」递进来，海马体那边**真的用那一枚**算向量。
    pub fn with_embedding_model(mut self, model: impl Into<String>) -> Self {
        let model = model.into();
        if !model.trim().is_empty() {
            self.embedding_model = model;
        }
        self
    }

    pub fn from_env() -> LLMResult<Self> {
        let api_key = std::env::var("OPENAI_API_KEY")
            .map_err(|_| LLMError::Api("OPENAI_API_KEY not set".to_string()))?;

        Ok(Self::new(api_key))
    }

    /// 针对无 KEY 内部 endpoint 的便捷构造（如 neuron-embed / encephalon 的内置 LLM）。
    /// API key 可为占位字符串，base_url 指向实际 OpenAI 兼容 endpoint。
    pub fn for_endpoint(base_url: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(60))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            api_key: std::env::var("OPENAI_API_KEY").unwrap_or_else(|_| "no-key".into()),
            base_url: Arc::new(RwLock::new(base_url.into())),
            default_model: model.into(),
            embedding_model: DEFAULT_EMBEDDING_MODEL.to_string(),
            extra_headers: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// 加一个**额外请求头**（不替代 `Authorization`）。
    ///
    /// 为什么需要它：大脑那张面（neuron 的 OpenAI 兼容面合并在脑面根上）
    /// 的门认的是 `x-admin-token`（主人门 / 写门）⇒ ⇒ 只发
    /// `Authorization: Bearer` 的标准客户端**会被挡在门外**。
    pub fn with_extra_header(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.extra_headers
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .push((name.into(), value.into()));
        self
    }

    /// 把额外请求头盖到请求上。
    fn apply_extra_headers(&self, rb: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        let mut rb = rb;
        let headers = self
            .extra_headers
            .read()
            .map(|h| h.clone())
            .unwrap_or_else(|e| e.into_inner().clone());
        for (name, value) in &headers {
            rb = rb.header(name.as_str(), value.as_str());
        }
        rb
    }
}

#[async_trait]
impl LLMProvider for OpenAIProvider {
    fn provider_name(&self) -> &str {
        "openai"
    }

    fn model(&self) -> &str {
        &self.default_model
    }

    /// ⚠️ **运行时换底址**（2026-12-21）—— 这一族支持（OpenAIProvider 那一族）。
    fn set_base_url(&self, base_url: &str) {
        OpenAIProvider::set_base_url(self, base_url);
    }

    /// ⚠️ **运行时换头**（2026-12-21）—— 这一族支持。
    fn set_extra_header(&self, name: &str, value: &str) {
        OpenAIProvider::set_extra_header(self, name, value);
    }

    async fn chat(&self, messages: Vec<Message>, options: ChatOptions) -> LLMResult<Message> {
        let model = options.model.unwrap_or_else(|| self.default_model.clone());

        let request = OpenAIChatRequest {
            model: model.clone(),
            messages: messages
                .iter()
                .map(|m| OpenAIMessage {
                    role: match m.role {
                        super::Role::System => "system".to_string(),
                        super::Role::User => "user".to_string(),
                        super::Role::Assistant => "assistant".to_string(),
                        super::Role::Tool => "tool".to_string(),
                    },
                    content: m.content.text.clone().unwrap_or_default(),
                })
                .collect(),
            temperature: options.temperature,
            max_tokens: options.max_tokens,
            top_p: options.top_p,
            stop: options.stop,
            tools: options.tools.map(|tools| {
                tools
                    .into_iter()
                    .map(|t| {
                        serde_json::json!({
                            "type": "function",
                            "function": {
                                "name": t.name,
                                "description": t.description,
                                "parameters": t.input_schema,
                            }
                        })
                    })
                    .collect()
            }),
            tool_choice: options.tool_choice.map(|c| match c {
                super::ToolChoice::Auto => serde_json::json!("auto"),
                super::ToolChoice::None => serde_json::json!("none"),
                super::ToolChoice::Function { name } => serde_json::json!({
                    "type": "function",
                    "function": { "name": name }
                }),
            }),
        };

        let response = self
            .apply_extra_headers(
                self.client
                    .post(format!("{}/chat/completions", self.base_url()))
                    .header("Authorization", format!("Bearer {}", self.api_key))
                    .header("Content-Type", "application/json"),
            )
            .json(&request)
            .send()
            .await
            .map_err(|e| LLMError::Api(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(LLMError::Api(format!("{} - {}", status, body)));
        }

        let response: OpenAIChatResponse = response
            .json()
            .await
            .map_err(|e| LLMError::Api(e.to_string()))?;

        let choice = response
            .choices
            .first()
            .ok_or_else(|| LLMError::Api("No choices in response".to_string()))?;

        let text = choice.message.content.clone().unwrap_or_default();
        let mut parts: Vec<ContentPart> = Vec::new();

        if !text.is_empty() {
            parts.push(ContentPart::Text { text });
        }

        if let Some(ref tool_calls) = choice.message.tool_calls {
            for tc in tool_calls {
                let input: serde_json::Value = tc
                    .function
                    .arguments
                    .as_deref()
                    .and_then(|args| serde_json::from_str(args).ok())
                    .unwrap_or(serde_json::json!({}));
                parts.push(ContentPart::ToolUse {
                    id: tc.id.clone(),
                    name: tc.function.name.clone(),
                    input,
                });
            }
        }

        Ok(Message {
            role: super::Role::Assistant,
            content: if parts.is_empty() {
                Content::text(String::new())
            } else {
                Content::from_parts(parts)
            },
        })
    }

    async fn stream_chat(
        &self,
        _messages: Vec<Message>,
        _options: ChatOptions,
    ) -> LLMResult<Box<dyn Stream<Item = LLMResult<Message>> + Send>> {
        Err(LLMError::StreamError(
            "Streaming not implemented".to_string(),
        ))
    }

    async fn embeddings(&self, texts: Vec<String>) -> LLMResult<Vec<Vec<f32>>> {
        let model = self.embedding_model.clone();
        self.embeddings_with_model(&model, texts).await
    }

    /// ⚠️ **真的把那枚模型发出去**（不是「默默用默认模型」）——
    /// 「选了 A、实际用的是 B」那一族在协议层就被堵住。
    async fn embeddings_with_model(
        &self,
        model: &str,
        texts: Vec<String>,
    ) -> LLMResult<Vec<Vec<f32>>> {
        // ⚠️ **空模型名 ⇒ 回落这一族自己的兜底**（不是空串 ⇒ ⇒ 上游会拒）。
        let model = if model.trim().is_empty() {
            self.embedding_model.clone()
        } else {
            model.trim().to_string()
        };
        let request = serde_json::json!({
            "input": texts,
            "model": model,
        });

        let response = self
            .apply_extra_headers(
                self.client
                    .post(format!("{}/embeddings", self.base_url()))
                    .header("Authorization", format!("Bearer {}", self.api_key))
                    .header("Content-Type", "application/json"),
            )
            .json(&request)
            .send()
            .await
            .map_err(|e| LLMError::Api(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(LLMError::Api(format!("{} - {}", status, body)));
        }

        let response: OpenAIEmbeddingResponse = response
            .json()
            .await
            .map_err(|e| LLMError::Api(e.to_string()))?;

        Ok(response.data.into_iter().map(|d| d.embedding).collect())
    }
}

#[derive(Serialize)]
struct OpenAIChatRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
    top_p: Option<f32>,
    stop: Option<Vec<String>>,
    tools: Option<Vec<serde_json::Value>>,
    tool_choice: Option<serde_json::Value>,
}

#[derive(Serialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct OpenAIChatResponse {
    choices: Vec<OpenAIChoice>,
}

#[derive(Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessageResponse,
}

#[derive(Deserialize)]
struct OpenAIMessageResponse {
    content: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<OpenAIToolCall>>,
}

#[derive(Deserialize)]
struct OpenAIToolCall {
    id: String,
    #[serde(rename = "type")]
    _type: Option<String>,
    function: OpenAIToolCallFunction,
}

#[derive(Deserialize)]
struct OpenAIToolCallFunction {
    name: String,
    arguments: Option<String>,
}

#[derive(Deserialize)]
struct OpenAIEmbeddingResponse {
    data: Vec<OpenAIEmbedding>,
}

#[derive(Deserialize)]
struct OpenAIEmbedding {
    embedding: Vec<f32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⚠️ **换底址 ⇒ ⇒ 下一次调用就用新底址**（2026-12-21）——
    ///   「向量底址冻在启动那一刻」那一族回归的钉子。
    ///
    /// ⚠️ **不打真脑面**：起一条**真的**回环口把它抓下来（不 mock provider
    /// ⇒ ⇒ 断言的是**真的发出去的那一份**）。
    #[tokio::test]
    async fn changing_the_base_url_changes_where_the_next_call_goes() {
        let second = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let second_addr = second.local_addr().expect("addr");
        second
            .set_nonblocking(true)
            .expect("the listener must be pollable without blocking");

        // ⚠️ 旧底址指向一个**没人听**的口 ⇒ ⇒ 「没换成功」就必然打那儿
        // ⇒ ⇒ 失败长得像成功这件事在这里是**结构性**的。
        let provider = OpenAIProvider::new(String::new())
            .with_base_url("http://127.0.0.1:1/v1");
        provider.set_base_url(format!("http://{second_addr}/v1"));

        let _ = provider.embeddings(vec!["hi".to_string()]).await;

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut seen = false;
        while std::time::Instant::now() < deadline {
            match second.accept() {
                Ok((mut sock, _)) => {
                    use std::io::{Read, Write};
                    let mut buf = vec![0u8; 8192];
                    let n = sock.read(&mut buf).unwrap_or(0);
                    seen = n > 0;
                    let _ = sock.write_all(
                        b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 2\r\n\r\n[]",
                    );
                    let _ = sock.flush();
                    break;
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
                Err(_) => break,
            }
        }
        assert!(seen, "the next call must go to the NEW base");
    }

    /// ⚠️ **「用哪枚向量模型」必须真的发出去**（2026-11-23）——
    /// 此前请求体里**写死** `text-embedding-3-small` ⇒ ⇒ 界面上选的那枚
    /// **永远到不了**这一步 ⇒ ⇒ 那个下拉**存得进去、没人用**。
    ///
    /// ⚠️ **起一条真的回环口把它抓下来**（不 mock provider ⇒ ⇒ 断言的是
    /// **真的发出去的那一份**）—— 否则这条判据会绿成假象。
    #[tokio::test]
    async fn the_chosen_embedding_model_really_goes_out_on_the_wire() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("addr");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            if let Ok((mut sock, _)) = listener.accept() {
                let mut buf = vec![0u8; 8192];
                let n = sock.read(&mut buf).unwrap_or(0);
                let _ = tx.send(String::from_utf8_lossy(&buf[..n]).to_string());
                let _ = sock.write_all(
                    b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 2\r\n\r\n[]",
                );
                let _ = sock.flush();
            }
        });

        let provider = OpenAIProvider::new(String::new())
            .with_base_url(format!("http://{addr}/v1"))
            .with_embedding_model("bge-base-en-v1.5");
        let _ = provider
            .embeddings_with_model("bge-base-en-v1.5", vec!["hi".to_string()])
            .await;

        let raw = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("captured request");
        assert!(
            raw.contains("bge-base-en-v1.5"),
            "the chosen embedding model must be on the wire: {raw}"
        );
        // ⚠️ **负控**：那一枚**写死的兜底**不许混进来（它就是「默默换模型」）。
        assert!(
            !raw.contains(DEFAULT_EMBEDDING_MODEL),
            "the hard-coded fallback model must not be used when a model was chosen: {raw}"
        );
    }

    /// ⚠️ **没指定 ⇒ 回落这一族的兜底**（不是空串 ⇒ ⇒ 上游会拒）。
    #[tokio::test]
    async fn an_empty_embedding_model_falls_back_to_the_default() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("addr");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            if let Ok((mut sock, _)) = listener.accept() {
                let mut buf = vec![0u8; 8192];
                let n = sock.read(&mut buf).unwrap_or(0);
                let _ = tx.send(String::from_utf8_lossy(&buf[..n]).to_string());
                let _ = sock.write_all(
                    b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 2\r\n\r\n[]",
                );
                let _ = sock.flush();
            }
        });

        let provider = OpenAIProvider::new(String::new()).with_base_url(format!("http://{addr}/v1"));
        let _ = provider.embeddings_with_model("  ", vec!["hi".to_string()]).await;

        let raw = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("captured request");
        assert!(
            raw.contains(DEFAULT_EMBEDDING_MODEL),
            "an empty model must fall back to the default: {raw}"
        );
    }

    #[test]
    fn deserialize_tool_call_response() {
        let json = serde_json::json!({
            "choices": [{
                "message": {
                    "content": null,
                    "tool_calls": [{
                        "id": "call_abc",
                        "type": "function",
                        "function": {
                            "name": "get_weather",
                            "arguments": "{\"city\":\"Paris\"}"
                        }
                    }]
                }
            }]
        });
        let response: OpenAIChatResponse =
            serde_json::from_value(json).expect("must deserialize");
        let msg = &response.choices[0].message;

        assert_eq!(msg.content.as_deref(), None);
        let tc = msg.tool_calls.as_ref().unwrap();
        assert_eq!(tc.len(), 1);
        assert_eq!(tc[0].id, "call_abc");
        assert_eq!(tc[0].function.name, "get_weather");
        assert_eq!(
            tc[0].function.arguments.as_deref(),
            Some("{\"city\":\"Paris\"}")
        );
    }

    #[test]
    fn deserialize_text_only_response() {
        let json = serde_json::json!({
            "choices": [{
                "message": {
                    "content": "Hello!",
                    "tool_calls": null
                }
            }]
        });
        let response: OpenAIChatResponse =
            serde_json::from_value(json).expect("must deserialize");
        let msg = &response.choices[0].message;

        assert_eq!(msg.content.as_deref(), Some("Hello!"));
        assert!(msg.tool_calls.is_none());
    }

    #[test]
    fn deserialize_multiple_tool_calls() {
        let json = serde_json::json!({
            "choices": [{
                "message": {
                    "content": null,
                    "tool_calls": [
                        {"id": "c1", "type": "function", "function": {"name": "f1", "arguments": "{}"}},
                        {"id": "c2", "type": "function", "function": {"name": "f2", "arguments": "{\"k\":\"v\"}"}}
                    ]
                }
            }]
        });
        let response: OpenAIChatResponse =
            serde_json::from_value(json).expect("must deserialize");
        let tc = response.choices[0].message.tool_calls.as_ref().unwrap();
        assert_eq!(tc.len(), 2);
        assert_eq!(tc[0].id, "c1");
        assert_eq!(tc[1].id, "c2");
    }

    #[test]
    fn tool_use_builds_content_parts_from_tool_call() {
        use super::ContentPart;
        let tc = OpenAIToolCall {
            id: "call_1".into(),
            _type: Some("function".into()),
            function: OpenAIToolCallFunction {
                name: "search".into(),
                arguments: Some("{\"term\":\"rust\"}".into()),
            },
        };
        let input: serde_json::Value = tc
            .function
            .arguments
            .as_deref()
            .and_then(|args| serde_json::from_str(args).ok())
            .unwrap_or(serde_json::json!({}));
        let part = ContentPart::ToolUse {
            id: tc.id.clone(),
            name: tc.function.name.clone(),
            input,
        };

        assert!(matches!(part, ContentPart::ToolUse { .. }));
        if let ContentPart::ToolUse { id, name, ref input } = part {
            assert_eq!(id, "call_1");
            assert_eq!(name, "search");
            assert_eq!(input["term"], "rust");
        } else {
            unreachable!();
        }
    }

    #[test]
    fn tool_use_parses_empty_arguments_as_empty_object() {
        let input: serde_json::Value =
            serde_json::from_str("").unwrap_or(serde_json::json!({}));
        assert_eq!(input, serde_json::json!({}));
    }
}
