use async_trait::async_trait;
use futures::stream::Stream;
use serde::{Deserialize, Serialize};
use std::pin::Pin;

pub type LLMResult<T> = Result<T, LLMError>;

pub type LLMStream = Pin<Box<dyn Stream<Item = LLMResult<Message>> + Send>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LLMError {
    Api(String),
    InvalidRequest(String),
    RateLimit(String),
    Timeout,
    ContextLengthExceeded,
    StreamError(String),
}

impl std::fmt::Display for LLMError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LLMError::Api(msg) => write!(f, "API error: {}", msg),
            LLMError::InvalidRequest(msg) => write!(f, "Invalid request: {}", msg),
            LLMError::RateLimit(msg) => write!(f, "Rate limit: {}", msg),
            LLMError::Timeout => write!(f, "Timeout"),
            LLMError::ContextLengthExceeded => write!(f, "Context length exceeded"),
            LLMError::StreamError(msg) => write!(f, "Stream error: {}", msg),
        }
    }
}

impl std::error::Error for LLMError {}

#[async_trait]
pub trait LLMProvider: Send + Sync {
    fn provider_name(&self) -> &str;
    fn model(&self) -> &str;

    /// **运行时换底址**（2026-12-21）—— 「换一个底址就换一个 provider」那一格。
    ///
    /// ⚠️ 默认实现是**不支持** ⇒ ⇒ 这一族没有「运行时换底址」这件事
    /// ⇒ ⇒ 调用方不许把「调了没报错」当成「换成功了」。
    fn set_base_url(&self, _base_url: &str) {}

    /// **运行时换头**（2026-12-21）—— 底址换了，门头也得跟着换。
    ///
    /// ⚠️ 默认实现是**不支持** ⇒ ⇒ 同上。
    fn set_extra_header(&self, _name: &str, _value: &str) {}

    async fn chat(&self, messages: Vec<Message>, options: ChatOptions) -> LLMResult<Message>;

    async fn stream_chat(
        &self,
        messages: Vec<Message>,
        options: ChatOptions,
    ) -> LLMResult<Box<dyn Stream<Item = LLMResult<Message>> + Send>>;

    async fn embeddings(&self, texts: Vec<String>) -> LLMResult<Vec<Vec<f32>>>;

    /// 用**指定的**模型算向量。
    ///
    /// ⚠️ **为什么要有这一条**（2026-11-23）：此前 [LLMProvider::embeddings]
    /// 在 OpenAI 那一族里**把模型名写死**（`text-embedding-3-small`）⇒ ⇒
    /// 「用户在界面上选的那枚向量模型」**永远到不了**这一步 ⇒ ⇒
    /// 界面上的下拉**存得进去、没人用**（失败长得像成功）。
    ///
    /// ⚠️ **默认实现不许假装用了那个模型** —— 它必须**真的**把那枚模型发出去
    /// ⇒ ⇒ 默默回落到默认模型算出来 ⇒ ⇒ 「选了 A、实际用的是 B」。
    /// ⇒ ⇒ 默认实现**报错**（而不是静默换模型）。
    async fn embeddings_with_model(
        &self,
        model: &str,
        texts: Vec<String>,
    ) -> LLMResult<Vec<Vec<f32>>> {
        let _ = (model, texts);
        Err(LLMError::Api(format!(
            "{} does not support choosing the embedding model",
            self.provider_name()
        )))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: Content,
}

impl Message {
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: Content::text(text),
        }
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: Content::text(text),
        }
    }

    pub fn system(text: impl Into<String>) -> Self {
        Self {
            role: Role::System,
            content: Content::text(text),
        }
    }

    /// 提取 assistant 消息的纯文本（Content.text 或 parts 中的 Text 拼接）
    pub fn text(&self) -> String {
        if let Some(t) = &self.content.text {
            return t.clone();
        }
        self.content
            .parts
            .iter()
            .filter_map(|p| match p {
                ContentPart::Text { text } => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Content {
    pub text: Option<String>,
    #[serde(default)]
    pub parts: Vec<ContentPart>,
}

impl Content {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: Some(text.into()),
            parts: vec![],
        }
    }

    pub fn from_parts(parts: Vec<ContentPart>) -> Self {
        Self { text: None, parts }
    }
}

impl From<String> for Content {
    fn from(s: String) -> Self {
        Content::text(s)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ContentPart {
    Text {
        text: String,
    },
    Image {
        url: String,
    },
    ToolUse {
        id: String,
        name: String,
        input: serde_json::Value,
    },
    ToolResult {
        tool_use_id: String,
        result: String,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChatOptions {
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub top_p: Option<f32>,
    pub stop: Option<Vec<String>>,
    pub tools: Option<Vec<Tool>>,
    pub tool_choice: Option<ToolChoice>,
    pub response_format: Option<ResponseFormat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolChoice {
    Auto,
    None,
    Function { name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResponseFormat {
    Text,
    Json,
}

#[cfg(not(target_arch = "wasm32"))]
pub mod anthropic;
pub mod audio;
#[cfg(not(target_arch = "wasm32"))]
pub mod azure;
pub mod config;
// ⚠️ **外部工具的模型配置**（opencode / Claude Code / Codex）——
// 读它们的盘、也写回它们的盘 ⇒ ⇒ 桌面端与大脑共用同一段代码。
pub mod import;
#[cfg(not(target_arch = "wasm32"))]
pub mod mimo;
#[cfg(not(target_arch = "wasm32"))]
pub mod openai;
pub mod registry;
pub mod retry;

#[cfg(not(target_arch = "wasm32"))]
pub mod catalog;
/// **出厂「模型 → 能力」清单** —— 兜底用的产品知识（与 `catalog`
/// 的 `infer_capability` 互补：那条判族缀，这张表登记推断覆盖不了的族）。
#[cfg(not(target_arch = "wasm32"))]
pub mod model_capabilities;
/// **glob 简化版匹配器** —— 出厂那两张表（能力档 / 输入模态）共用。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod glob;
/// **出厂「模型 → 输入模态」清单** —— 与能力档那张表**互补**：那张判
/// 「这条模型是哪一类」，这张判「这条模型吃什么」（`text` / `image` /
/// `audio` / `video` / `pdf`）。
#[cfg(not(target_arch = "wasm32"))]
pub mod input_modalities;
/// **出厂「模型 → 形态」判定** —— **由输入模态推出来**（不是另一张表）。
///
/// ⚠️ 「能不能看图」的真源是**输入模态** ⇒ ⇒ 形态必须是模态的**函数**
/// ⇒ ⇒ 另开一张 vlm 名录 ⇒ ⇒ 两份真相 ⇒ ⇒ 必然漂。
#[cfg(not(target_arch = "wasm32"))]
pub mod model_class;
/// **出厂「模型 → 内置音色」清单** —— 每一枚 id 都有探针出处（2026-11-21）。
/// 大脑的 capability-catalog 用它给界面填音色下拉的候选。
#[cfg(not(target_arch = "wasm32"))]
pub mod voices;

pub use registry::{ProviderConfig, ProviderRegistry};
pub use retry::{BackoffConfig, RetryMode, RetryPolicy};
