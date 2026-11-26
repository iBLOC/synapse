use async_trait::async_trait;

use super::openai::OpenAIProvider;
use super::{ChatOptions, LLMError, LLMProvider, LLMResult, Message};

pub struct MimoProvider {
    inner: OpenAIProvider,
}

impl MimoProvider {
    pub fn new(api_key: String) -> Self {
        Self {
            inner: OpenAIProvider::new(api_key)
                .with_base_url("https://api.xiaomimimo.com/v1")
                // ⚠️ **活模型**（2026-11-15）：`mimo-v2.5-pro` 已于 2026.10.21
                // 10:00(UTC+8) 正式下线 ⇒ ⇒ 默认模型必须是 `mimo-v2.6-pro`。
                .with_model("mimo-v2.6-pro"),
        }
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.inner = self.inner.with_model(model);
        self
    }

    pub fn from_env() -> LLMResult<Self> {
        let api_key = std::env::var("MIMO_API_KEY")
            .or_else(|_| std::env::var("LLM_API_KEY"))
            .map_err(|_| LLMError::Api("MIMO_API_KEY or LLM_API_KEY not set".to_string()))?;

        Ok(Self::new(api_key))
    }
}

#[async_trait]
impl LLMProvider for MimoProvider {
    fn provider_name(&self) -> &str {
        "mimo"
    }

    fn model(&self) -> &str {
        self.inner.model()
    }

    async fn chat(&self, messages: Vec<Message>, options: ChatOptions) -> LLMResult<Message> {
        self.inner.chat(messages, options).await
    }

    async fn stream_chat(
        &self,
        messages: Vec<Message>,
        options: ChatOptions,
    ) -> LLMResult<Box<dyn futures::Stream<Item = super::LLMResult<Message>> + Send>> {
        self.inner.stream_chat(messages, options).await
    }

    async fn embeddings(&self, texts: Vec<String>) -> LLMResult<Vec<Vec<f32>>> {
        self.inner.embeddings(texts).await
    }

    /// ⚠️ **真的把那枚模型发出去**（小米那一族走的是 OpenAI 兼容面 ⇒ ⇒
    /// 内层那一族能挑模型 ⇒ ⇒ 外层不许把它吞掉）。
    async fn embeddings_with_model(
        &self,
        model: &str,
        texts: Vec<String>,
    ) -> LLMResult<Vec<Vec<f32>>> {
        self.inner.embeddings_with_model(model, texts).await
    }
}
