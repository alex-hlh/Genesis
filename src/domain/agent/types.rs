//! Agent 运行时核心类型。

use serde::{Deserialize, Serialize};

// ── 常量 ───────────────────────────────────────────────────────────────

pub const MAX_TOOL_ITERATIONS: u32 = 25;
pub const MAX_HISTORY_MESSAGES: u32 = 100;
pub const MAX_RECURSION_DEPTH: u32 = 5;
pub const DEFAULT_TEMPERATURE: f64 = 0.7;
pub const DEFAULT_MODEL: &str = "hint:chat";

// ── Agent 配置 ─────────────────────────────────────────────────────────

/// Agent 运行时配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub max_tool_iterations: u32,
    pub max_history_messages: u32,
    pub temperature: f64,
    pub model: String,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_tool_iterations: MAX_TOOL_ITERATIONS,
            max_history_messages: MAX_HISTORY_MESSAGES,
            temperature: DEFAULT_TEMPERATURE,
            model: DEFAULT_MODEL.into(),
        }
    }
}

// ── Agent 定义（声明式）────────────────────────────────────────────────

/// 定义来源。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DefinitionSource {
    Builtin,
    User,
}

/// 声明式 Agent 定义。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source: DefinitionSource,
    pub prompt: String,
    pub tools: Vec<String>,
    pub model: Option<String>,
    pub max_tool_iterations: Option<u32>,
    pub temperature: Option<f64>,
    pub recursion_limit: u32,
}

impl AgentDefinition {
    /// 创建一个内建定义。
    pub fn builtin(id: &str, name: &str, prompt: &str, tools: Vec<&str>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            source: DefinitionSource::Builtin,
            prompt: prompt.into(),
            tools: tools.into_iter().map(String::from).collect(),
            model: None,
            max_tool_iterations: None,
            temperature: None,
            recursion_limit: MAX_RECURSION_DEPTH,
        }
    }
}

// ── 会话消息 ───────────────────────────────────────────────────────────

/// 对话消息类型。
#[derive(Debug, Clone)]
pub enum ConversationMessage {
    Chat(ChatMsg),
    AssistantToolCalls { text: Option<String>, tool_calls: Vec<ToolCallInfo> },
    ToolResults(Vec<ToolResultInfo>),
}

/// 普通消息。
#[derive(Debug, Clone)]
pub struct ChatMsg {
    pub role: String,
    pub content: String,
}

impl ChatMsg {
    pub fn system(content: impl Into<String>) -> Self { Self { role: "system".into(), content: content.into() } }
    pub fn user(content: impl Into<String>) -> Self { Self { role: "user".into(), content: content.into() } }
    pub fn assistant(content: impl Into<String>) -> Self { Self { role: "assistant".into(), content: content.into() } }
}

/// 工具调用信息。
#[derive(Debug, Clone)]
pub struct ToolCallInfo {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// 工具结果。
#[derive(Debug, Clone)]
pub struct ToolResultInfo {
    pub tool_call_id: String,
    pub content: String,
    pub is_error: bool,
}

// ── 构建器 ─────────────────────────────────────────────────────────────

/// Agent 构建器。
#[derive(Default)]
pub struct AgentBuilder {
    pub provider: Option<Box<dyn super::traits::ProviderRef>>,
    pub tools: Vec<Box<dyn super::traits::Tool>>,
    pub config: Option<AgentConfig>,
    pub definition: Option<AgentDefinition>,
    pub system_prompt: Option<String>,
    pub memory: Option<String>,
}

impl AgentBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn provider(mut self, p: Box<dyn super::traits::ProviderRef>) -> Self { self.provider = Some(p); self }
    pub fn tool(mut self, t: Box<dyn super::traits::Tool>) -> Self { self.tools.push(t); self }
    pub fn tools(mut self, t: Vec<Box<dyn super::traits::Tool>>) -> Self { self.tools = t; self }
    pub fn config(mut self, c: AgentConfig) -> Self { self.config = Some(c); self }
    pub fn definition(mut self, d: AgentDefinition) -> Self { self.definition = Some(d); self }
    pub fn system_prompt(mut self, s: String) -> Self { self.system_prompt = Some(s); self }
    pub fn memory(mut self, m: String) -> Self { self.memory = Some(m); self }
}
