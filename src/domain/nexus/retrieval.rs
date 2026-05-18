//! # 检索层
//!
//! 分层缓存策略：热（内存）/ 温（SQLite 内存模式）/ 凉（FTS5）/ 冷（文件系统）
//! 检索流程：先查缓存 → FTS5 → 语义重排（Phase 4）

use crate::domain::nexus::core::*;
use crate::domain::nexus::types::*;
use crate::domain::nexus::storage::Storage;
use std::num::NonZeroUsize;
use std::sync::Mutex;

/// 分层检索器。
pub struct Retrieval {
    storage: Storage,
    /// 热缓存：最近查询结果（LRU 简化版：固定大小 Vec）。
    hot_cache: Mutex<lru::LruCache<String, Vec<RetrievalHit>>>,
}

impl Retrieval {
    /// 创建检索器。
    pub fn new(storage: &Storage) -> Self {
        Self {
            storage: Storage::new(&storage.config).expect("storage init"),
            hot_cache: Mutex::new(lru::LruCache::new(NonZeroUsize::new(128).unwrap())),
        }
    }

    /// 按源树检索。
    ///
    /// 检索流程：热缓存 → FTS5 → 语义重排/时间序排序。
    pub fn query_source(&self, kind: &SourceKind, source_id: &str, query: &str,
                         opts: &QueryOpts) -> Result<QueryResponse, MemoryError> {
        let scope = format!("{}:{}", kind.as_str_lossy(), source_id);
        let cache_key = format!("source:{scope}:{query}:{}", opts.limit);

        // 1. 查热缓存
        {
            let mut cache = self.hot_cache.lock().unwrap();
            if let Some(hits) = cache.get(&cache_key) {
                return Ok(QueryResponse {
                    hits: hits.clone(),
                    total: hits.len(),
                    truncated: false,
                });
            }
        }

        // 2. FTS5 全文检索
        let mut chunks = self.storage.fts_search(query, opts.limit)?;

        // 3. 转换为 RetrievalHit
        let hits: Vec<RetrievalHit> = chunks.drain(..).map(|c| RetrievalHit {
            node_id: c.id,
            node_kind: NodeKind::Chunk,
            tree_id: scope.clone(),
            tree_kind: TreeKind::Source,
            tree_scope: scope.clone(),
            level: 0,
            content: c.content,
            entities: c.entities,
            topics: c.topics,
            time_range_start: c.timestamp,
            time_range_end: c.metadata.time_range_end.unwrap_or(c.timestamp),
            score: c.score,
            child_ids: Vec::new(),
            source_ref: Some(c.source_id),
        }).collect();

        let total = hits.len();
        let truncated = total > opts.limit;
        let hits: Vec<RetrievalHit> = hits.into_iter().take(opts.limit).collect();

        // 4. 写入热缓存
        {
            let mut cache = self.hot_cache.lock().unwrap();
            cache.put(cache_key, hits.clone());
        }

        Ok(QueryResponse { hits, total, truncated })
    }

    /// 全局树检索。
    pub fn query_global(&self, opts: &QueryOpts) -> Result<QueryResponse, MemoryError> {
        // Phase 3b 桩：按时间倒序查源树摘要
        self.query_source(&SourceKind::Other("global".into()), "_all", "", opts)
    }

    /// 主题树检索。
    pub fn query_topic(&self, entity_id: &str, opts: &QueryOpts) -> Result<QueryResponse, MemoryError> {
        // Phase 3c 桩
        Ok(QueryResponse { hits: vec![], total: 0, truncated: false })
    }

    /// 下钻：根据父节点 ID 展开子节点。
    pub fn drill_down(&self, parent_id: &str, limit: usize) -> Result<Vec<RetrievalHit>, MemoryError> {
        let conn = self.storage.connection()?;
        let mut stmt = conn.prepare(
            "SELECT child_ids_json FROM mem_tree_summaries WHERE id = ?1"
        )?;
        let child_ids: Vec<String> = match stmt.query_row(params![parent_id], |row| {
            let json: String = row.get(0)?;
            serde_json::from_str(&json).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
        }) {
            Ok(ids) => ids,
            Err(_) => return Ok(vec![]),
        };

        let mut hits = Vec::new();
        for cid in child_ids.iter().take(limit) {
            if let Ok(Some(chunk)) = self.storage.get_chunk(cid) {
                hits.push(RetrievalHit {
                    node_id: chunk.id,
                    node_kind: NodeKind::Chunk,
                    tree_id: String::new(),
                    tree_kind: TreeKind::Source,
                    tree_scope: String::new(),
                    level: 0,
                    content: chunk.content,
                    entities: chunk.entities,
                    topics: chunk.topics,
                    time_range_start: chunk.timestamp,
                    time_range_end: chunk.metadata.time_range_end.unwrap_or(chunk.timestamp),
                    score: chunk.score,
                    child_ids: vec![],
                    source_ref: None,
                });
            }
        }

        Ok(hits)
    }

    /// 实体搜索。
    pub fn search_entities(&self, query: &str, limit: usize) -> Result<Vec<EntityHit>, MemoryError> {
        let conn = self.storage.connection()?;
        let mut stmt = conn.prepare(
            "SELECT entity_id, COUNT(*) as cnt, MAX(score)
             FROM mem_tree_entity_index
             WHERE entity_id LIKE ?1
             GROUP BY entity_id
             ORDER BY cnt DESC
             LIMIT ?2"
        )?;
        let hits = stmt.query_map(params![format!("%{query}%"), limit as i64], |row| {
            Ok(EntityHit {
                entity_id: row.get(0)?,
                mention_count: row.get::<_, i64>(1)? as u64,
                max_score: row.get::<_, f64>(2)? as f32,
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(hits)
    }

    /// 语义重排（Phase 4 桩）。
    #[allow(unused_variables)]
    pub fn rerank_by_similarity(&self, hits: &mut [RetrievalHit], query: &str) {
        // Phase 4：排序规则暂时按 score 降序
        hits.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    }
}

/// 实体搜索结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityHit {
    pub entity_id: String,
    pub mention_count: u64,
    pub max_score: f32,
}

// 为了 params! 宏兼容
use rusqlite::params;
use serde::{Deserialize, Serialize};
