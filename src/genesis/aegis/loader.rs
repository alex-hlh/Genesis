//! 规则加载器 — 从 YAML 文件加载规则，支持多文件合并覆盖。

use super::types::*;
use std::path::Path;

/// 规则加载选项。
#[derive(Debug, Default)]
pub struct LoadRuleOptions {
    pub include_hard: bool,
    pub include_arch: bool,
    pub include_style: bool,
    pub include_security: bool,
    pub include_git: bool,
    pub include_test: bool,
    pub include_china: bool,
    pub custom_paths: Vec<String>,
}

/// 从 YAML 字符串加载规则。
pub fn load_rules_from_yaml(yaml: &str) -> Result<Vec<Rule>, String> {
    let file: RuleFile = serde_yaml::from_str(yaml)
        .map_err(|e| format!("规则 YAML 解析失败: {e}"))?;
    let mut rules = Vec::new();
    for def in file.rules {
        let level = def.level.as_deref()
            .and_then(RuleLevel::parse)
            .unwrap_or(RuleLevel::L3);
        let enforcement = match def.enforcement.as_deref() {
            Some("BLOCK_AND_WARN") => Enforcement::BlockAndWarn,
            _ => Enforcement::AuditOnly,
        };
        rules.push(Rule {
            id: def.id,
            description: def.description,
            rule_type: def.rule_type,
            level,
            enforcement,
            pattern: def.pattern,
            reference: def.reference,
            exclude: def.exclude,
        });
    }
    Ok(rules)
}

/// 根据选项加载所有规则。
pub fn load_rules(opts: &LoadRuleOptions) -> Vec<Rule> {
    let mut all = Vec::new();
    if opts.include_hard {
        if let Ok(r) = load_rules_from_yaml(super::DEFAULT_RULES_YAML) { all.extend(r); }
    }
    if opts.include_arch {
        if let Ok(r) = load_rules_from_yaml(super::ARCH_RULES_YAML) { all.extend(r); }
    }
    if opts.include_style {
        if let Ok(r) = load_rules_from_yaml(super::STYLE_RULES_YAML) { all.extend(r); }
    }
    if opts.include_security {
        if let Ok(r) = load_rules_from_yaml(super::SECURITY_RULES_YAML) { all.extend(r); }
    }
    if opts.include_git {
        if let Ok(r) = load_rules_from_yaml(super::GIT_RULES_YAML) { all.extend(r); }
    }
    if opts.include_test {
        if let Ok(r) = load_rules_from_yaml(super::TEST_RULES_YAML) { all.extend(r); }
    }
    if opts.include_china {
        if let Ok(r) = load_rules_from_yaml(super::CHINA_RULES_YAML) { all.extend(r); }
    }
    // 加载自定义路径
    for path in &opts.custom_paths {
        if let Ok(yaml) = std::fs::read_to_string(path) {
            if let Ok(r) = load_rules_from_yaml(&yaml) { all.extend(r); }
        }
    }
    all
}

/// 获取默认规则集（全部类别）。
pub fn get_default_rules() -> Vec<Rule> {
    load_rules(&LoadRuleOptions {
        include_hard: true,
        include_arch: true,
        include_style: true,
        include_security: true,
        include_git: true,
        include_test: true,
        include_china: true,
        ..Default::default()
    })
}
