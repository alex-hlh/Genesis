//! Triage 引擎 — 意图识别与分发。

use crate::domain::agent::types::AgentDefinition;
use serde::{Deserialize, Serialize};

/// Triage 决策结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriageDecision {
    pub target_agent: String,
    pub confidence: f64,
    pub reasoning: String,
}

/// Triage 输入信封。
#[derive(Debug, Clone)]
pub struct TriageEnvelope {
    pub message: String,
    pub context: serde_json::Value,
}

/// Triage 引擎 — 消息 → 目标 Agent。
pub struct TriageEngine {
    agents: Vec<AgentDefinition>,
}

impl TriageEngine {
    pub fn new(agents: Vec<AgentDefinition>) -> Self {
        Self { agents }
    }

    /// 路由消息到目标 Agent。
    ///
    /// 1. 关键词快速匹配（置信度 ≥ 0.8）
    /// 2. LLM 评估（置信度 ≥ 0.5）
    /// 3. 升级到 orchestrator
    pub async fn route(&self, envelope: &TriageEnvelope) -> TriageDecision {
        // 1. 关键词匹配
        if let Some(d) = self.keyword_match(envelope) {
            if d.confidence >= 0.8 { return d; }
        }

        // 2. LLM 评估（桩 — 返回 orchestrator）
        self.evaluate(envelope).await
            .unwrap_or_else(|| TriageDecision {
                target_agent: "orchestrator".into(),
                confidence: 0.5,
                reasoning: "evaluator returned no decision, default to orchestrator".into(),
            })
    }

    /// 关键词快速匹配。
    fn keyword_match(&self, envelope: &TriageEnvelope) -> Option<TriageDecision> {
        let msg = envelope.message.to_lowercase();
        for agent in &self.agents {
            let keywords = match agent.id.as_str() {
                "archivist" => vec!["memory", "remember", "recall", "记忆", "记住", "回忆"],
                "planner" => vec!["plan", "step", "分解", "规划", "步骤"],
                "critic" => vec!["review", "check", "审查", "检查", "review"],
                "summarizer" => vec!["summarize", "summary", "总结", "摘要"],
                _ => continue,
            };
            for kw in keywords {
                if msg.contains(kw) {
                    return Some(TriageDecision {
                        target_agent: agent.id.clone(),
                        confidence: 0.85,
                        reasoning: format!("keyword match: '{kw}'"),
                    });
                }
            }
        }
        None
    }

    /// LLM 评估（桩实现）。
    async fn evaluate(&self, _envelope: &TriageEnvelope) -> Option<TriageDecision> {
        None
    }
}
