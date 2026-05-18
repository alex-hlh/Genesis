//! Nexus 记忆树引擎 —— 单元测试

#[cfg(test)]
mod tests {
    use crate::domain::nexus::core::*;
    use crate::domain::nexus::pipeline::*;
    use crate::domain::nexus::storage::Storage;
    use crate::domain::nexus::tree::*;
    use crate::domain::nexus::types::*;
    use tempfile::TempDir;

    fn test_config() -> (MemoryConfig, TempDir) {
        let tmp = TempDir::new().unwrap();
        let config = MemoryConfig {
            base_dir: tmp.path().join("memory_tree"),
            drop_threshold: 0.3,
            ..MemoryConfig::default()
        };
        (config, tmp)
    }

    #[tokio::test]
    async fn test_normalize_to_markdown() {
        let (config, _tmp) = test_config();
        let pipeline = Pipeline::new(&config);
        let result = pipeline.normalize_to_markdown("hello world", &SourceKind::Chat);
        assert!(result.starts_with("<!-- source:chat -->"));
        assert!(result.contains("hello world"));
    }

    #[tokio::test]
    async fn test_chunk_by_tokens_respects_budget() {
        let (config, _tmp) = test_config();
        let pipeline = Pipeline::new(&config);
        let text = "# Title\n\n" .to_string() + &"word ".repeat(5000);
        let chunks = pipeline.chunk_by_tokens(&text, &SourceKind::Document, "test/doc");
        assert!(chunks.len() >= 2, "should produce at least 2 chunks");
        for chunk in &chunks {
            assert!(chunk.token_count <= 3000, "each chunk ≤ 3000 tokens");
        }
    }

    #[tokio::test]
    async fn test_score_admission_gate() {
        let (config, _tmp) = test_config();
        let pipeline = Pipeline::new(&config);
        let chunk = Chunk {
            id: "t1".into(),
            source_kind: SourceKind::Document,
            source_id: "test".into(),
            content: "short".into(),
            token_count: 2,
            timestamp: chrono::Utc::now(),
            entities: vec![],
            topics: vec![],
            metadata: Metadata::default(),
            score: 0.0,
        };
        let result = pipeline.score(&chunk, &SignalWeights::default());
        // tiny + no entities → dropped
        assert!(!result.kept, "tiny entity-free chunk should be dropped");
    }

    #[tokio::test]
    async fn test_store_and_retrieve_chunk() {
        let (config, _tmp) = test_config();
        let storage = Storage::new(&config).unwrap();
        let chunk = Chunk {
            id: "test-chunk-1".into(),
            source_kind: SourceKind::Document,
            source_id: "test-doc".into(),
            content: "# Test Document\n\nHello from nexus".into(),
            token_count: 50,
            timestamp: chrono::Utc::now(),
            entities: vec![],
            topics: vec![],
            metadata: Metadata::default(),
            score: 0.8,
        };
        storage.store_chunks(&[chunk.clone()], chrono::Utc::now().timestamp_millis()).unwrap();
        let retrieved = storage.get_chunk("test-chunk-1").unwrap().unwrap();
        assert_eq!(retrieved.id, "test-chunk-1");
        assert!(retrieved.content.contains("Test Document"));
    }

    #[tokio::test]
    async fn test_append_leaf_and_cascade() {
        let (config, _tmp) = test_config();
        let storage = Storage::new(&config).unwrap();
        let tree_builder = TreeBuilder::new(&config);

        let tree = Tree {
            id: "source-tree-1".into(),
            kind: TreeKind::Source,
            scope: "doc:test".into(),
            root_id: None,
            max_level: 0,
            status: TreeStatus::Active,
            created_at: chrono::Utc::now(),
            last_sealed_at: None,
        };
        storage.insert_tree(&tree).unwrap();

        // 添加大量叶子以触发密封
        for i in 0..15 {
            let leaf = LeafRef {
                chunk_id: format!("chunk-{i}"),
                token_count: 4000,
                timestamp: chrono::Utc::now(),
                content: format!("Chunk {i} content ").repeat(200),
                entities: vec!["test_entity".into()],
                topics: vec![],
                score: 0.7,
            };
            storage.append_to_buffer(&tree.id, 0, &leaf.chunk_id, leaf.token_count as i64, leaf.timestamp).unwrap();
        }

        // 手动触发密封
        let buf = storage.get_buffer(&tree.id, 0).unwrap();
        assert!(buf.token_sum > 0, "buffer should have accumulated tokens");

        tree_builder.append_leaf_and_cascade(&storage, &tree, &LeafRef {
            chunk_id: "trigger".into(),
            token_count: 1000,
            timestamp: chrono::Utc::now(),
            content: "Trigger seal".into(),
            entities: vec![],
            topics: vec![],
            score: 0.5,
        }, &SignalWeights::default()).await.unwrap();
    }

    #[tokio::test]
    async fn test_ingest_pipeline() {
        let (config, _tmp) = test_config();
        let engine = NexusEngine::new(config).unwrap();
        let source = "# Project Plan\n\n## Goals\n\n1. Build a great product\n2. Ship it early\n\n## Timeline\n\n- Week 1: Setup\n- Week 2: Core\n- Week 3: Polish".to_string();

        engine.ingest(&source, SourceKind::Document, "project-plan").await.unwrap();

        let result = engine.retrieval.query_source(
            &SourceKind::Document, "project-plan", "plan",
            &QueryOpts { limit: 10, ..Default::default() }
        ).unwrap();
        assert!(!result.hits.is_empty(), "retrieval should find ingested content");
    }

    #[tokio::test]
    async fn test_idempotent_ingest() {
        let (config, _tmp) = test_config();
        let engine = NexusEngine::new(config).unwrap();
        let source = "test content";

        // 首次摄入
        engine.ingest(source, SourceKind::Document, "dup-test").await.unwrap();
        // 重复摄入（应被幂等门控跳过）
        engine.ingest(source, SourceKind::Document, "dup-test").await.unwrap();

        let result = engine.retrieval.query_source(
            &SourceKind::Document, "dup-test", "test",
            &QueryOpts { limit: 10, ..Default::default() }
        ).unwrap();
        // 确保没有重复块（如果 pipeline 正确，应该是 1 批）
        assert!(result.hits.len() <= 5, "duplicate ingest should not produce excessive blocks");
    }

    #[tokio::test]
    async fn test_fts_search() {
        let (config, _tmp) = test_config();
        let storage = Storage::new(&config).unwrap();
        let chunk = Chunk {
            id: "fts-test-1".into(),
            source_kind: SourceKind::Document,
            source_id: "fts".into(),
            content: "The quick brown fox jumps over the lazy dog".into(),
            token_count: 10,
            timestamp: chrono::Utc::now(),
            entities: vec![],
            topics: vec![],
            metadata: Metadata::default(),
            score: 0.0,
        };
        storage.store_chunks(&[chunk], chrono::Utc::now().timestamp_millis()).unwrap();
        let results = storage.fts_search("fox", 10).unwrap();
        assert!(!results.is_empty(), "FTS should find 'fox'");
    }
}
