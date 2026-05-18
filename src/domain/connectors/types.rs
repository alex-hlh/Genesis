use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 连接器元数据。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorMeta {
    pub id: String,
    pub name: String,
    pub description: String,
    pub auth_type: AuthType,
    pub icon: Option<String>,
}

/// 认证类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthType {
    OAuth2,
    ApiKey,
    Webhook,
}

/// 连接器状态。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorStatus {
    pub id: String,
    pub connected: bool,
    pub last_sync: Option<f64>,
    pub error: Option<String>,
}

/// 同步原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncReason {
    Initial,
    Periodic,
    Manual,
}

/// 同步结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub reason: SyncReason,
    pub new_items: u32,
    pub errors: Vec<String>,
    pub duration_ms: u64,
}

/// 获取请求结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FetchResult {
    pub data: Vec<RawData>,
    pub sync: SyncResult,
}

/// 原始数据（管道下一步 → Nexus 记忆树）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawData {
    pub source_kind: String,
    pub source_id: String,
    pub content: String,
    pub timestamp_ms: i64,
    pub metadata: HashMap<String, String>,
}

/// 发送消息结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendResult {
    pub success: bool,
    pub message_id: Option<String>,
    pub error: Option<String>,
}
