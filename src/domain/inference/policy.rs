//! # 路由策略
//!
//! 根据模型 hint 和任务复杂度决定路由目标。

use serde::{Deserialize, Serialize};

/// Tier → hint 映射表。
pub const TIER_MAP: &[(&str, &str)] = &[
    ("reasoning-v1",       "reasoning"),
    ("reasoning-quick-v1", "chat"),
    ("agentic-v1",         "agentic"),
    ("coding-v1",          "coding"),
    ("summarization-v1",   "summarization"),
];

/// 任务复杂度分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskCategory {
    /// 反应、分类、格式化 → 本地优先。
    Lightweight,
    /// 摘要、有限工具编排 → hint 敏感。
    Medium,
    /// 深度推理、长上下文 → 仅远程。
    Heavy,
}

/// 路由目标。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoutingTarget {
    Local { model: String },
    Remote { model: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LatencyBudget { #[default] Normal, Low }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CostSensitivity { #[default] Normal, High }

/// 路由提示。
#[derive(Debug, Clone, Default)]
pub struct RoutingHints {
    pub privacy_required: bool,
    pub latency_budget: LatencyBudget,
    pub cost_sensitivity: CostSensitivity,
}

/// 根据模型名或 hint 分类任务复杂度。
pub fn classify(model: &str) -> TaskCategory {
    if let Some(hint) = model.strip_prefix("hint:") {
        match hint {
            "reaction" | "classify" | "format" | "sentiment" | "lightweight" => TaskCategory::Lightweight,
            "summarize" | "medium" | "tool_lite" => TaskCategory::Medium,
            _ => TaskCategory::Heavy,
        }
    } else {
        TaskCategory::Heavy
    }
}

/// 将 tier 名称转为 hint。
pub fn tier_to_hint(model: &str) -> Option<&'static str> {
    TIER_MAP.iter().find(|(t, _)| *t == model).map(|(_, h)| *h)
}

/// 决定路由目标。
///
/// 返回 `(primary, fallback)`。
pub fn decide(
    category: TaskCategory,
    local_model: &str,
    remote_model: &str,
    local_available: bool,
    hints: &RoutingHints,
) -> (RoutingTarget, Option<RoutingTarget>) {
    if hints.privacy_required {
        return (RoutingTarget::Local { model: local_model.to_string() }, None);
    }
    if category == TaskCategory::Heavy {
        return (RoutingTarget::Remote { model: remote_model.to_string() }, None);
    }
    let local_bias = (hints.latency_budget == LatencyBudget::Low) as i32
        + (hints.cost_sensitivity == CostSensitivity::High) as i32;
    let use_local = local_available && match category {
        TaskCategory::Lightweight => true,
        TaskCategory::Medium => local_bias > 0,
        TaskCategory::Heavy => false,
    };
    if use_local {
        (RoutingTarget::Local { model: local_model.to_string() },
         Some(RoutingTarget::Remote { model: remote_model.to_string() }))
    } else {
        (RoutingTarget::Remote { model: remote_model.to_string() }, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_lightweight() {
        assert_eq!(classify("hint:reaction"), TaskCategory::Lightweight);
        assert_eq!(classify("hint:classify"), TaskCategory::Lightweight);
        assert_eq!(classify("hint:lightweight"), TaskCategory::Lightweight);
    }

    #[test]
    fn test_classify_medium() {
        assert_eq!(classify("hint:summarize"), TaskCategory::Medium);
        assert_eq!(classify("hint:medium"), TaskCategory::Medium);
    }

    #[test]
    fn test_classify_heavy_default() {
        assert_eq!(classify("hint:reasoning"), TaskCategory::Heavy);
        assert_eq!(classify("hint:chat"), TaskCategory::Heavy);
        assert_eq!(classify("gpt-4o"), TaskCategory::Heavy);
    }

    #[test]
    fn test_lightweight_local_healthy() {
        let (p, f) = decide(TaskCategory::Lightweight, "local", "remote", true, &RoutingHints::default());
        assert_eq!(p, RoutingTarget::Local { model: "local".into() });
        assert_eq!(f, Some(RoutingTarget::Remote { model: "remote".into() }));
    }

    #[test]
    fn test_lightweight_local_unhealthy() {
        let (p, f) = decide(TaskCategory::Lightweight, "local", "remote", false, &RoutingHints::default());
        assert_eq!(p, RoutingTarget::Remote { model: "remote".into() });
        assert!(f.is_none());
    }

    #[test]
    fn test_medium_without_hints_routes_remote() {
        let (p, _) = decide(TaskCategory::Medium, "local", "remote", true, &RoutingHints::default());
        assert_eq!(p, RoutingTarget::Remote { model: "remote".into() });
    }

    #[test]
    fn test_medium_with_latency_bias_routes_local() {
        let hints = RoutingHints { latency_budget: LatencyBudget::Low, ..Default::default() };
        let (p, _) = decide(TaskCategory::Medium, "local", "remote", true, &hints);
        assert_eq!(p, RoutingTarget::Local { model: "local".into() });
    }

    #[test]
    fn test_heavy_always_remote() {
        let (p, _) = decide(TaskCategory::Heavy, "local", "remote", true, &RoutingHints::default());
        assert_eq!(p, RoutingTarget::Remote { model: "remote".into() });
    }

    #[test]
    fn test_privacy_required_forces_local() {
        let hints = RoutingHints { privacy_required: true, ..Default::default() };
        let (p, f) = decide(TaskCategory::Heavy, "local", "remote", false, &hints);
        assert_eq!(p, RoutingTarget::Local { model: "local".into() });
        assert!(f.is_none());
    }

    #[test]
    fn test_tier_to_hint_mapping() {
        assert_eq!(tier_to_hint("reasoning-v1"), Some("reasoning"));
        assert_eq!(tier_to_hint("coding-v1"), Some("coding"));
        assert_eq!(tier_to_hint("unknown-v1"), None);
    }
}
