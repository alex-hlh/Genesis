//! # 三级树构建
//!
//! Source Tree：每个数据源独立滚动缓冲区 → 级联密封
//! Topic Tree：按热度算法构建（Phase 3c 预留）
//! Global Tree：每日全局摘要（Phase 3b 预留）

use crate::domain::nexus::core::*;
use crate::domain::nexus::storage::Storage;
use crate::domain::nexus::types::*;
use anyhow::Result;
use chrono::Utc;

/// 树构建器。
pub struct TreeBuilder {
    config: MemoryConfig,
}

impl TreeBuilder {
    pub fn new(config: &MemoryConfig) -> Self {
        Self { config: config.clone() }
    }

    /// 为一批新 Chunk 构建/更新三级树。
    pub async fn build_trees(&self, storage: &Storage, chunks: &[Chunk]) -> Result<(), MemoryError> {
        for chunk in chunks {
            // 1. Source Tree：每数据源独立
            let tree = self.get_or_create_source_tree(storage, &chunk.source_kind, &chunk.source_id)?;
            let leaf = LeafRef {
                chunk_id: chunk.id.clone(),
                token_count: chunk.token_count,
                timestamp: chunk.timestamp,
                content: chunk.content.clone(),
                entities: chunk.entities.clone(),
                topics: chunk.topics.clone(),
                score: chunk.score,
            };
            self.append_leaf_and_cascade(storage, &tree, &leaf, &self.config.weights).await?;

            // 2. Topic Tree：按实体路由（Phase 3c 桩）
            // 3. Global Tree：每日摘要（Phase 3b 桩）
        }
        Ok(())
    }

    // ── 源树管理 ──

    fn get_or_create_source_tree(&self, storage: &Storage, kind: &SourceKind, source_id: &str) -> Result<Tree, MemoryError> {
        let scope = format!("{}:{}", kind.as_str_lossy(), source_id);
        match storage.get_tree_by_scope(TreeKind::Source, &scope)? {
            Some(t) => Ok(t),
            None => {
                let tree = Tree {
                    id: uuid::Uuid::new_v4().to_string(),
                    kind: TreeKind::Source,
                    scope,
                    root_id: None,
                    max_level: 0,
                    status: TreeStatus::Active,
                    created_at: Utc::now(),
                    last_sealed_at: None,
                };
                storage.insert_tree(&tree)?;
                Ok(tree)
            }
        }
    }

    // ── 级联密封（bucket seal） ──

    /// 追加叶子到 L0 缓冲区并级联密封。
    pub(crate) async fn append_leaf_and_cascade(&self, storage: &Storage, tree: &Tree, leaf: &LeafRef,
                                weights: &SignalWeights) -> Result<(), MemoryError> {
        // 1. 推入 L0 缓冲区
        storage.append_to_buffer(&tree.id, 0, &leaf.chunk_id, leaf.token_count as i64, leaf.timestamp)?;

        // 2. 从 L0 开始级联密封
        let mut level = 0u32;
        for _ in 0..MAX_CASCADE_DEPTH {
            let buf = storage.get_buffer(&tree.id, level)?;
            if buf.is_empty() || !self.should_seal(&buf) {
                break;
            }
            self.seal_one_level(storage, tree, &buf, weights).await?;
            level += 1;
        }

        Ok(())
    }

    /// 判断 buffer 是否应密封。
    fn should_seal(&self, buf: &Buffer) -> bool {
        if buf.level == 0 {
            buf.token_sum >= INPUT_TOKEN_BUDGET as i64
        } else {
            buf.item_ids.len() >= SUMMARY_FANOUT as usize
        }
    }

    /// 执行一级密封。
    async fn seal_one_level(&self, storage: &Storage, tree: &Tree, buf: &Buffer,
                       weights: &SignalWeights) -> Result<String, MemoryError> {
        let target_level = buf.level + 1;

        // 构建输入
        let mut inputs: Vec<SummaryInput> = Vec::with_capacity(buf.item_ids.len());
        for id in &buf.item_ids {
            if let Some(chunk) = storage.get_chunk(id)? {
                inputs.push(SummaryInput {
                    id: chunk.id,
                    content: chunk.content,
                    token_count: chunk.token_count,
                    entities: chunk.entities,
                    topics: chunk.topics,
                    time_range_start: chunk.timestamp,
                    time_range_end: chunk.metadata.time_range_end.unwrap_or(chunk.timestamp),
                    score: chunk.score,
                });
            }
        }

        if inputs.is_empty() {
            return Err(MemoryError::InvalidArgument("seal_one_level: no inputs".into()));
        }

        // 计算时间范围和分数
        let time_range_start = inputs.iter().map(|i| i.time_range_start).min().unwrap_or_else(Utc::now);
        let time_range_end = inputs.iter().map(|i| i.time_range_end).max().unwrap_or_else(Utc::now);
        let score = inputs.iter().map(|i| i.score).fold(f32::NEG_INFINITY, f32::max).max(0.0);

        // 摘要器（当前使用 InertSummariser —— 简单拼接）
        let output = InertSummariser
            .summarise(&inputs, &SummaryContext {
                tree_id: &tree.id,
                tree_kind: tree.kind,
                target_level,
                token_budget: OUTPUT_TOKEN_BUDGET,
            })
            .await
            .map_err(|e| MemoryError::LlmFailed(e.to_string()))?;

        // 摘要内容嵌入（Phase 4 桩）
        let embedding = None;

        // 写入事务
        let summary_id = uuid::Uuid::new_v4().to_string();
        storage.insert_summary(&SummaryNode {
            id: summary_id.clone(),
            tree_id: tree.id.clone(),
            tree_kind: tree.kind,
            level: target_level,
            parent_id: None,
            child_ids: buf.item_ids.clone(),
            content: output.content,
            token_count: output.token_count,
            entities: output.entities,
            topics: output.topics,
            time_range_start,
            time_range_end,
            score,
            sealed_at: Utc::now(),
            deleted: false,
            embedding,
        })?;

        storage.clear_buffer(&tree.id, buf.level)?;
        storage.update_tree_max_level(&tree.id, target_level)?;

        Ok(summary_id)
    }
}

// ── InertSummariser ────────────────────────────────────────────────────

/// 简单拼接型摘要器（无 LLM），用于 Phase 3a 验证。
pub struct InertSummariser;

#[async_trait::async_trait]
impl Summariser for InertSummariser {
    async fn summarise(&self, inputs: &[SummaryInput], ctx: &SummaryContext<'_>) -> anyhow::Result<SummaryOutput> {
        let mut content = String::new();
        let mut token_count = 0u32;
        let mut entities = Vec::new();
        let mut topics = Vec::new();

        for input in inputs {
            if token_count + input.token_count > ctx.token_budget {
                break;
            }
            content.push_str(&format!("> {} — {:?}..{:?}\n\n{}\n\n",
                input.id, input.time_range_start, input.time_range_end, input.content));
            token_count += input.token_count;
            entities.extend(input.entities.iter().cloned());
            topics.extend(input.topics.iter().cloned());
        }

        // 去重
        entities.sort();
        entities.dedup();
        topics.sort();
        topics.dedup();

        Ok(SummaryOutput { content, token_count, entities, topics })
    }
}
