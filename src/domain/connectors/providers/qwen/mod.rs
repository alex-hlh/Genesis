//! # 通义千问 API 连接器
//!
//! 功能：对话补全、长文档摘要
//! API 文档：https://help.aliyun.com/zh/model-studio

use crate::domain::connectors::shared::*;
use crate::domain::connectors::traits::*;
use crate::domain::connectors::types::*;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// 通义千问连接器。
pub struct QwenConnector {
    client: reqwest::Client,
    api_key: String,
    base_url: String,
}

impl Default for QwenConnector {
    fn default() -> Self {
        Self {
            client: build_client(60),
            api_key: String::new(),
            base_url: "https://dashscope.aliyuncs.com".into(),
        }
    }
}

#[derive(Debug, Serialize)]
struct QwenRequest {
    model: String,
    input: QwenInput,
    parameters: QwenParams,
}

#[derive(Debug, Serialize)]
struct QwenInput {
    messages: Vec<QwenMessage>,
}

#[derive(Debug, Serialize)]
struct QwenMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct QwenParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    temperature: f64,
}

#[derive(Debug, Deserialize)]
struct QwenResponse {
    output: QwenOutput,
}

#[derive(Debug, Deserialize)]
struct QwenOutput {
    text: String,
}

#[async_trait]
impl Connector for QwenConnector {
    fn id(&self) -> &'static str { "qwen" }
    fn name(&self) -> &'static str { "通义千问" }

    async fn init(&self, auth: &AuthConfig) -> anyhow::Result<()> {
        let key = auth.api_key.as_ref().ok_or_else(|| anyhow::anyhow!("qwen: missing api_key"))?;
        if key.len() < 8 { anyhow::bail!("qwen: api_key too short"); }
        log::info!("[qwen] initialized");
        Ok(())
    }

    async fn fetch(&self, _params: &FetchParams) -> anyhow::Result<FetchResult> {
        Ok(FetchResult { data: vec![], sync: SyncResult { reason: SyncReason::Manual, new_items: 0, errors: vec![], duration_ms: 0 } })
    }

    async fn send(&self, params: &SendParams) -> anyhow::Result<SendResult> {
        let body = QwenRequest {
            model: "qwen-max".into(),
            input: QwenInput {
                messages: vec![QwenMessage { role: "user".into(), content: params.text.clone() }],
            },
            parameters: QwenParams { max_tokens: Some(2048), temperature: 0.7 },
        };

        let result = retry_with_backoff_async(|| async {
            let r = self.client.post(&format!("{}/compatible-mode/v1/chat/completions", self.base_url))
                .header("Authorization", format!("Bearer {}", self.api_key))
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("qwen req: {e}"))?;
            let qr: QwenResponse = r.json().await.map_err(|e| format!("qwen parse: {e}"))?;
            Ok(qr.output.text)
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
    async fn test_qwen_init() {
        let c = QwenConnector::default();
        let auth = AuthConfig { api_key: Some("sk-xxxxxxxxxxxxxxxx".into()), ..Default::default() };
        assert!(c.init(&auth).await.is_ok());
    }

    #[tokio::test]
    async fn test_qwen_init_fails_on_short_key() {
        let c = QwenConnector::default();
        let auth = AuthConfig { api_key: Some("short".into()), ..Default::default() };
        assert!(c.init(&auth).await.is_err());
    }
}
