use std::time::Duration;

/// 统一 HTTP 客户端。
pub fn build_client(timeout_secs: u64) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("Genesis/0.1")
        .build()
        .expect("reqwest client")
}
