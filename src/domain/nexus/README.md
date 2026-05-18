# Nexus — 记忆树引擎

## 架构

```
数据源 → normalize_to_markdown() → chunk_by_tokens() → compress() → score() → store() → build_trees()
```

## 三级树

| 层级 | 用途 | 触发条件 |
|------|------|---------|
| **Source Tree** | 每数据源独立滚动缓冲区 | L0 ≥ 50k tokens 或 L1+ ≥ 10 子节点 |
| **Topic Tree** | 按实体/主题聚合（Phase 3c） | 热度算法 |
| **Global Tree** | 每日全局摘要（Phase 3b） | 定时调度 |

## 存储

- **SQLite** (`<base>/chunks.db`): 索引 + FTS5 全文检索
- **文件系统** (`<base>/content/`): 完整 Markdown，兼容 Obsidian

## 分层缓存

| 层级 | 介质 | 策略 |
|------|------|------|
| Hot | 内存 LRU (128 条) | 最近查询缓存 |
| Warm | SQLite 内存模式 | 近期高频块 |
| Cool | SQLite FTS5 | 按需检索 |
| Cold | 文件系统 | 归档项目 |

## 关键参数

| 参数 | 默认值 | 说明 |
|------|--------|------|
| `INPUT_TOKEN_BUDGET` | 50,000 | L0 buffer 密封阈值 |
| `OUTPUT_TOKEN_BUDGET` | 5,000 | 摘要输出 Token 预算 |
| `SUMMARY_FANOUT` | 10 | L1+ 密封触发的子节点数 |
| `DEFAULT_FLUSH_AGE_SECS` | 604,800 (7天) | buffer 强制密封超时 |
| `DEFAULT_DROP_THRESHOLD` | 0.3 | 准入评分阈值 |

## 模块文件

| 文件 | 职责 |
|------|------|
| `types.rs` | 核心数据结构 (Tree, Chunk, SummaryNode, Buffer, etc.) |
| `core.rs` | 配置、错误类型、NexusEngine 入口 |
| `pipeline.rs` | 数据管道 6 步 (normalize → chunk → compress → score → store → build) |
| `tree.rs` | 三级树构建 + bucket seal 级联密封算法 |
| `storage.rs` | SQLite + 文件系统双写，FTS5 |
| `retrieval.rs` | 分层缓存检索，FTS5 + 语义重排桩 |
| `tests.rs` | 单元测试 (管道、存储、密封、检索、幂等) |

## 用法

```rust
use genesis::domain::nexus::{NexusEngine, MemoryConfig, types::*};

let config = MemoryConfig::default();
let engine = NexusEngine::new(config)?;
engine.ingest("# My Doc\n\nHello", &SourceKind::Document, "my-doc").await?;

let result = engine.retrieval.query_source(
    &SourceKind::Document, "my-doc", "hello",
    &QueryOpts::default(),
)?;
```
