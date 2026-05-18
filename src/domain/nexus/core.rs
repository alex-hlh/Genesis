//! Nexus 配置、错误类型与引擎入口

use crate::domain::nexus::types::*;
use crate::domain::nexus::pipeline::Pipeline;
use crate::domain::nexus::storage::Storage;
use crate::domain::nexus::retrieval::Retrieval;
use crate::domain::nexus::tree::TreeBuilder;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

// ── 常量 ─────────────────────────────────────────────────────────────────

/// L0 buffer 密封 Token 阈值。
pub const INPUT_TOKEN_BUDGET: u32 = 50_000;

/// 摘要输出 Token 预算。
pub const OUTPUT_TOKEN_BUDGET: u32 = 5_000;

/// L1+ 密封触发的子节点数。
pub const SUMMARY_FANOUT: u32 = 10;

/// buffer 强制密封超时（7天）。
pub const DEFAULT_FLUSH_AGE_SECS: i64 = 7 * 24 * 60 * 60;

/// 级联最大深度。
pub const MAX_CASCADE_DEPTH: u32 = 100;

/// 准入评分阈值。
pub const DEFAULT_DROP_THRESHOLD: f32 = 0.3;

/// 明确保留阈值（跳过 LLM）。
pub const DEFAULT_DEFINITE_KEEP: f32 = 0.85;

/// 明确丢弃阈值（跳过 LLM）。
pub const DEFAULT_DEFINITE_DROP: f32 = 0.15;

/// 最低 Token 数（防空）。
pub const TOKEN_MIN: u32 = 20;

/// 默认检索限额。
pub const DEFAULT_QUERY_LIMIT: usize = 20;

/// 最大检索限额。
pub const MAX_QUERY_LIMIT: usize = 100;

/// 语义重排截断数。
pub const QUERY_RERANK_CUTOFF: usize = 50;

/// SQLite 忙等待超时（秒）。
pub const SQLITE_BUSY_TIMEOUT_SECS: u64 = 15;

/// 数据库目录名。
pub const DB_DIR: &str = "memory_tree";

/// 数据库文件名。
pub const DB_FILE: &str = "chunks.db";

/// 默认列表限额。
pub const DEFAULT_LIST_LIMIT: usize = 100;

/// 最大列表限额。
pub const MAX_LIST_LIMIT: usize = 10_000;

// ── 配置 ─────────────────────────────────────────────────────────────────

/// Nexus 记忆树配置。支持从 YAML 加载。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryConfig {
    /// 记忆存储根目录。默认为 `~/.genesis/memory_tree/`。
    pub base_dir: PathBuf,

    /// 嵌入端点（Ollama）。`None` 禁用。
    pub embedding_endpoint: Option<String>,

    /// 嵌入模型名。需 768-dim 向量。
    pub embedding_model: Option<String>,

    /// 嵌入超时（毫秒）。
    pub embedding_timeout_ms: u64,

    /// 严格模式：嵌入失败时拒绝密封。
    pub embedding_strict: bool,

    /// LLM 提取器端点。
    pub llm_extractor_endpoint: Option<String>,

    /// LLM 提取器模型。
    pub llm_extractor_model: Option<String>,

    /// LLM 提取器超时（毫秒）。
    pub llm_extractor_timeout_ms: u64,

    /// LLM 摘要器端点。
    pub llm_summariser_endpoint: Option<String>,

    /// LLM 摘要器模型。
    pub llm_summariser_model: Option<String>,

    /// LLM 摘要器超时（毫秒）。
    pub llm_summariser_timeout_ms: u64,

    /// 摘要内容目录。`None` 则使用 `base_dir/content/`。
    pub content_dir: Option<PathBuf>,

    /// 本地回退模型。
    pub local_model: Option<String>,

    /// 准入评分阈值。
    pub drop_threshold: f32,

    /// 信号权重。
    pub weights: SignalWeights,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        let base = dirs_or_default();
        Self {
            base_dir: base.clone(),
            embedding_endpoint: None,
            embedding_model: None,
            embedding_timeout_ms: 10_000,
            embedding_strict: false,
            llm_extractor_endpoint: Some("http://localhost:11434".into()),
            llm_extractor_model: Some("gemma3:4b".into()),
            llm_extractor_timeout_ms: 15_000,
            llm_summariser_endpoint: Some("http://localhost:11434".into()),
            llm_summariser_model: Some("gemma3:4b".into()),
            llm_summariser_timeout_ms: 120_000,
            content_dir: None,
            local_model: None,
            drop_threshold: DEFAULT_DROP_THRESHOLD,
            weights: SignalWeights::default(),
        }
    }
}

impl MemoryConfig {
    /// 从 YAML 字符串加载配置。
    pub fn from_yaml(yaml: &str) -> Result<Self> {
        Ok(serde_yaml::from_str(yaml)?)
    }

    /// 获取内容目录。
    pub fn content_root(&self) -> PathBuf {
        self.content_dir
            .clone()
            .unwrap_or_else(|| self.base_dir.join("content"))
    }
}

fn dirs_or_default() -> PathBuf {
    directories::UserDirs::new()
        .map(|d| d.home_dir().join(".genesis").join("memory_tree"))
        .unwrap_or_else(|| PathBuf::from(".genesis/memory_tree"))
}

// ── 错误类型 ─────────────────────────────────────────────────────────────

/// Nexus 模块的错误类型。
#[derive(Error, Debug)]
pub enum MemoryError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Chunk dropped: {0}")]
    ChunkDropped(String),

    #[error("Invalid argument: {0}")]
    InvalidArgument(String),

    #[error("Embedding failed: {0}")]
    EmbeddingFailed(String),

    #[error("LLM call failed: {0}")]
    LlmFailed(String),

    #[error("Other: {0}")]
    Other(String),
}

impl From<anyhow::Error> for MemoryError {
    fn from(e: anyhow::Error) -> Self {
        MemoryError::Other(e.to_string())
    }
}

// ── 引擎 ─────────────────────────────────────────────────────────────────

/// Nexus 记忆树引擎。组合 pipeline + storage + retrieval + tree_builder。
pub struct NexusEngine {
    pub config: MemoryConfig,
    pub storage: Storage,
    pub pipeline: Pipeline,
    pub retrieval: Retrieval,
    pub tree_builder: TreeBuilder,
}

impl NexusEngine {
    /// 使用给定配置创建引擎并初始化存储。
    pub fn new(config: MemoryConfig) -> Result<Self> {
        let storage = Storage::new(&config)?;
        let retrieval = Retrieval::new(&storage);
        let pipeline = Pipeline::new(&config);
        let tree_builder = TreeBuilder::new(&config);

        Ok(Self {
            config,
            storage,
            pipeline,
            retrieval,
            tree_builder,
        })
    }

    /// 完整的记忆摄入链路：normalize → chunk → compress → score → store → build_trees。
    pub async fn ingest(&self, source: &str, source_kind: SourceKind, source_id: &str) -> Result<(), MemoryError> {
        // 1. 幂等门控：跳过已摄入的数据源
        if self.storage.is_source_ingested(source_kind.clone(), source_id)? {
            log::debug!("[nexus] source already ingested: {source_kind:?}/{source_id}");
            return Ok(());
        }

        // 2. 规范化为 Markdown
        let markdown = self.pipeline.normalize_to_markdown(source, &source_kind);

        // 3. 切块（≤ 3000 token）
        let chunks = self.pipeline.chunk_by_tokens(&markdown, &source_kind, source_id);

        if chunks.is_empty() {
            return Ok(());
        }

        // 4. 压缩 + 评分 + 准入
        let mut admitted: Vec<Chunk> = Vec::with_capacity(chunks.len());
        for chunk in chunks {
            let compressed = self.pipeline.compress(&chunk);
            let scored = self.pipeline.score(&compressed, &self.config.weights);
            if scored.kept {
                admitted.push(compressed);
            } else {
                log::debug!("[nexus] chunk dropped: {:?}", scored.drop_reason);
            }
        }

        if admitted.is_empty() {
            return Ok(());
        }

        // 5. 双写存储
        let timestamp_ms = chrono::Utc::now().timestamp_millis();
        self.storage.store_chunks(&admitted, timestamp_ms)?;

        // 6. 构建/更新三级摘要树
        self.tree_builder.build_trees(&self.storage, &admitted).await?;

        // 7. 标记已摄入
        self.storage.mark_source_ingested(source_kind.clone(), source_id)?;

        log::info!("[nexus] ingested {} blocks from {source_kind:?}/{source_id}", admitted.len());
        Ok(())
    }
}
