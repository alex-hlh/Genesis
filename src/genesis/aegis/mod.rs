//! # Aegis — 规则引擎
//!
//! 三级规则体系：L1 红线（阻断）、L2 架构（警告+确认）、L3 风格（建议）
//!
//! 移植自 Paios 工程纪律规则集，扩充中国安全规则。
//! YAML 格式热加载，支持多层级覆盖。

pub mod compiler;
pub mod loader;
pub mod rules;
pub mod types;

pub use compiler::evaluate;
pub use loader::{get_default_rules, load_rules, LoadRuleOptions};
pub use types::{Rule, RuleContext, RuleLevel, RuleResult};

/// 默认规则集 YAML（编译时嵌入）。
pub const DEFAULT_RULES_YAML: &str = include_str!("rules/hard-rules.yaml");
pub const ARCH_RULES_YAML: &str = include_str!("rules/arch-rules.yaml");
pub const STYLE_RULES_YAML: &str = include_str!("rules/style-rules.yaml");
pub const SECURITY_RULES_YAML: &str = include_str!("rules/security-rules.yaml");
pub const GIT_RULES_YAML: &str = include_str!("rules/git-rules.yaml");
pub const TEST_RULES_YAML: &str = include_str!("rules/test-rules.yaml");
pub const CHINA_RULES_YAML: &str = include_str!("rules/china-rules.yaml");
