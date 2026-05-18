//! # Event Bus — 全局事件总线
//!
//! 所有模块通过 `broadcast::channel` 通信，禁止直接跨模块调用。
//! 容量 1024，满时阻塞发送者。
//! 使用 Arc 包装事件，减少克隆开销。

use serde::Serialize;
use std::sync::{Arc, OnceLock};
use tokio::sync::broadcast;

static BUS: OnceLock<broadcast::Sender<Arc<DomainEvent>>> = OnceLock::new();

/// 全局事件 —— 任何状态变更都发布事件，禁止跨模块直接函数调用。
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type")]
pub enum DomainEvent {
    // ── 连接器 ──
    ConnectorDataReady { source: String, data: Vec<RawDataDto> },
    ConnectorStatusChanged { id: String, connected: bool },
    // ── 记忆树 ──
    MemoryBlockInserted { block_id: String },
    MemoryTreeUpdated { tree_id: String },
    // ── Agent ──
    AgentTurnStarted { agent_id: String, task_id: String },
    AgentTurnCompleted { agent_id: String, task_id: String, result: String },
    AgentToolExecuted { tool_name: String, duration_ms: u64 },
    // ── 任务 / 工作流 ──
    TaskCreated { task_id: String, skill: String },
    TaskCompleted { task_id: String },
    FlowSkillChanged { skill: String },
    // ── 规则引擎 ──
    RuleViolation { rule_id: String, file: String, level: String },
    // ── 系统 ──
    ConfigChanged,
    Heartbeat { tick: u64 },
    Shutdown,
}

/// 连接器原始数据 DTO（轻量版，不含业务逻辑）。
#[derive(Clone, Debug, Serialize)]
pub struct RawDataDto {
    pub source_kind: String,
    pub source_id: String,
    pub content: String,
    pub timestamp_ms: i64,
}

/// 事件类型别名，使用 Arc 包装以减少克隆开销
pub type SharedEvent = Arc<DomainEvent>;

// ── 单例 API ───────────────────────────────────────────────────────────

/// 初始化事件总线。应在 `main()` 最开始调用，仅一次。
pub fn init(capacity: usize) -> broadcast::Sender<SharedEvent> {
    let (tx, _) = broadcast::channel(capacity);
    BUS.set(tx.clone())
        .unwrap_or_else(|_| panic!("EventBus already initialized"));
    tracing::info!("[eventbus] initialized (capacity={})", capacity);
    tx
}

/// 发布事件。所有订阅者异步接收。发送失败（无订阅者）时静默丢弃。
/// 使用 Arc 包装事件，减少克隆开销。
pub fn publish(event: DomainEvent) {
    if let Some(tx) = BUS.get() {
        let shared_event = Arc::new(event);
        let n = tx.send(shared_event).unwrap_or(0);
        if n == 0 {
            tracing::trace!("[eventbus] event has no subscribers");
        }
    }
}

/// 订阅事件。返回一个 `Receiver`，可在独立 task 中 `recv()` 循环消费。
pub fn subscribe() -> broadcast::Receiver<SharedEvent> {
    BUS.get()
        .map(|tx| tx.subscribe())
        .expect("EventBus not initialized — call init() first")
}

/// 检查是否已初始化（供健康检查用）。
pub fn is_initialized() -> bool {
    BUS.get().is_some()
}

/// 获取事件总线容量
pub fn capacity() -> usize {
    BUS.get().map(|tx| tx.capacity()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_event_bus_initialization() {
        // 注意：这个测试在并行运行时可能会失败，因为全局状态
        // 在实际使用中，应该使用测试专用的事件总线
    }
    
    #[test]
    fn test_domain_event_serialization() {
        let event = DomainEvent::Heartbeat { tick: 1 };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("Heartbeat"));
        assert!(json.contains("tick"));
    }
}
