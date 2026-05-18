//! Connector trait — 所有连接器的统一接口。

use crate::domain::connectors::types::*;
use async_trait::async_trait;

#[async_trait]
pub trait Connector: Send + Sync {
    /// 连接器唯一标识。
    fn id(&self) -> &'static str;

    /// 连接器名称。
    fn name(&self) -> &'static str;

    /// 初始化（传入 OAuth Token 或 API Key）。
    async fn init(&self, auth: &AuthConfig) -> anyhow::Result<()>;

    /// 获取增量数据。
    async fn fetch(&self, params: &FetchParams) -> anyhow::Result<FetchResult>;

    /// 发送数据（消息通知等）。
    async fn send(&self, params: &SendParams) -> anyhow::Result<SendResult>;

    /// 健康检查。
    async fn health_check(&self) -> bool { true }
}

/// 认证配置。
#[derive(Debug, Clone, Default)]
pub struct AuthConfig {
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub extra: std::collections::HashMap<String, String>,
}

/// 获取参数。
#[derive(Debug, Clone)]
pub struct FetchParams {
    pub limit: Option<u32>,
    pub since: Option<i64>,
    pub extra: std::collections::HashMap<String, String>,
}

/// 发送参数。
#[derive(Debug, Clone)]
pub struct SendParams {
    pub recipient: String,
    pub text: String,
    pub msg_type: Option<String>,
}
