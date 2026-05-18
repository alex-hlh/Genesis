use serde::{Deserialize, Serialize};

/// 调度器配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerConfig {
    pub autofetch_interval_minutes: u32,
    pub scoring_interval_seconds: u64,
    pub subconscious_interval_minutes: u32,
    pub context_budget_tokens: u32,
    pub enabled: bool,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            autofetch_interval_minutes: 30,
            scoring_interval_seconds: 60,
            subconscious_interval_minutes: 5,
            context_budget_tokens: 4096,
            enabled: true,
        }
    }
}

/// 调度器状态。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerStatus {
    pub enabled: bool,
    pub autofetch_last_run: Option<f64>,
    pub scoring_last_run: Option<f64>,
    pub subconscious_last_tick: Option<f64>,
    pub total_ticks: u64,
    pub queue_depth: usize,
}

impl Default for SchedulerStatus {
    fn default() -> Self {
        Self {
            enabled: true,
            autofetch_last_run: None,
            scoring_last_run: None,
            subconscious_last_tick: None,
            total_ticks: 0,
            queue_depth: 0,
        }
    }
}
