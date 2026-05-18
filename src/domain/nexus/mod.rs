//! # Nexus — 记忆树引擎
//!
//! Genesis 的核心记忆系统。实现三层摘要树（Source / Topic / Global），
//! 支持增量更新、全文检索、分层缓存。

pub mod core;
pub mod ingest;
pub mod pipeline;
pub mod retrieval;
pub mod storage;
pub mod tree;
pub mod types;

pub use core::{MemoryConfig, MemoryError, NexusEngine, DEFAULT_FLUSH_AGE_SECS,
    INPUT_TOKEN_BUDGET, MAX_CASCADE_DEPTH, OUTPUT_TOKEN_BUDGET, SUMMARY_FANOUT};
pub use ingest::NexusIngest;
pub use types::*;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
