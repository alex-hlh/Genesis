//! # TokenJuice — 增强版压缩引擎
//!
//! 完整管线：HTML→Markdown 转换 → ANSI 清洗 → URL 截断 → 合规脱敏 → 首尾摘要 → Token 截断
//!
//! 特色：
//! - 三级压缩（低/中/高），通过 `compression.yaml` 控制
//! - 内置合规正则（手机/身份证/银行卡/API Key/JWT）
//! - AES-256-GCM 加密敏感原值
//! - 压缩后 ≤3000 token

pub mod compliance;
pub mod compressor;
pub mod sanitizer;

pub use compressor::{CompressConfig, CompressLevel, CompressResult, TokenJuice};
pub use compliance::{ComplianceConfig, ComplianceSanitizer, SensitiveKind, SensitiveSpan};
pub use sanitizer::{sanitize, SanitizeConfig, SanitizeResult};
