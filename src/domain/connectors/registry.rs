//! Provider 注册表。

use crate::domain::connectors::traits::Connector;
use std::sync::{Arc, OnceLock, RwLock};

type ConnectorArc = Arc<dyn Connector>;
type Registry = RwLock<Vec<ConnectorArc>>;

static REGISTRY: OnceLock<Registry> = OnceLock::new();

fn registry() -> &'static Registry {
    REGISTRY.get_or_init(|| RwLock::new(Vec::new()))
}

/// 注册连接器。
pub fn register_provider(connector: Arc<dyn Connector>) {
    let id = connector.id().to_string();
    let mut guard = registry().write().unwrap();
    guard.retain(|c| c.id() != connector.id());
    guard.push(connector);
    log::info!("[connectors] registered: {id}");
}

/// 按 ID 获取连接器。
pub fn get_provider(id: &str) -> Option<ConnectorArc> {
    let guard = registry().read().unwrap();
    guard.iter().find(|c| c.id() == id).cloned()
}

/// 列出所有连接器 ID。
pub fn all_providers() -> Vec<String> {
    let guard = registry().read().unwrap();
    guard.iter().map(|c| c.id().to_string()).collect()
}

/// 注册所有 V1.0 内建连接器。
pub fn register_defaults() {
    use crate::domain::connectors::providers::{deepseek, feishu, gitee, qwen, wework};
    register_provider(Arc::new(gitee::GiteeConnector::default()));
    register_provider(Arc::new(feishu::FeishuConnector::default()));
    register_provider(Arc::new(wework::WeWorkConnector::default()));
    register_provider(Arc::new(deepseek::DeepSeekConnector::default()));
    register_provider(Arc::new(qwen::QwenConnector::default()));
    log::info!("[connectors] 5 default providers registered");
}
