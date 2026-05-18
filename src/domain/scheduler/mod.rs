//! # Scheduler — 主动调度器
//!
//! 核心组件：
//! - Auto-fetch 循环：每 30 分钟遍历已配连接器
//! - Scoring Worker：后台持续评分
//! - Subconscious 反射：心跳 + 学习 + 记忆回放
//! - 任务队列：tokio::sync::mpsc，支持优先级 + 指数退避

pub mod autofetch;
pub mod queue;
pub mod scoring;
pub mod subconscious;
pub mod types;

pub use autofetch::AutoFetchLoop;
pub use queue::{JobPriority, JobQueue, QueueJob};
pub use scoring::ScoringWorker;
pub use subconscious::SubconsciousLoop;
pub use types::*;
