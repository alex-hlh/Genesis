//! 消息分发器 — 将消息路由到 Agent 并执行。

use crate::domain::agent::session::SessionAgent;
use crate::domain::agent::types::*;

/// 分发消息到 Agent 并返回回复。
pub async fn dispatch_message(
    agent: &mut SessionAgent,
    message: &str,
) -> Result<String, String> {
    agent.turn(message).await
}

/// EventBus 订阅者（桩）。
pub struct AgentEventSubscriber;

impl AgentEventSubscriber {
    pub fn new() -> Self { Self }
}
