//! # Agent Runtime — 声明式 Agent 运行时
//!
//! 消息 → Triage → Dispatcher → SessionAgent → Tool Loop → LLM 推理 → 输出

pub mod builtins;
pub mod dispatcher;
pub mod queue;
pub mod session;
pub mod subagent;
pub mod traits;
pub mod triage;
pub mod types;

pub use session::SessionAgent;
pub use traits::{PostTurnHook, Tool, ToolDispatcher};
pub use types::AgentConfig;

#[cfg(test)]
pub(crate) mod tests;
