//! Agent 运行时核心 trait。

use crate::domain::inference::traits::{Provider, ProviderError};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

// ── Provider 引用 ──────────────────────────────────────────────────────

/// Provider 引用类型（兼容现有的 Box<dyn Provider>）。
#[async_trait]
pub trait ProviderRef: Send + Sync {
    fn name(&self) -> &str;
    async fn chat(&self, messages: &[crate::domain::agent::types::ChatMsg], tools: &[ToolSpec], model: &str, temperature: f64) -> Result<String, ProviderError>;
}

#[async_trait]
impl ProviderRef for dyn Provider {
    fn name(&self) -> &str { Provider::name(self) }
    async fn chat(&self, messages: &[crate::domain::agent::types::ChatMsg], _tools: &[ToolSpec], model: &str, temperature: f64) -> Result<String, ProviderError> {
        use crate::domain::inference::traits::ChatMessage;
        let msgs: Vec<ChatMessage> = messages.iter().map(|m| ChatMessage { role: m.role.clone(), content: m.content.clone(), name: None }).collect();
        self.chat_with_history(&msgs, model, temperature).await
    }
}

// ── Tool trait ─────────────────────────────────────────────────────────

/// 工具规格。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

/// 工具执行结果。
#[derive(Debug, Clone)]
pub struct ToolResult {
    pub output: String,
    pub is_error: bool,
}

/// 工具 trait。
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters_schema(&self) -> serde_json::Value;
    async fn execute(&self, args: serde_json::Value) -> ToolResult;
    fn spec(&self) -> ToolSpec {
        ToolSpec { name: self.name().into(), description: self.description().into(), parameters: self.parameters_schema() }
    }
}

// ── 工具调度器 ─────────────────────────────────────────────────────────

/// 工具调度器 trait。
#[async_trait]
pub trait ToolDispatcher: Send + Sync {
    async fn dispatch(&self, tool: &str, args: serde_json::Value) -> Result<String, String>;
    fn should_send_tool_specs(&self) -> bool { true }
}

/// 原生调度器（直接执行工具）。
pub struct NativeDispatcher;

#[async_trait]
impl ToolDispatcher for NativeDispatcher {
    async fn dispatch(&self, tool: &str, args: serde_json::Value) -> Result<String, String> {
        Err(format!("unknown tool: {tool}"))
    }
    fn should_send_tool_specs(&self) -> bool { true }
}

/// XML 调度器（解析 `<invoke>...</invoke>` 格式）。
pub struct XmlDispatcher;

#[async_trait]
impl ToolDispatcher for XmlDispatcher {
    async fn dispatch(&self, tool: &str, args: serde_json::Value) -> Result<String, String> {
        Err(format!("unknown tool: {tool}"))
    }
    fn should_send_tool_specs(&self) -> bool { false }
}

// ── 后置钩子 ───────────────────────────────────────────────────────────

/// Turn 执行上下文。
#[derive(Debug, Clone)]
pub struct TurnContext {
    pub session_id: Option<String>,
    pub user_message: String,
    pub assistant_response: String,
    pub tool_calls: Vec<ToolCallContext>,
    pub turn_duration_ms: u64,
    pub iteration_count: u32,
}

/// 工具调用上下文。
#[derive(Debug, Clone)]
pub struct ToolCallContext {
    pub name: String,
    pub success: bool,
    pub duration_ms: u64,
    pub output_summary: String,
}

/// 后置钩子 trait。
#[async_trait]
pub trait PostTurnHook: Send + Sync {
    fn name(&self) -> &str;
    async fn on_turn_complete(&self, ctx: &TurnContext);
}
