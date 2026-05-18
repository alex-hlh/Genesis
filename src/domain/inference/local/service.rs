//! 本地推理服务 — 受 SchedulerGate 控制的推理调用。

use crate::domain::inference::traits::*;

/// 门控状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatePolicy {
    Aggressive,
    Normal,
    Throttled,
    Paused,
}

/// 本地推理服务。
pub struct LocalAiService {
    gate: GatePolicy,
}

impl LocalAiService {
    pub fn new() -> Self {
        Self { gate: GatePolicy::Normal }
    }

    /// 受门控控制的推理 —— gate 为 Paused 或 Throttled 时等待/退避。
    pub async fn gated_infer(&self, provider: &dyn Provider, prompt: &str, model: &str) -> Result<String, ProviderError> {
        match self.gate {
            GatePolicy::Paused => Err(ProviderError { code: -503, message: "inference paused by gate".into() }),
            GatePolicy::Throttled => {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                provider.simple_chat(prompt, model, 0.7).await
            }
            _ => provider.simple_chat(prompt, model, 0.7).await,
        }
    }

    /// 不受门控控制的推理。
    pub async fn public_infer(&self, provider: &dyn Provider, prompt: &str, model: &str) -> Result<String, ProviderError> {
        provider.simple_chat(prompt, model, 0.7).await
    }

    /// 更新门控状态。
    pub fn set_gate(&mut self, policy: GatePolicy) {
        self.gate = policy;
    }
}
