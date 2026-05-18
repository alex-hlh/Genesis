//! # 存储层
//!
//! 双写策略：
//! - SQLite：索引（块、实体、评分、树、摘要）、FTS5 全文检索
//! - 文件系统：原始块和摘要的完整 Markdown（`<base_dir>/content/`）

use crate::domain::nexus::core::*;
use crate::domain::nexus::types::*;
use chrono::{DateTime, TimeZone, Utc};
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

/// 存储层 —— 组合 SQLite + 文件系统。
pub struct Storage {
    pub(crate) config: MemoryConfig,
}

impl Storage {
    /// 打开（或创建）数据库并初始化 schema。
    pub fn new(config: &MemoryConfig) -> Result<Self, MemoryError> {
        let storage = Self { config: config.clone() };
        let conn = storage.connection()?;
        storage.init_schema(&conn)?;
        Ok(storage)
    }

    // ── 连接管理 ──

    fn db_path(&self) -> std::path::PathBuf {
        self.config.base_dir.join(DB_FILE)
    }

    pub(crate) fn connection(&self) -> Result<Connection, MemoryError> {
        let path = self.db_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&path)?;
        conn.busy_timeout(std::time::Duration::from_secs(SQLITE_BUSY_TIMEOUT_SECS))?;
        Ok(conn)
    }

    fn init_schema(&self, conn: &Connection) -> Result<(), MemoryError> {
        conn.execute_batch(SCHEMA)?;
        Ok(())
    }

    // ── 块操作 ──

    /// 批量写入 Chunk（双写：SQLite + 文件系统）。
    pub fn store_chunks(&self, chunks: &[Chunk], timestamp_ms: i64) -> Result<(), MemoryError> {
        let conn = self.connection()?;
        let content_dir = self.config.content_root();

        for chunk in chunks {
            // SQLite 索引
            conn.execute(
                "INSERT OR IGNORE INTO mem_tree_chunks
                 (id, source_kind, source_id, content, token_count, timestamp_ms,
                  time_range_start_ms, time_range_end_ms, tags_json, seq_in_source, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    chunk.id,
                    chunk.source_kind.as_str_lossy(),
                    chunk.source_id,
                    chunk.content,
                    chunk.token_count,
                    chunk.timestamp.timestamp_millis(),
                    chunk.timestamp.timestamp_millis(),
                    chunk.metadata.time_range_end.unwrap_or(chunk.timestamp).timestamp_millis(),
                    serde_json::to_string(&chunk.metadata.tags)?,
                    0,
                    timestamp_ms,
                ],
            )?;

            // 文件系统：写入 Markdown
            let file_path = content_dir.join("chunks").join(format!("{}.md", chunk.id));
            if let Some(parent) = file_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let meta = format!("---\nsource_kind: {}\nsource_id: {}\ntimestamp: {}\ntoken_count: {}\n---\n\n",
                chunk.source_kind.as_str_lossy(), chunk.source_id, chunk.timestamp.to_rfc3339(), chunk.token_count);
            std::fs::write(&file_path, meta + &chunk.content)?;
        }

        Ok(())
    }

    pub fn get_chunk(&self, id: &str) -> Result<Option<Chunk>, MemoryError> {
        let conn = self.connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, source_kind, source_id, content, token_count, timestamp_ms
             FROM mem_tree_chunks WHERE id = ?1"
        )?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Chunk {
                id: row.get(0)?,
                source_kind: SourceKind::Other(row.get::<_, String>(1)?),
                source_id: row.get(2)?,
                content: row.get(3)?,
                token_count: row.get::<_, i64>(4)? as u32,
                timestamp: Utc.timestamp_millis_opt(row.get::<_, i64>(5)?).unwrap(),
                entities: Vec::new(),
                topics: Vec::new(),
                metadata: Metadata::default(),
                score: 0.0,
            }))
        } else {
            Ok(None)
        }
    }

    // ── 树操作 ──

    pub fn insert_tree(&self, tree: &Tree) -> Result<(), MemoryError> {
        let conn = self.connection()?;
        conn.execute(
            "INSERT INTO mem_tree_trees (id, kind, scope, root_id, max_level, status, created_at_ms, last_sealed_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                tree.id, tree.kind.as_str(), tree.scope, tree.root_id, tree.max_level,
                TreeStatus::Active.as_str(), tree.created_at.timestamp_millis(),
                tree.last_sealed_at.map(|t| t.timestamp_millis()),
            ],
        )?;
        Ok(())
    }

    pub fn get_tree_by_scope(&self, kind: TreeKind, scope: &str) -> Result<Option<Tree>, MemoryError> {
        let conn = self.connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, kind, scope, root_id, max_level, status, created_at_ms, last_sealed_at_ms
             FROM mem_tree_trees WHERE kind = ?1 AND scope = ?2"
        )?;
        let mut rows = stmt.query(params![kind.as_str(), scope])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Tree {
                id: row.get(0)?,
                kind,
                scope: row.get(2)?,
                root_id: row.get(3)?,
                max_level: row.get::<_, i64>(4)? as u32,
                status: TreeStatus::Active,
                created_at: ms_to_utc(row.get::<_, i64>(6)?),
                last_sealed_at: row.get::<_, Option<i64>>(7)?.map(ms_to_utc),
            }))
        } else {
            Ok(None)
        }
    }

    pub fn update_tree_max_level(&self, tree_id: &str, max_level: u32) -> Result<(), MemoryError> {
        let conn = self.connection()?;
        conn.execute("UPDATE mem_tree_trees SET max_level = ?1 WHERE id = ?2",
            params![max_level, tree_id])?;
        Ok(())
    }

    // ── 缓冲操作 ──

    pub fn get_buffer(&self, tree_id: &str, level: u32) -> Result<Buffer, MemoryError> {
        let conn = self.connection()?;
        let mut stmt = conn.prepare(
            "SELECT tree_id, level, item_ids_json, token_sum, oldest_at_ms
             FROM mem_tree_buffers WHERE tree_id = ?1 AND level = ?2"
        )?;
        let mut rows = stmt.query(params![tree_id, level])?;
        if let Some(row) = rows.next()? {
            let ids: Vec<String> = serde_json::from_str(&row.get::<_, String>(2)?)?;
            Ok(Buffer {
                tree_id: row.get(0)?,
                level: row.get::<_, i64>(1)? as u32,
                item_ids: ids,
                token_sum: row.get(3)?,
                oldest_at: row.get::<_, Option<i64>>(4)?.map(ms_to_utc),
            })
        } else {
            Ok(Buffer::empty(tree_id, level))
        }
    }

    pub fn append_to_buffer(&self, tree_id: &str, level: u32, item_id: &str,
                             tokens: i64, timestamp: DateTime<Utc>) -> Result<(), MemoryError> {
        let mut buf = self.get_buffer(tree_id, level)?;
        buf.item_ids.push(item_id.to_string());
        buf.token_sum += tokens;
        if buf.oldest_at.is_none() {
            buf.oldest_at = Some(timestamp);
        }
        self.upsert_buffer(&buf)?;
        Ok(())
    }

    pub fn clear_buffer(&self, tree_id: &str, level: u32) -> Result<(), MemoryError> {
        let empty = Buffer::empty(tree_id, level);
        self.upsert_buffer(&empty)
    }

    fn upsert_buffer(&self, buf: &Buffer) -> Result<(), MemoryError> {
        let conn = self.connection()?;
        let now_ms = Utc::now().timestamp_millis();
        conn.execute(
            "INSERT INTO mem_tree_buffers (tree_id, level, item_ids_json, token_sum, oldest_at_ms, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(tree_id, level) DO UPDATE SET
                 item_ids_json = excluded.item_ids_json,
                 token_sum = excluded.token_sum,
                 oldest_at_ms = excluded.oldest_at_ms,
                 updated_at_ms = ?6",
            params![
                buf.tree_id, buf.level, serde_json::to_string(&buf.item_ids)?,
                buf.token_sum, buf.oldest_at.map(|t| t.timestamp_millis()), now_ms,
            ],
        )?;
        Ok(())
    }

    // ── 摘要操作 ──

    pub fn insert_summary(&self, node: &SummaryNode) -> Result<(), MemoryError> {
        let conn = self.connection()?;

        // SQLite：仅存 500 字符预览
        let preview: String = node.content.chars().take(500).collect();
        let content_path = self.write_summary_file(node)?;
        let sha256 = self.sha256_of(&node.content);

        conn.execute(
            "INSERT INTO mem_tree_summaries
             (id, tree_id, tree_kind, level, parent_id, child_ids_json, content, token_count,
              entities_json, topics_json, time_range_start_ms, time_range_end_ms, score,
              sealed_at_ms, deleted, content_path, content_sha256)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                node.id, node.tree_id, node.tree_kind.as_str(), node.level, node.parent_id,
                serde_json::to_string(&node.child_ids)?, preview, node.token_count,
                serde_json::to_string(&node.entities)?, serde_json::to_string(&node.topics)?,
                node.time_range_start.timestamp_millis(), node.time_range_end.timestamp_millis(),
                node.score as f64, node.sealed_at.timestamp_millis(),
                node.deleted as i64, content_path, sha256,
            ],
        )?;

        Ok(())
    }

    /// 将摘要完整内容写入文件系统。
    fn write_summary_file(&self, node: &SummaryNode) -> Result<String, MemoryError> {
        let dir = self.config.content_root().join("summaries").join(&node.tree_id);
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{}.md", node.id));
        let content = format!(
            "---\ntree_id: {}\ntree_kind: {}\nlevel: {}\n---\n\n{}",
            node.tree_id, node.tree_kind.as_str(), node.level, node.content
        );
        std::fs::write(&path, content)?;
        Ok(path.to_string_lossy().to_string())
    }

    fn sha256_of(&self, content: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        hex::encode(hasher.finalize())
    }

    // ── 幂等门控 ──

    pub fn is_source_ingested(&self, kind: SourceKind, source_id: &str) -> Result<bool, MemoryError> {
        let conn = self.connection()?;
        let mut stmt = conn.prepare(
            "SELECT 1 FROM mem_tree_ingested_sources WHERE source_kind = ?1 AND source_id = ?2"
        )?;
        let exists = stmt.query(params![kind.as_str_lossy(), source_id])?.next()?.is_some();
        Ok(exists)
    }

    pub fn mark_source_ingested(&self, kind: SourceKind, source_id: &str) -> Result<(), MemoryError> {
        let conn = self.connection()?;
        conn.execute(
            "INSERT OR IGNORE INTO mem_tree_ingested_sources (source_kind, source_id, ingested_at_ms)
             VALUES (?1, ?2, ?3)",
            params![kind.as_str_lossy(), source_id, Utc::now().timestamp_millis()],
        )?;
        Ok(())
    }

    // ── 全文检索 (FTS5) ──

    pub fn fts_search(&self, query: &str, limit: usize) -> Result<Vec<Chunk>, MemoryError> {
        let conn = self.connection()?;
        let sql = "SELECT c.id, c.source_kind, c.source_id, c.content, c.token_count, c.timestamp_ms
                   FROM mem_tree_chunks c
                   JOIN mem_tree_chunks_fts fts ON c.id = fts.rowid
                   WHERE mem_tree_chunks_fts MATCH ?1
                   ORDER BY rank
                   LIMIT ?2";
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params![query, limit as i64], |row| {
            Ok(Chunk {
                id: row.get(0)?,
                source_kind: SourceKind::Other(row.get::<_, String>(1)?),
                source_id: row.get(2)?,
                content: row.get(3)?,
                token_count: row.get::<_, i64>(4)? as u32,
                timestamp: Utc.timestamp_millis_opt(row.get::<_, i64>(5)?).unwrap(),
                entities: Vec::new(),
                topics: Vec::new(),
                metadata: Metadata::default(),
                score: 0.0,
            })
        })?;
        let mut chunks = Vec::new();
        for row in rows {
            chunks.push(row?);
        }
        Ok(chunks)
    }
}

// ── Schema ─────────────────────────────────────────────────────────────

const SCHEMA: &str = "
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS mem_tree_chunks (
    id                  TEXT PRIMARY KEY,
    source_kind         TEXT NOT NULL,
    source_id           TEXT NOT NULL,
    content             TEXT NOT NULL,
    token_count         INTEGER NOT NULL,
    timestamp_ms        INTEGER NOT NULL,
    time_range_start_ms INTEGER NOT NULL,
    time_range_end_ms   INTEGER NOT NULL,
    tags_json           TEXT NOT NULL DEFAULT '[]',
    seq_in_source       INTEGER NOT NULL DEFAULT 0,
    created_at_ms       INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_chunks_source ON mem_tree_chunks(source_kind, source_id);
CREATE INDEX IF NOT EXISTS idx_chunks_ts ON mem_tree_chunks(timestamp_ms);

CREATE VIRTUAL TABLE IF NOT EXISTS mem_tree_chunks_fts USING fts5(
    content, content=mem_tree_chunks, content_rowid=id
);

CREATE TABLE IF NOT EXISTS mem_tree_score (
    chunk_id            TEXT PRIMARY KEY,
    total               REAL NOT NULL,
    token_count_signal  REAL NOT NULL,
    unique_words_signal REAL NOT NULL,
    metadata_weight     REAL NOT NULL,
    source_weight       REAL NOT NULL,
    interaction_weight  REAL NOT NULL,
    entity_density      REAL NOT NULL,
    dropped             INTEGER NOT NULL DEFAULT 0,
    reason              TEXT,
    computed_at_ms      INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS mem_tree_entity_index (
    entity_id   TEXT NOT NULL,
    node_id     TEXT NOT NULL,
    node_kind   TEXT NOT NULL,
    score       REAL NOT NULL,
    timestamp_ms INTEGER NOT NULL,
    PRIMARY KEY (entity_id, node_id)
);

CREATE TABLE IF NOT EXISTS mem_tree_trees (
    id              TEXT PRIMARY KEY,
    kind            TEXT NOT NULL,
    scope           TEXT NOT NULL,
    root_id         TEXT,
    max_level       INTEGER NOT NULL DEFAULT 0,
    status          TEXT NOT NULL DEFAULT 'active',
    created_at_ms   INTEGER NOT NULL,
    last_sealed_at_ms INTEGER
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_trees_kind_scope ON mem_tree_trees(kind, scope);

CREATE TABLE IF NOT EXISTS mem_tree_summaries (
    id                TEXT PRIMARY KEY,
    tree_id           TEXT NOT NULL,
    tree_kind         TEXT NOT NULL,
    level             INTEGER NOT NULL,
    parent_id         TEXT,
    child_ids_json    TEXT NOT NULL DEFAULT '[]',
    content           TEXT NOT NULL,
    token_count       INTEGER NOT NULL,
    entities_json     TEXT NOT NULL DEFAULT '[]',
    topics_json       TEXT NOT NULL DEFAULT '[]',
    time_range_start_ms INTEGER NOT NULL,
    time_range_end_ms   INTEGER NOT NULL,
    score             REAL NOT NULL DEFAULT 0.0,
    sealed_at_ms      INTEGER NOT NULL,
    deleted           INTEGER NOT NULL DEFAULT 0,
    content_path      TEXT,
    content_sha256    TEXT,
    embedding         BLOB,
    FOREIGN KEY (tree_id) REFERENCES mem_tree_trees(id)
);

CREATE INDEX IF NOT EXISTS idx_summaries_tree_level ON mem_tree_summaries(tree_id, level);

CREATE TABLE IF NOT EXISTS mem_tree_buffers (
    tree_id       TEXT NOT NULL,
    level         INTEGER NOT NULL,
    item_ids_json TEXT NOT NULL DEFAULT '[]',
    token_sum     INTEGER NOT NULL DEFAULT 0,
    oldest_at_ms  INTEGER,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY (tree_id, level),
    FOREIGN KEY (tree_id) REFERENCES mem_tree_trees(id)
);

CREATE TABLE IF NOT EXISTS mem_tree_entity_hotness (
    entity_id       TEXT PRIMARY KEY,
    mention_count_30d INTEGER NOT NULL DEFAULT 0,
    distinct_sources  INTEGER NOT NULL DEFAULT 0,
    last_seen_ms      INTEGER,
    last_hotness      REAL,
    last_updated_ms   INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS mem_tree_ingested_sources (
    source_kind   TEXT NOT NULL,
    source_id     TEXT NOT NULL,
    ingested_at_ms INTEGER NOT NULL,
    PRIMARY KEY (source_kind, source_id)
);
";

// ── 工具函数 ──

fn ms_to_utc(ms: i64) -> DateTime<Utc> {
    Utc.timestamp_millis_opt(ms).unwrap()
}

impl TreeStatus {
    fn as_str(self) -> &'static str {
        match self {
            TreeStatus::Active => "active",
            TreeStatus::Archived => "archived",
        }
    }
}
