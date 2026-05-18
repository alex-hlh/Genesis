//! # Model Router — 模型路由器
//!
//! 按任务类型将 LLM 请求路由到不同 Provider + 模型组合。
//!
//! Provider 链：DeepSeek → Qwen → Ollama
//! 路由策略：TaskCategory + RoutingHints → 选择 Local 或 Remote

pub mod factory;
pub mod local;
pub mod policy;
pub mod providers;
pub mod router;
pub mod traits;

pub mod shared;

pub use factory::make_provider;
pub use policy::{classify, decide, RoutingHints, RoutingTarget, TaskCategory};
pub use router::RouterProvider;
pub use traits::Provider;

/// 内部宏：快速获取 provider 引用（用于 local/service 等需要 &dyn Provider 的场景）。
pub fn provider_ref(p: &Box<dyn Provider>) -> &dyn Provider { p.as_ref() }
