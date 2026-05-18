//! Provider trait — 所有 LLM Provider 的统一接口。

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::fmt;

/// 单条聊天消息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self { role: "system".into(), content: content.into(), name: None }
    }
    pub fn user(content: impl Into<String>) -> Self {
        Self { role: "user".into(), content: content.into(), name: None }
    }
    pub fn assistant(content: impl Into<String>) -> Self {
        Self { role: "assistant".into(), content: content.into(), name: None }
    }
}

/// 聊天请求。
#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    pub tools: Option<Vec<ToolSpec>>,
    pub stream: bool,
}

/// 工具定义（JSON Schema 格式）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

/// 工具调用。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// 聊天响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub text: Option<String>,
    pub tool_calls: Vec<ToolCall>,
    pub usage: Option<UsageInfo>,
}

impl ChatResponse {
    pub fn text(text: impl Into<String>) -> Self {
        Self { text: Some(text.into()), tool_calls: vec![], usage: None }
    }
}

/// Token 用量。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageInfo {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// Provider 能力标记。
#[derive(Debug, Clone, Default)]
pub struct ProviderCapabilities {
    pub native_tool_calling: bool,
    pub vision: bool,
}

/// 工具载荷格式。
#[derive(Debug, Clone)]
pub enum ToolsPayload {
    OpenAI { tools: Vec<serde_json::Value> },
    PromptGuided { instructions: String },
}

/// Provider 运行时错误。
#[derive(Debug, Clone)]
pub struct ProviderError {
    pub code: i64,
    pub message: String,
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for ProviderError {}

/// LLM Provider trait。
#[async_trait]
pub trait Provider: Send + Sync {
    /// Provider 名称。
    fn name(&self) -> &str;

    /// 能力查询。
    fn capabilities(&self) -> ProviderCapabilities { ProviderCapabilities::default() }

    /// 单轮对话（无 system prompt）。
    async fn simple_chat(&self, message: &str, model: &str, temperature: f64) -> Result<String, ProviderError> {
        self.chat_with_system(None, message, model, temperature).await
    }

    /// 单轮对话（可带 system prompt）。
    async fn chat_with_system(&self, system_prompt: Option<&str>, message: &str, model: &str, temperature: f64) -> Result<String, ProviderError>;

    /// 多轮对话。
    async fn chat_with_history(&self, messages: &[ChatMessage], model: &str, temperature: f64) -> Result<String, ProviderError>;

    /// 完整聊天接口（含工具调用）。
    async fn chat(&self, request: ChatRequest, model: &str, temperature: f64) -> Result<ChatResponse, ProviderError>;

    /// 带工具定义的聊天（原生函数调用）。
    async fn chat_with_tools(&self, messages: &[ChatMessage], tools: &[ToolSpec], model: &str, temperature: f64) -> Result<ChatResponse, ProviderError> {
        let req = ChatRequest { messages: messages.to_vec(), tools: Some(tools.to_vec()), stream: false };
        self.chat(req, model, temperature).await
    }

    /// 是否支持原生工具调用。
    fn supports_native_tools(&self) -> bool { self.capabilities().native_tool_calling }

    /// 是否支持流式输出。
    fn supports_streaming(&self) -> bool { false }

    /// 是否支持视觉输入。
    fn supports_vision(&self) -> bool { self.capabilities().vision }

    /// 预热连接池。
    async fn warmup(&self) -> Result<(), ProviderError> { Ok(()) }

    /// 流式聊天。
    async fn stream_chat(&self, _request: ChatRequest, _model: &str, _temperature: f64) -> Result<tokio::sync::mpsc::Receiver<String>, ProviderError> {
        Err(ProviderError { code: -1, message: "streaming not supported".into() })
    }
}
