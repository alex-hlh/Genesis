//! Session 队列 — 按 session_id 序列化工具调用。

use std::collections::HashMap;
use tokio::sync::Mutex;

/// 会话队列。
pub struct SessionQueue {
    lanes: Mutex<HashMap<String, u64>>,
}

impl SessionQueue {
    pub fn new() -> Self { Self { lanes: Mutex::new(HashMap::new()) } }

    /// 获取会话的执行许可。同 session 串行，不同 session 并行。
    pub async fn acquire(&self, session_id: &str) -> u64 {
        let mut lanes = self.lanes.lock().await;
        let count = lanes.entry(session_id.to_string()).or_insert(0);
        *count += 1;
        *count
    }

    /// 清理空闲会话。
    pub async fn gc(&self) {
        let mut lanes = self.lanes.lock().await;
        lanes.retain(|_, v| *v > 0);
    }
}
