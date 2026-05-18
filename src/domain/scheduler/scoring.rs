//! # Scoring Worker
//!
//! 后台持续对未评分的记忆块进行评分。

use crate::domain::scheduler::types::SchedulerConfig;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// 评分 worker。
pub struct ScoringWorker {
    config: SchedulerConfig,
    running: Arc<AtomicBool>,
}

impl ScoringWorker {
    pub fn new(config: &SchedulerConfig) -> Self {
        Self {
            config: config.clone(),
            running: Arc::new(AtomicBool::new(true)),
        }
    }

    /// 启动评分循环。
    pub async fn run(&self) {
        let interval = tokio::time::Duration::from_secs(self.config.scoring_interval_seconds.max(10));
        log::info!("[scoring] worker started, interval={:?}", interval);

        while self.running.load(Ordering::Relaxed) {
            tokio::time::sleep(interval).await;
            if let Err(e) = self.score_pending().await {
                log::error!("[scoring] pass failed: {e}");
            }
        }
    }

    /// 对未评分的块执行一次评分。
    async fn score_pending(&self) -> anyhow::Result<()> {
        log::debug!("[scoring] pass start");
        // Phase 1：调用 Nexus pipeline 的 score 接口
        // let unscored = storage.get_unscored_chunks(limit)?;
        // for chunk in unscored { pipeline.score(&chunk, &weights); }
        log::debug!("[scoring] pass complete");
        Ok(())
    }

    /// 停止 worker。
    pub fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }
}
