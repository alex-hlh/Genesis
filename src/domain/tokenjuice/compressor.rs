//! # TokenJuice 压缩引擎
//!
//! 完整管线：预处理 → 清洗 → 合规脱敏 → 行级规则 → 首尾摘要 → Token 截断。
//!
//! 压缩级别控制 (compression.yaml)：
//! - `low`：基础清洗 + 敏感信息脱敏
//! - `medium`：清洗 + 脱敏 + URL 截断 + 首尾摘要
//! - `high`：全覆盖 + 非ASCII移除 + 激进摘要

use crate::domain::tokenjuice::compliance::{ComplianceConfig, ComplianceResult, ComplianceSanitizer, SensitiveSpan};
use crate::domain::tokenjuice::sanitizer::{sanitize, SanitizeConfig, SanitizeResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ── 配置 ─────────────────────────────────────────────────────────────────

/// 压缩级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompressLevel {
    Low,
    Medium,
    High,
}

impl CompressLevel {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "low" => Self::Low,
            "high" => Self::High,
            _ => Self::Medium,
        }
    }
}

/// 压缩管线配置。
#[derive(Debug, Clone, Deserialize)]
pub struct CompressConfig {
    pub global: GlobalConfig,
    pub levels: HashMap<String, LevelConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GlobalConfig {
    pub max_token_count: u32,
    pub min_compress_ratio: f64,
    pub tiny_output_passthrough: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LevelConfig {
    pub sanitize: SanitizeSettings,
    pub compliance: ComplianceSettings,
    pub summarise: SummariseSettings,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SanitizeSettings {
    pub strip_ansi: bool,
    pub trim_whitespace: bool,
    pub dedupe_blank_lines: bool,
    pub truncate_url: bool,
    pub remove_non_ascii: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ComplianceSettings {
    pub redact_phone: bool,
    pub redact_idcard: bool,
    pub redact_bankcard: bool,
    pub redact_apikey: bool,
    pub redact_jwt: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SummariseSettings {
    pub enabled: bool,
    pub head: usize,
    pub tail: usize,
}

impl CompressConfig {
    /// 从 YAML 加载配置。
    pub fn from_yaml(yaml: &str) -> Result<Self, String> {
        serde_yaml::from_str(yaml).map_err(|e| format!("Invalid compress config: {e}"))
    }
}

impl Default for CompressConfig {
    fn default() -> Self {
        let mut levels = HashMap::new();
        levels.insert("low".into(), LevelConfig {
            sanitize: SanitizeSettings { strip_ansi: true, trim_whitespace: true, dedupe_blank_lines: true, truncate_url: false, remove_non_ascii: false },
            compliance: ComplianceSettings { redact_phone: true, redact_idcard: true, redact_bankcard: false, redact_apikey: true, redact_jwt: false },
            summarise: SummariseSettings { enabled: false, head: 0, tail: 0 },
        });
        levels.insert("medium".into(), LevelConfig {
            sanitize: SanitizeSettings { strip_ansi: true, trim_whitespace: true, dedupe_blank_lines: true, truncate_url: true, remove_non_ascii: false },
            compliance: ComplianceSettings { redact_phone: true, redact_idcard: true, redact_bankcard: true, redact_apikey: true, redact_jwt: true },
            summarise: SummariseSettings { enabled: true, head: 15, tail: 5 },
        });
        levels.insert("high".into(), LevelConfig {
            sanitize: SanitizeSettings { strip_ansi: true, trim_whitespace: true, dedupe_blank_lines: true, truncate_url: true, remove_non_ascii: true },
            compliance: ComplianceSettings { redact_phone: true, redact_idcard: true, redact_bankcard: true, redact_apikey: true, redact_jwt: true },
            summarise: SummariseSettings { enabled: true, head: 6, tail: 6 },
        });
        Self { global: GlobalConfig { max_token_count: 3000, min_compress_ratio: 0.95, tiny_output_passthrough: 240 }, levels }
    }
}

// ── 结果 ─────────────────────────────────────────────────────────────────

/// 压缩结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressResult {
    pub text: String,
    pub original_chars: usize,
    pub compressed_chars: usize,
    pub ratio: f64,
    pub token_count: u32,
    pub sensitive_spans: Vec<SensitiveSpan>,
    pub level: String,
}

// ── 压缩器 ───────────────────────────────────────────────────────────────

/// TokenJuice 压缩引擎。
pub struct TokenJuice {
    config: CompressConfig,
    compliance: ComplianceSanitizer,
}

impl TokenJuice {
    /// 从 YAML 配置加载压缩器。
    pub fn from_yaml(yaml: &str) -> Result<Self, String> {
        let config = CompressConfig::from_yaml(yaml)?;
        Ok(Self::new(config))
    }

    /// 使用给定配置创建压缩器。
    pub fn new(config: CompressConfig) -> Self {
        let compliance = ComplianceSanitizer::new(ComplianceConfig {
            encryption_enabled: true,
            ..ComplianceConfig::default()
        });
        Self { config, compliance }
    }

    /// 执行完整压缩管线。
    pub fn compress(&self, text: &str, level: CompressLevel) -> CompressResult {
        let level_key = match level {
            CompressLevel::Low => "low",
            CompressLevel::Medium => "medium",
            CompressLevel::High => "high",
        };
        let lvl = self.config.levels.get(level_key)
            .unwrap_or_else(|| &self.config.levels["medium"]);
        let original_chars = text.chars().count();

        if original_chars <= self.config.global.tiny_output_passthrough {
            return CompressResult {
                text: text.to_string(),
                original_chars,
                compressed_chars: original_chars,
                ratio: 1.0,
                token_count: estimate_tokens(text),
                sensitive_spans: vec![],
                level: level_key.to_string(),
            };
        }

        // 1. 清洗
        let sanitize_cfg = SanitizeConfig {
            strip_ansi: lvl.sanitize.strip_ansi,
            trim_whitespace: lvl.sanitize.trim_whitespace,
            dedupe_blank_lines: lvl.sanitize.dedupe_blank_lines,
            truncate_url: lvl.sanitize.truncate_url,
            remove_non_ascii: lvl.sanitize.remove_non_ascii,
        };
        let SanitizeResult { cleaned, .. } = sanitize(text, &sanitize_cfg);

        // 2. 合规脱敏
        let ComplianceResult { sanitized, spans, .. } = self.compliance.sanitize(&cleaned);

        // 3. 首尾摘要
        let lines: Vec<&str> = sanitized.lines().collect();
        let total_lines = lines.len();
        let compressed = if lvl.summarise.enabled && total_lines > lvl.summarise.head + lvl.summarise.tail {
            let head: Vec<&str> = lines.iter().take(lvl.summarise.head).copied().collect();
            let tail: Vec<&str> = lines.iter().rev().take(lvl.summarise.tail).copied().rev().collect();
            let omitted = total_lines - lvl.summarise.head - lvl.summarise.tail;
            let mut out = head.join("\n");
            out.push_str(&format!("\n... {} lines omitted ...\n", omitted));
            out.push_str(&tail.join("\n"));
            out
        } else {
            sanitized.clone()
        };

        // 4. Token 截断
        let text = truncate_by_tokens(&compressed, self.config.global.max_token_count);
        let compressed_chars = text.chars().count();
        let token_count = estimate_tokens(&text);
        let ratio = if original_chars == 0 { 1.0 } else { compressed_chars as f64 / original_chars as f64 };

        CompressResult { text, original_chars, compressed_chars, ratio, token_count, sensitive_spans: spans, level: level_key.to_string() }
    }

    /// 解密敏感字段。
    pub fn decrypt(&self, encrypted: &str) -> Option<String> {
        self.compliance.decrypt_span(encrypted)
    }
}

// ── Token 估算 ───────────────────────────────────────────────────────────

pub fn estimate_tokens(text: &str) -> u32 {
    let chinese = text.chars().filter(|&c| (c as u32) > 0x4E00_u32 && (c as u32) < 0x9FFF_u32).count() as u32;
    let other = text.chars().count() as u32 - chinese;
    (chinese / 2) + (other / 4) + 1
}

fn truncate_by_tokens(text: &str, max_tokens: u32) -> String {
    let mut result = String::new();
    let mut tokens = 0u32;
    for line in text.lines() {
        let lt = estimate_tokens(line);
        if tokens + lt > max_tokens {
            if tokens == 0 {
                let chars: Vec<char> = line.chars().collect();
                let truncated: String = chars.into_iter().take((max_tokens * 4) as usize).collect();
                result.push_str(&truncated);
                result.push_str("\n... truncated ...");
            } else {
                result.push_str("\n... truncated ...");
            }
            break;
        }
        result.push_str(line);
        result.push('\n');
        tokens += lt;
    }
    result.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compress_low_redacts_phone() {
        let tj = TokenJuice::new(CompressConfig::default());
        let text = "Phone: 13812345678, no other info.".repeat(5);
        let r = tj.compress(&text, CompressLevel::Low);
        assert!(r.text.contains("[REDACTED-手机号]"), "text: {}", r.text);
        assert!(!r.text.contains("13812345678"));
    }

    #[test]
    fn test_compress_medium_with_omission() {
        let tj = TokenJuice::new(CompressConfig::default());
        let mut text = (1..30).map(|i| format!("Line {}", i)).collect::<Vec<_>>().join("\n");
        text.push_str("\n(id: 110101199001011234)");
        let r = tj.compress(&text, CompressLevel::Medium);
        assert!(r.text.contains("omitted"));
        assert!(r.text.contains("[REDACTED-身份证]"));
    }

    #[test]
    fn test_compress_high_respects_token_budget() {
        let tj = TokenJuice::new(CompressConfig::default());
        let long = "word ".repeat(20000);
        let r = tj.compress(&long, CompressLevel::High);
        assert!(r.token_count <= 3000, "token_count={}", r.token_count);
    }

    #[test]
    fn test_small_text_passthrough() {
        let tj = TokenJuice::new(CompressConfig::default());
        let r = tj.compress("tiny", CompressLevel::High);
        assert_eq!(r.ratio, 1.0);
    }

    #[test]
    fn test_yaml_config() {
        let cfg = CompressConfig::default();
        assert!(cfg.levels.contains_key("low"));
        assert!(cfg.levels.contains_key("medium"));
        assert!(cfg.levels.contains_key("high"));
    }
}
