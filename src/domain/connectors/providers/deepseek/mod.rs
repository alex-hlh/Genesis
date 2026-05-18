//! # DeepSeek API 连接器
//!
//! 功能：对话补全、代码生成
//! API 文档：https://platform.deepseek.com/api-docs

use crate::domain::connectors::shared::*;
use crate::domain::connectors::traits::*;
use crate::domain::connectors::types::*;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// DeepSeek 连接器。
pub struct DeepSeekConnector {
    client: reqwest::Client,
    api_key: String,
    base_url: String,
}

impl Default for DeepSeekConnector {
    fn default() -> Self {
        Self {
            client: build_client(60),
            api_key: String::new(),
            base_url: "https://api.deepseek.com".into(),
        }
    }
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    #[serde(default)]
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Option<ChoiceMessage>,
}

#[derive(Debug, Deserialize)]
struct ChoiceMessage {
    content: String,
}

#[async_trait]
impl Connector for DeepSeekConnector {
    fn id(&self) -> &'static str { "deepseek" }
    fn name(&self) -> &'static str { "DeepSeek" }

    async fn init(&self, auth: &AuthConfig) -> anyhow::Result<()> {
        let key = auth.api_key.as_ref().ok_or_else(|| anyhow::anyhow!("deepseek: missing api_key"))?;
        if key.len() < 8 { anyhow::bail!("deepseek: api_key too short"); }
        log::info!("[deepseek] initialized");
        Ok(())
    }

    async fn fetch(&self, _params: &FetchParams) -> anyhow::Result<FetchResult> {
        Ok(FetchResult { data: vec![], sync: SyncResult { reason: SyncReason::Manual, new_items: 0, errors: vec![], duration_ms: 0 } })
    }

    async fn send(&self, params: &SendParams) -> anyhow::Result<SendResult> {
        let body = ChatRequest {
            model: "deepseek-chat".into(),
            messages: vec![ChatMessage { role: "user".into(), content: params.text.clone() }],
            stream: false,
        };
        let result = retry_with_backoff_async(|| async {
            let r = self.client.post(&format!("{}/v1/chat/completions", self.base_url))
                .header("Authorization", format!("Bearer {}", self.api_key))
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("deepseek req: {e}"))?;
            let cr: ChatResponse = r.json().await.map_err(|e| format!("deepseek parse: {e}"))?;
            let text = cr.choices.first()
                .and_then(|c| c.message.as_ref())
                .map(|m| m.content.clone())
                .unwrap_or_default();
            Ok(text)
        }, &RetryConfig::default()).await;

        match result {
            Ok(text) => Ok(SendResult { success: true, message_id: Some(text), error: None }),
            Err(e) => Ok(SendResult { success: false, message_id: None, error: Some(e) }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_deepseek_init() {
        let c = DeepSeekConnector::default();
        let auth = AuthConfig { api_key: Some("sk-xxxxxxxxxxxxxxxx".into()), ..Default::default() };
        assert!(c.init(&auth).await.is_ok());
    }
}
