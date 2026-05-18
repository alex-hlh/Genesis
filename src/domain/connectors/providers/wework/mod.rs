//! # 企业微信连接器
//!
//! 功能：应用消息、群机器人
//! API 文档：https://developer.work.weixin.qq.com/document/path

use crate::domain::connectors::shared::*;
use crate::domain::connectors::traits::*;
use crate::domain::connectors::types::*;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// 企业微信连接器。
pub struct WeWorkConnector {
    client: reqwest::Client,
    corpid: String,
    corpsecret: String,
    agentid: u32,
    access_token: String,
    base_url: String,
}

impl Default for WeWorkConnector {
    fn default() -> Self {
        Self {
            client: build_client(30),
            corpid: String::new(), corpsecret: String::new(),
            agentid: 0, access_token: String::new(),
            base_url: "https://qyapi.weixin.qq.com".into(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    errcode: i64,
    errmsg: String,
    #[serde(default)]
    access_token: String,
}

#[derive(Debug, Serialize)]
struct TextMessage {
    touser: String,
    msgtype: String,
    agentid: u32,
    text: TextContent,
}

#[derive(Debug, Serialize)]
struct TextContent {
    content: String,
}

#[async_trait]
impl Connector for WeWorkConnector {
    fn id(&self) -> &'static str { "wework" }
    fn name(&self) -> &'static str { "企业微信" }

    async fn init(&self, auth: &AuthConfig) -> anyhow::Result<()> {
        let corpid = auth.extra.get("corpid").cloned().unwrap_or_default();
        let secret = auth.extra.get("corpsecret").cloned().unwrap_or_default();
        if corpid.is_empty() || secret.is_empty() {
            anyhow::bail!("wework: requires corpid and corpsecret");
        }
        log::info!("[wework] initialized");
        Ok(())
    }

    async fn fetch(&self, _params: &FetchParams) -> anyhow::Result<FetchResult> {
        Ok(FetchResult {
            data: vec![], sync: SyncResult { reason: SyncReason::Manual, new_items: 0, errors: vec![], duration_ms: 0 },
        })
    }

    async fn send(&self, params: &SendParams) -> anyhow::Result<SendResult> {
        let body = TextMessage {
            touser: params.recipient.clone(),
            msgtype: "text".into(),
            agentid: self.agentid,
            text: TextContent { content: params.text.clone() },
        };
        let url = format!("{}/cgi-bin/message/send?access_token={}", self.base_url, self.access_token);
        match self.client.post(&url).json(&body).send().await {
            Ok(r) => {
                let tr: TokenResponse = r.json().await.unwrap_or(TokenResponse { errcode: -1, errmsg: "parse failed".into(), access_token: String::new() });
                if tr.errcode == 0 {
                    Ok(SendResult { success: true, message_id: None, error: None })
                } else {
                    Ok(SendResult { success: false, message_id: None, error: Some(tr.errmsg) })
                }
            }
            Err(e) => Ok(SendResult { success: false, message_id: None, error: Some(e.to_string()) }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_wework_init() {
        let c = WeWorkConnector::default();
        let mut auth = AuthConfig::default();
        auth.extra.insert("corpid".into(), "wwxxx".into());
        auth.extra.insert("corpsecret".into(), "secret".into());
        assert!(c.init(&auth).await.is_ok());
    }
}
