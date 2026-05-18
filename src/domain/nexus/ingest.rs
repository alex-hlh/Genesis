use crate::domain::nexus::pipeline::Pipeline;
use crate::domain::nexus::storage::NexusStorage;
use crate::domain::nexus::types::{SourceKind, Chunk};
use crate::domain::nexus::core::MemoryConfig;
use anyhow::{Result, Context};
use tracing::{info, error};

/// 数据摄入器
pub struct NexusIngest {
    pipeline: Pipeline,
    storage: NexusStorage,
}

impl NexusIngest {
    /// 创建新的数据摄入器
    pub fn new(pipeline: Pipeline, storage: NexusStorage) -> Self {
        Self { pipeline, storage }
    }
    
    /// 摄入原始数据
    pub async fn ingest_raw_data(&self, source: &str, data: &str) -> Result<()> {
        info!("[ingest] processing {} bytes from source: {}", data.len(), source);
        
        // 1. 标准化为Markdown
        let normalized = self.pipeline.normalize_to_markdown(
            data,
            &SourceKind::Other(source.to_string()),
        );
        
        // 2. 分块
        let chunks = self.pipeline.chunk_by_tokens(
            &normalized,
            &SourceKind::Other(source.to_string()),
            source,
        );
        
        info!("[ingest] created {} chunks", chunks.len());
        
        // 3. 存储每个块
        for (i, chunk) in chunks.iter().enumerate() {
            if let Err(e) = self.storage.store_chunk(chunk).await {
                error!("[ingest] failed to store chunk {}: {}", i, e);
                return Err(e).context(format!("Failed to store chunk {}", i));
            }
        }
        
        info!("[ingest] successfully ingested {} chunks from {}", chunks.len(), source);
        Ok(())
    }
    
    /// 摄入多个数据项
    pub async fn ingest_batch(&self, source: &str, items: Vec<String>) -> Result<()> {
        info!("[ingest] processing batch of {} items from {}", items.len(), source);
        
        for (i, item) in items.into_iter().enumerate() {
            if let Err(e) = self.ingest_raw_data(source, &item).await {
                error!("[ingest] batch item {} failed: {}", i, e);
                // 继续处理其他项，不中断整个批次
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_nexus_ingest_creation() {
        let config = MemoryConfig::default();
        let pipeline = Pipeline::new(&config);
        // 注意：这里需要实际的存储实现，暂时跳过
        // let storage = NexusStorage::new(":memory:").await.unwrap();
        // let ingest = NexusIngest::new(pipeline, storage);
        // assert!(ingest.storage.is_some());
    }
}