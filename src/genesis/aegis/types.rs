use serde::{Deserialize, Serialize};
use std::fmt;

/// 规则级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleLevel {
    #[serde(rename = "L1")]
    L1,  // 红线 — 阻断操作
    #[serde(rename = "L2")]
    L2,  // 架构 — 警告+确认
    #[serde(rename = "L3")]
    L3,  // 风格 — 建议
}

impl RuleLevel {
    pub fn as_str(&self) -> &'static str {
        match self { Self::L1 => "L1", Self::L2 => "L2", Self::L3 => "L3" }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() { "L1" => Some(Self::L1), "L2" => Some(Self::L2), "L3" => Some(Self::L3), _ => None }
    }
}

impl fmt::Display for RuleLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// 执行方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enforcement {
    #[serde(rename = "BLOCK_AND_WARN")]
    BlockAndWarn,
    #[serde(rename = "AUDIT_ONLY")]
    AuditOnly,
}

/// 单条规则定义。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub description: String,
    #[serde(rename = "type")]
    pub rule_type: String,
    pub level: RuleLevel,
    pub enforcement: Enforcement,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub exclude: Option<Vec<String>>,
}

/// 规则评估上下文。
#[derive(Debug, Clone)]
pub struct RuleContext {
    pub file_path: String,
    pub content: String,
    pub agent_name: String,
    pub file_type: Option<String>,
}

/// 规则评估结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleResult {
    pub rule_id: String,
    pub level: RuleLevel,
    pub passed: bool,
    pub message: String,
    pub enforcement: Enforcement,
}

/// YAML 规则文件结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleFile {
    pub rules: Vec<RuleDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleDef {
    pub id: String,
    pub description: String,
    #[serde(rename = "type", default)]
    pub rule_type: String,
    pub level: Option<String>,
    pub enforcement: Option<String>,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub exclude: Option<Vec<String>>,
}
