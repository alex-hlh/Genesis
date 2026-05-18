//! # Auto-fetch 循环
//!
//! 每 N 分钟遍历已配连接器，调用 fetch() 获取增量数据。

use crate::domain::scheduler::types::SchedulerConfig;
use std::sync::Arc;

/// 连接器 trait —— 由具体连接器实现。
#[async_trait::async_trait]
pub trait Fetcher: Send + Sync {
    fn name(&self) -> &str;
    async fn fetch(&self) -> anyhow::Result<FetchResult>;
}

/// 抓取结果。
#[derive(Debug, Clone)]
pub struct FetchResult {
    pub new_items: usize,
    pub errors: Vec<String>,
    pub duration_ms: u64,
}

/// Auto-fetch 循环。
pub struct AutoFetchLoop {
    config: SchedulerConfig,
    fetchers: Arc<Vec<Box<dyn Fetcher>>>,
}

impl AutoFetchLoop {
    pub fn new(config: &SchedulerConfig, fetchers: Vec<Box<dyn Fetcher>>) -> Self {
        Self {
            config: config.clone(),
            fetchers: Arc::new(fetchers),
        }
    }

    /// 启动循环。每次遍历所有连接器，间隔可配。
    pub async fn run(&self) {
        let interval_secs = (self.config.autofetch_interval_minutes * 60).max(60) as u64;
        log::info!("[autofetch] starting, interval={}s", interval_secs);

        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(interval_secs)).await;
            self.fetch_all().await;
        }
    }

    /// 遍历所有连接器。
    pub async fn fetch_all(&self) {
        for fetcher in self.fetchers.iter() {
            log::debug!("[autofetch] fetching {}", fetcher.name());
            match fetcher.fetch().await {
                Ok(r) => {
                    if r.new_items > 0 {
                        log::info!("[autofetch] {}: {} new items in {}ms",
                            fetcher.name(), r.new_items, r.duration_ms);
                    }
                    if !r.errors.is_empty() {
                        log::warn!("[autofetch] {}: {} errors", fetcher.name(), r.errors.len());
                    }
                }
                Err(e) => {
                    log::error!("[autofetch] {} failed: {}", fetcher.name(), e);
                }
            }
        }
    }
}
