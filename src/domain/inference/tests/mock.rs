//! Mock Provider — 测试辅助。

use crate::domain::inference::traits::*;
use async_trait::async_trait;

pub struct MockProvider {
    name: String,
}

impl MockProvider {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string() }
    }
}

#[async_trait]
impl Provider for MockProvider {
    fn name(&self) -> &str { &self.name }

    async fn chat_with_system(&self, _system: Option<&str>, message: &str, _model: &str, _temperature: f64) -> Result<String, ProviderError> {
        Ok(format!("mock {}: {message}", self.name))
    }

    async fn chat_with_history(&self, messages: &[ChatMessage], _model: &str, _temperature: f64) -> Result<String, ProviderError> {
        Ok(format!("mock {}: {} messages", self.name, messages.len()))
    }

    async fn chat(&self, request: ChatRequest, _model: &str, _temperature: f64) -> Result<ChatResponse, ProviderError> {
        Ok(ChatResponse::text(format!("mock {}: {} msgs", self.name, request.messages.len())))
    }
}
