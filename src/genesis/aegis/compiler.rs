//! 规则编译器 — 对内容执行规则检查。

use crate::genesis::aegis::types::*;
use regex::Regex;

/// 对一组规则和上下文执行评估。
pub fn evaluate(rules: &[Rule], ctx: &RuleContext) -> Vec<RuleResult> {
    let mut results = Vec::new();
    for rule in rules {
        let passed = if let Some(ref pattern) = rule.pattern {
            match Regex::new(pattern) {
                Ok(re) => !re.is_match(&ctx.content),
                Err(_) => true, // 无效正则 → 通过
            }
        } else {
            // 无 pattern 的规则默认触发警告（如流程类规则）
            false
        };
        results.push(RuleResult {
            rule_id: rule.id.clone(),
            level: rule.level,
            passed,
            message: if passed {
                format!("[{}] ✅ {}", rule.id, rule.description)
            } else {
                format!("[{}] ❌ {} — {}", rule.id, rule.level, rule.description)
            },
            enforcement: rule.enforcement,
        });
    }
    results
}

/// 检查是否有 L1 违规（BLOCK_AND_WARN）。
pub fn has_blocking_violations(results: &[RuleResult]) -> Vec<&RuleResult> {
    results.iter()
        .filter(|r| !r.passed && r.level == RuleLevel::L1 && r.enforcement == Enforcement::BlockAndWarn)
        .collect()
}

/// 获取所有 L2 警告。
pub fn get_warnings(results: &[RuleResult]) -> Vec<&RuleResult> {
    results.iter()
        .filter(|r| !r.passed && r.level == RuleLevel::L2)
        .collect()
}

/// 获取所有 L3 建议。
pub fn get_suggestions(results: &[RuleResult]) -> Vec<&RuleResult> {
    results.iter()
        .filter(|r| !r.passed && r.level == RuleLevel::L3)
        .collect()
}
