use serde::{Deserialize, Serialize};
use std::time::Duration;

pub use chrono::{DateTime, Utc};

/// OAuth2 令牌响应（RFC 6749）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthTokenResponse {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_in: Option<u64>,
    #[serde(rename = "token_type", default)]
    pub token_type: String,
    #[serde(default)]
    pub scope: Option<String>,
}

/// API 错误响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    pub code: i64,
    pub message: String,
    #[serde(default)]
    pub request_id: Option<String>,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {} (req={:?})", self.code, self.message, self.request_id)
    }
}

impl std::error::Error for ApiError {}

/// 重试配置。
#[derive(Debug, Clone)]
pub struct RetryConfig {
    pub max_retries: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self { max_retries: 3, base_delay_ms: 1_000, max_delay_ms: 30_000 }
    }
}

/// 指数退避 + jitter 重试（异步版本）。
pub async fn retry_with_backoff_async<F, Fut, T>(f: F, cfg: &RetryConfig) -> Result<T, String>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = Result<T, String>>,
{
    let mut last_err = String::new();
    for attempt in 0..=cfg.max_retries {
        match f().await {
            Ok(v) => return Ok(v),
            Err(e) => {
                last_err = e;
                if attempt < cfg.max_retries {
                    let delay = cfg.base_delay_ms * 2u64.pow(attempt);
                    let delay = delay.min(cfg.max_delay_ms);
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                }
            }
        }
    }
    Err(last_err)
}

/// 统一 HTTP 客户端。
pub fn build_client(timeout_secs: u64) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("Genesis/0.1")
        .build()
        .expect("reqwest client")
}
