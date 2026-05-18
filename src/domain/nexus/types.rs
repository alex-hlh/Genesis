//! Nexus 核心类型定义

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

// ── 树类型 ───────────────────────────────────────────────────────────────

/// 树种类：每个变体对应一棵独立的摘要树。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreeKind {
    /// 每数据源一棵树 (`chat:slack:#eng`, `email:gmail:user`)
    Source,
    /// 每实体/主题一棵树（Phase 3c）
    Topic,
    /// 跨源每日摘要树（Phase 3b）
    Global,
}

impl TreeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Topic => "topic",
            Self::Global => "global",
        }
    }
}

/// 树的活动状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreeStatus {
    Active,
    Archived,
}

/// 节点种类（用于检索区分）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum NodeKind {
    Summary,
    Chunk,
}

// ── 树实例 ───────────────────────────────────────────────────────────────

/// 一棵摘要树的元数据。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tree {
    pub id: String,
    pub kind: TreeKind,
    pub scope: String,
    pub root_id: Option<String>,
    pub max_level: u32,
    pub status: TreeStatus,
    pub created_at: DateTime<Utc>,
    pub last_sealed_at: Option<DateTime<Utc>>,
}

// ── 摘要节点 ──────────────────────────────────────────────────────────────

/// 已密封的摘要节点（不可变）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SummaryNode {
    pub id: String,
    pub tree_id: String,
    pub tree_kind: TreeKind,
    pub level: u32,
    pub parent_id: Option<String>,
    pub child_ids: Vec<String>,
    pub content: String,
    pub token_count: u32,
    pub entities: Vec<String>,
    pub topics: Vec<String>,
    pub time_range_start: DateTime<Utc>,
    pub time_range_end: DateTime<Utc>,
    pub score: f32,
    pub sealed_at: DateTime<Utc>,
    pub deleted: bool,
    pub embedding: Option<Vec<f32>>,
}

// ── 缓冲区 ────────────────────────────────────────────────────────────────

/// 未密封的前沿缓冲区，每 `(tree_id, level)` 一行。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Buffer {
    pub tree_id: String,
    pub level: u32,
    pub item_ids: Vec<String>,
    pub token_sum: i64,
    pub oldest_at: Option<DateTime<Utc>>,
}

impl Buffer {
    pub fn empty(tree_id: &str, level: u32) -> Self {
        Self {
            tree_id: tree_id.to_string(),
            level,
            item_ids: Vec::new(),
            token_sum: 0,
            oldest_at: None,
        }
    }

    pub fn is_empty(&self) -> bool { self.item_ids.is_empty() }

    pub fn is_stale(&self, now: DateTime<Utc>, max_age: chrono::Duration) -> bool {
        match self.oldest_at {
            Some(ts) => now.signed_duration_since(ts) > max_age,
            None => false,
        }
    }
}

// ── 原始数据块 ────────────────────────────────────────────────────────────

/// 最小记忆单元 —— 从原始数据切分而来。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    pub id: String,
    pub source_kind: SourceKind,
    pub source_id: String,
    pub content: String,
    pub token_count: u32,
    pub timestamp: DateTime<Utc>,
    pub entities: Vec<String>,
    pub topics: Vec<String>,
    pub metadata: Metadata,
    pub score: f32,
}

/// 数据来源类型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceKind {
    Chat,
    Email,
    Document,
    Code,
    Web,
    Other(String),
}

/// 块元数据。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Metadata {
    /// 原始文件名或消息 ID
    pub source_ref: Option<String>,
    /// 所有者
    pub owner: Option<String>,
    /// 自定义标签
    pub tags: Vec<String>,
    /// 时间范围（用于跨时间段聚合）
    pub time_range_end: Option<DateTime<Utc>>,
}

// ── 叶子引用 ─────────────────────────────────────────────────────────────

/// 正在追加到 L0 缓冲区的叶子。
#[derive(Debug, Clone)]
pub struct LeafRef {
    pub chunk_id: String,
    pub token_count: u32,
    pub timestamp: DateTime<Utc>,
    pub content: String,
    pub entities: Vec<String>,
    pub topics: Vec<String>,
    pub score: f32,
}

// ── 摘要器接口 ────────────────────────────────────────────────────────────

/// 摘要器的输入。
#[derive(Debug, Clone)]
pub struct SummaryInput {
    pub id: String,
    pub content: String,
    pub token_count: u32,
    pub entities: Vec<String>,
    pub topics: Vec<String>,
    pub time_range_start: DateTime<Utc>,
    pub time_range_end: DateTime<Utc>,
    pub score: f32,
}

/// 摘要调用上下文。
#[derive(Debug, Clone)]
pub struct SummaryContext<'a> {
    pub tree_id: &'a str,
    pub tree_kind: TreeKind,
    pub target_level: u32,
    pub token_budget: u32,
}

/// 摘要器输出。
#[derive(Debug, Clone)]
pub struct SummaryOutput {
    pub content: String,
    pub token_count: u32,
    pub entities: Vec<String>,
    pub topics: Vec<String>,
}

/// 摘要器 trait —— 将 N 个输入折叠为一条摘要。
#[async_trait::async_trait]
pub trait Summariser: Send + Sync {
    async fn summarise(&self, inputs: &[SummaryInput], ctx: &SummaryContext<'_>)
        -> anyhow::Result<SummaryOutput>;
}

// ── 检索类型 ─────────────────────────────────────────────────────────────

/// 检索命中项。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalHit {
    pub node_id: String,
    pub node_kind: NodeKind,
    pub tree_id: String,
    pub tree_kind: TreeKind,
    pub tree_scope: String,
    pub level: u32,
    pub content: String,
    pub entities: Vec<String>,
    pub topics: Vec<String>,
    pub time_range_start: DateTime<Utc>,
    pub time_range_end: DateTime<Utc>,
    pub score: f32,
    pub child_ids: Vec<String>,
    pub source_ref: Option<String>,
}

/// 检索响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResponse {
    pub hits: Vec<RetrievalHit>,
    pub total: usize,
    pub truncated: bool,
}

/// 检索选项。
#[derive(Debug, Clone)]
pub struct QueryOpts {
    pub limit: usize,
    pub offset: usize,
    pub min_score: f32,
    pub time_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
    pub entity_filter: Option<Vec<String>>,
}

impl Default for QueryOpts {
    fn default() -> Self {
        Self {
            limit: 20,
            offset: 0,
            min_score: 0.0,
            time_range: None,
            entity_filter: None,
        }
    }
}

// ── 评分类型 ─────────────────────────────────────────────────────────────

/// 各信号分量。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreSignals {
    pub token_count: f32,
    pub unique_words: f32,
    pub entity_density: f32,
    pub metadata_weight: f32,
    pub source_weight: f32,
    pub interaction_weight: f32,
    pub llm_importance: Option<f32>,
}

/// 信号权重。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalWeights {
    pub token_count: f32,
    pub unique_words: f32,
    pub entity_density: f32,
    pub metadata: f32,
    pub source: f32,
    pub interaction: f32,
    pub llm_importance: f32,
}

impl Default for SignalWeights {
    fn default() -> Self {
        Self {
            token_count: 1.0,
            unique_words: 1.0,
            entity_density: 1.5,
            metadata: 0.5,
            source: 0.3,
            interaction: 2.0,
            llm_importance: 2.0,
        }
    }
}

/// 评分结果。
#[derive(Debug, Clone)]
pub struct ScoreResult {
    pub chunk_id: String,
    pub total: f32,
    pub signals: ScoreSignals,
    pub kept: bool,
    pub drop_reason: Option<String>,
}

// ── 标签策略 ─────────────────────────────────────────────────────────────

/// 控制密封时实体/话题标签如何求解。
#[derive(Debug, Clone, Copy)]
pub enum LabelStrategy {
    /// 从子节点继承实体和话题。
    Inherit,
    /// 调用 LLM 重新提取。
    LlmExtract,
}

// ── 任务队列 ─────────────────────────────────────────────────────────────

/// 异步任务。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub kind: String,
    pub payload: String,
    pub dedupe_key: Option<String>,
    pub status: String,
    pub attempts: u32,
    pub max_attempts: u32,
    pub available_at_ms: i64,
    pub locked_until_ms: Option<i64>,
    pub last_error: Option<String>,
    pub created_at_ms: i64,
    pub started_at_ms: Option<i64>,
    pub completed_at_ms: Option<i64>,
}

// ── 分层缓存层级 ─────────────────────────────────────────────────────────

/// 缓存热度层级。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheTier {
    Hot,
    Warm,
    Cool,
    Cold,
}
