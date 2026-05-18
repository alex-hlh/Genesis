//! # 任务队列
//!
//! 基于 `tokio::sync::mpsc`，支持优先级和指数退避重试。
//! 每个优先级一个独立 channel，Worker 共享 receiver。

use std::cmp::Ordering;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};
use tokio::time::{sleep, Duration};

/// 作业优先级。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobPriority {
    Critical = 0,
    High = 1,
    Normal = 2,
    Low = 3,
}

impl JobPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::High => "high",
            Self::Normal => "normal",
            Self::Low => "low",
        }
    }
}

/// 队列中的作业。
#[derive(Debug, Clone)]
pub struct QueueJob {
    pub id: String,
    pub kind: String,
    pub priority: JobPriority,
    pub payload: String,
    pub max_retries: u32,
    pub attempt: u32,
}

impl QueueJob {
    pub fn new(kind: &str, payload: &str, priority: JobPriority) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            kind: kind.to_string(),
            priority,
            payload: payload.to_string(),
            max_retries: 3,
            attempt: 0,
        }
    }
}

impl PartialOrd for QueueJob {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueJob {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let p = (self.priority as i32).cmp(&(other.priority as i32));
        p.then_with(|| self.id.cmp(&other.id))
    }
}

impl PartialEq for QueueJob {
    fn eq(&self, other: &Self) -> bool { self.id == other.id }
}
impl Eq for QueueJob {}

/// 指数退避 (1s, 2s, 4s, 8s… 上限 5min)
pub fn backoff_delay(attempt: u32) -> Duration {
    let delay_ms = 1_000u64.saturating_mul(2u64.saturating_pow(attempt));
    Duration::from_millis(delay_ms.min(300_000))
}

/// 处理结果。
#[derive(Debug, Clone)]
pub enum JobResult {
    Success,
    RetryLater,
    Failed(String),
}

/// 任务处理器 trait。
#[async_trait::async_trait]
pub trait JobHandler: Send + Sync {
    async fn handle(&self, job: &QueueJob) -> JobResult;
}

/// 优先级任务队列。
pub struct JobQueue {
    senders: [mpsc::UnboundedSender<QueueJob>; 4],
}

impl JobQueue {
    /// 创建优先级队列。启动 `workers_per_prio` × 4 个 worker。
    pub fn new<H: JobHandler + 'static>(handler: Arc<H>, workers_per_prio: usize) -> Self {
        let mut sndrs: [Option<mpsc::UnboundedSender<QueueJob>>; 4] = Default::default();

        for prio in 0..4 {
            let (tx, rx) = mpsc::unbounded_channel::<QueueJob>();
            let rx = Arc::new(Mutex::new(rx));

            for _ in 0..workers_per_prio {
                let rx = rx.clone();
                let h = handler.clone();
                let tx_retry = tx.clone();
                tokio::spawn(async move {
                    loop {
                        let job = {
                            let mut guard = rx.lock().await;
                            guard.recv().await
                        };
                        match job {
                            Some(job) => {
                                log::info!("[queue] exec {} kind={} prio={} attempt={}",
                                    job.id, job.kind, job.priority.as_str(), job.attempt);
                                match h.handle(&job).await {
                                    JobResult::Success => {}
                                    JobResult::RetryLater if job.attempt < job.max_retries => {
                                        let d = backoff_delay(job.attempt);
                                        log::warn!("[queue] {} retry {} in {:?}", job.id, job.attempt + 1, d);
                                        sleep(d).await;
                                        let mut j = job.clone();
                                        j.attempt += 1;
                                        let _ = tx_retry.send(j);
                                    }
                                    JobResult::RetryLater => {
                                        log::error!("[queue] {} max retries exceeded", job.id);
                                    }
                                    JobResult::Failed(e) => {
                                        log::error!("[queue] {} failed: {}", job.id, e);
                                    }
                                }
                            }
                            None => break,
                        }
                    }
                });
            }

            sndrs[prio] = Some(tx);
        }

        let arr = std::array::from_fn(|i| sndrs[i].take().expect("channel must be initialized"));
        Self { senders: arr }
    }

    /// 入队。
    pub fn enqueue(&self, kind: &str, payload: &str, priority: JobPriority) {
        let job = QueueJob::new(kind, payload, priority);
        let idx = priority as usize;
        if let Err(e) = self.senders[idx].send(job) {
            log::error!("[queue] send failed: {}", e);
        }
    }
}
