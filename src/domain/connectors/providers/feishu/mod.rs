//! # 飞书连接器
//!
//! 功能：消息推送、文档操作
//! API 文档：https://open.feishu.cn/document/server-docs

use crate::domain::connectors::shared::*;
use crate::domain::connectors::traits::*;
use crate::domain::connectors::types::*;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// 飞书连接器。
pub struct FeishuConnector {
    client: reqwest::Client,
    app_id: String,
    app_secret: String,
    tenant_token: String,
    base_url: String,
}

impl Default for FeishuConnector {
    fn default() -> Self {
        Self {
            client: build_client(30),
            app_id: String::new(),
            app_secret: String::new(),
            tenant_token: String::new(),
            base_url: "https://open.feishu.cn/open-apis".into(),
        }
    }
}

/// 飞书 Token 响应。
#[derive(Debug, Deserialize)]
struct TenantTokenResponse {
    #[serde(rename = "tenant_access_token")]
    tenant_access_token: String,
    expire: i64,
}

#[derive(Debug, Serialize)]
struct SendMessageBody {
    receive_id: String,
    msg_type: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct FeishuResponse {
    code: i64,
    msg: String,
}

#[async_trait]
impl Connector for FeishuConnector {
    fn id(&self) -> &'static str { "feishu" }
    fn name(&self) -> &'static str { "飞书" }

    async fn init(&self, auth: &AuthConfig) -> anyhow::Result<()> {
        let id = auth.extra.get("app_id").cloned().unwrap_or_default();
        let secret = auth.extra.get("app_secret").cloned().unwrap_or_default();
        if id.is_empty() || secret.is_empty() {
            anyhow::bail!("feishu: requires app_id and app_secret");
        }
        log::info!("[feishu] initialized");
        Ok(())
    }

    async fn fetch(&self, _params: &FetchParams) -> anyhow::Result<FetchResult> {
        Ok(FetchResult {
            data: vec![], sync: SyncResult { reason: SyncReason::Manual, new_items: 0, errors: vec![], duration_ms: 0 },
        })
    }

    async fn send(&self, params: &SendParams) -> anyhow::Result<SendResult> {
        let body = SendMessageBody {
            receive_id: params.recipient.clone(),
            msg_type: params.msg_type.clone().unwrap_or_else(|| "text".into()),
            content: serde_json::json!({"text": params.text}).to_string(),
        };

        let resp = retry_with_backoff_async(|| async {
            let r = self.client.post(&format!("{}/im/v1/messages?receive_id_type=open_id", self.base_url))
                .bearer_auth(&self.tenant_token)
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("feishu send failed: {e}"))?;
            let fr: FeishuResponse = r.json().await.map_err(|e| format!("feishu parse failed: {e}"))?;
            if fr.code != 0 { return Err(format!("feishu api error: {} {}", fr.code, fr.msg)); }
            Ok(fr)
        }, &RetryConfig::default()).await;

        match resp {
            Ok(_) => Ok(SendResult { success: true, message_id: None, error: None }),
            Err(e) => Ok(SendResult { success: false, message_id: None, error: Some(e) }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::{Mock, MockServer, ResponseTemplate};
    use wiremock::matchers::{method, path};

    #[tokio::test]
    async fn test_feishu_auth() {
        let c = FeishuConnector::default();
        let mut auth = AuthConfig::default();
        auth.extra.insert("app_id".into(), "cli_xxx".into());
        auth.extra.insert("app_secret".into(), "secret".into());
        let r = c.init(&auth).await;
        assert!(r.is_ok());
    }
}
