#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::nexus::pipeline::Pipeline;
    use crate::domain::nexus::core::MemoryConfig;
    
    #[test]
    fn test_normalize_to_markdown() {
        let config = MemoryConfig::default();
        let pipeline = Pipeline::new(&config);
        
        // 测试普通文本
        let result = pipeline.normalize_to_markdown("Hello, world!", &SourceKind::Chat);
        assert!(result.contains("<!-- source:chat -->"));
        assert!(result.contains("Hello, world!"));
        
        // 测试Markdown文本
        let md_text = "# Title\n\nThis is a paragraph.";
        let result = pipeline.normalize_to_markdown(md_text, &SourceKind::Document);
        assert!(result.contains("<!-- source:doc -->"));
        assert!(result.contains(md_text));
    }
    
    #[test]
    fn test_chunk_by_tokens() {
        let config = MemoryConfig::default();
        let pipeline = Pipeline::new(&config);
        
        // 创建一个长文本
        let mut long_text = String::new();
        for i in 0..100 {
            long_text.push_str(&format!("Line {}: This is a test line with some content.\n", i));
        }
        
        let chunks = pipeline.chunk_by_tokens(
            &long_text,
            &SourceKind::Chat,
            "test-source",
        );
        
        // 验证分块结果
        assert!(!chunks.is_empty());
        
        // 验证每个块的token数量不超过限制
        for chunk in &chunks {
            assert!(chunk.token_count <= 3000);
        }
        
        // 验证块的元数据
        for (i, chunk) in chunks.iter().enumerate() {
            assert!(chunk.id.contains("test-source"));
            assert_eq!(chunk.source_kind, SourceKind::Chat);
            assert_eq!(chunk.source_id, "test-source");
        }
    }
    
    #[test]
    fn test_chunk_by_tokens_with_headings() {
        let config = MemoryConfig::default();
        let pipeline = Pipeline::new(&config);
        
        // 创建带标题的文本
        let mut text = String::new();
        for i in 0..10 {
            text.push_str(&format!("## Section {}\n\n", i));
            for _ in 0..50 {
                text.push_str("This is a paragraph with some content that should be part of the chunk.\n");
            }
        }
        
        let chunks = pipeline.chunk_by_tokens(
            &text,
            &SourceKind::Document,
            "doc-source",
        );
        
        // 验证分块结果
        assert!(!chunks.is_empty());
        
        // 验证块的内容包含标题
        for chunk in &chunks {
            assert!(chunk.content.contains("## Section"));
        }
    }
    
    #[test]
    fn test_score_chunk() {
        let config = MemoryConfig::default();
        let pipeline = Pipeline::new(&config);
        
        // 创建一个测试块
        let chunk = Chunk {
            id: "test_chunk".to_string(),
            source_kind: SourceKind::Chat,
            source_id: "test".to_string(),
            content: "This is a test chunk with some meaningful content.".to_string(),
            token_count: 10,
            timestamp: Utc::now(),
            entities: vec!["entity1".to_string()],
            topics: vec!["topic1".to_string()],
            metadata: Metadata::default(),
            score: 0.0,
        };
        
        let weights = SignalWeights::default();
        let result = pipeline.score(&chunk, &weights);
        
        // 验证评分结果
        assert!(result.total >= 0.0);
        assert!(result.total <= 1.0);
        assert!(result.kept);
    }
}