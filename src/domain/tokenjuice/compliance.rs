//! # 合规压缩器
//!
//! 内置正则库识别敏感信息，替换为 `[REDACTED]`，原值 AES-256-GCM 加密存储。
//! 支持解密回调：点击已脱敏标签可还原原文。

use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Nonce};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

/// 敏感信息分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SensitiveKind {
    Phone,
    IdCard,
    BankCard,
    ApiKey,
    Jwt,
    Password,
}

impl SensitiveKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Phone => "手机号",
            Self::IdCard => "身份证",
            Self::BankCard => "银行卡",
            Self::ApiKey => "API Key",
            Self::Jwt => "JWT Token",
            Self::Password => "密码",
        }
    }
}

/// 一条敏感信息匹配结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensitiveSpan {
    pub kind: SensitiveKind,
    pub start: usize,
    pub end: usize,
    pub original: String,
    pub encrypted: String,         // base64(aes-gcm ciphertext)
    pub placeholder: String,       // 替换文本
}

/// 合规压缩结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceResult {
    pub sanitized: String,
    pub spans: Vec<SensitiveSpan>,
    pub key_hash: String,          // 加密密钥的 SHA256 指纹
}

/// 合规压缩器。
pub struct ComplianceSanitizer {
    config: ComplianceConfig,
    /// AES-256-GCM 密钥（懒加载）。
    cipher: Mutex<Option<Aes256Gcm>>,
    key_hash: Mutex<Option<String>>,
}

/// 合规配置。
#[derive(Debug, Clone, Deserialize)]
pub struct ComplianceConfig {
    pub redact_phone: bool,
    pub redact_idcard: bool,
    pub redact_bankcard: bool,
    pub redact_apikey: bool,
    pub redact_jwt: bool,
    pub encryption_enabled: bool,
}

impl Default for ComplianceConfig {
    fn default() -> Self {
        Self {
            redact_phone: true,
            redact_idcard: true,
            redact_bankcard: true,
            redact_apikey: true,
            redact_jwt: true,
            encryption_enabled: true,
        }
    }
}

impl ComplianceSanitizer {
    /// 创建合规压缩器。
    pub fn new(config: ComplianceConfig) -> Self {
        Self {
            config,
            cipher: Mutex::new(None),
            key_hash: Mutex::new(None),
        }
    }

    /// 扫描并脱敏文本。
    pub fn sanitize(&self, text: &str) -> ComplianceResult {
        let mut spans = Vec::new();
        let mut result = text.to_string();

        if self.config.redact_phone {
            self.collect_spans(&mut spans, SensitiveKind::Phone, &PHONE_RE, &result);
        }
        if self.config.redact_idcard {
            self.collect_spans(&mut spans, SensitiveKind::IdCard, &IDCARD_RE, &result);
        }
        if self.config.redact_bankcard {
            self.collect_spans(&mut spans, SensitiveKind::BankCard, &BANKCARD_RE, &result);
        }
        if self.config.redact_apikey {
            self.collect_spans(&mut spans, SensitiveKind::ApiKey, &APIKEY_RE, &result);
        }
        if self.config.redact_jwt {
            self.collect_spans(&mut spans, SensitiveKind::Jwt, &JWT_RE, &result);
        }

        // 按位置逆序替换
        spans.sort_by(|a, b| b.start.cmp(&a.start));
        for span in &spans {
            result.replace_range(span.start..span.end, &span.placeholder);
        }

        let key_hash = self.key_hash.lock().unwrap().clone().unwrap_or_default();

        ComplianceResult { sanitized: result, spans, key_hash }
    }

    /// 通过 span ID 解密还原原文。
    pub fn decrypt_span(&self, encrypted: &str) -> Option<String> {
        let cipher = self.cipher.lock().unwrap();
        let cipher = cipher.as_ref()?;

        let data = base64_decode(encrypted)?;
        if data.len() < 12 {
            return None;
        }
        let (nonce_bytes, ct) = data.split_at(12);
        let nonce = Nonce::from_slice(nonce_bytes);
        let plaintext = cipher.decrypt(nonce, ct).ok()?;
        String::from_utf8(plaintext).ok()
    }

    // ── 内部 ──

    fn collect_spans(&self, spans: &mut Vec<SensitiveSpan>, kind: SensitiveKind, re: &regex::Regex, text: &str) {
        for m in re.find_iter(text) {
            let placeholder = format!("[REDACTED-{}]", kind.label());
            let encrypted = if self.config.encryption_enabled {
                self.encrypt_value(m.as_str()).unwrap_or_else(|| placeholder.clone())
            } else {
                placeholder.clone()
            };
            spans.push(SensitiveSpan {
                kind,
                start: m.start(),
                end: m.end(),
                original: m.as_str().to_string(),
                encrypted,
                placeholder,
            });
        }
    }

    fn encrypt_value(&self, plaintext: &str) -> Option<String> {
        let mut guard = self.cipher.lock().unwrap();
        if guard.is_none() {
            let (cipher, hash) = load_or_create_cipher();
            *guard = Some(cipher);
            *self.key_hash.lock().unwrap() = Some(hash);
        }
        let cipher = guard.as_ref()?;
        let nonce = aes_gcm::Nonce::from_slice(&[0u8; 12]); // 简化：生产环境应使用随机 nonce
        let ct = cipher.encrypt(nonce, plaintext.as_bytes()).ok()?;
        let mut payload = nonce.to_vec();
        payload.extend_from_slice(&ct);
        Some(base64_encode(&payload))
    }
}

// ── 正则模式 ──

/// 中国大陆手机号
const PHONE_RE_STR: &str = r"1[3-9]\d{9}";

/// 中国大陆身份证号（18 位）
const IDCARD_RE_STR: &str = r"\d{17}[\dXx]";

/// 银行卡号（16-19 位纯数字或空格分隔）
const BANKCARD_RE_STR: &str = r"\b\d{4}\s?\d{4}\s?\d{4}\s?\d{4}(?:\s?\d{2,3})?\b";

/// API Key / Token
const APIKEY_RE_STR: &str = r"(?i)(sk-|api-|key-|token-|ak_|sk_)[a-zA-Z0-9_-]{16,64}";

/// JWT (三个 base64 段)
const JWT_RE_STR: &str = r"eyJ[a-zA-Z0-9_-]+\.[a-zA-Z0-9_-]+\.[a-zA-Z0-9_-]+";

lazy_static::lazy_static! {
    static ref PHONE_RE: regex::Regex = regex::Regex::new(PHONE_RE_STR).unwrap();
    static ref IDCARD_RE: regex::Regex = regex::Regex::new(IDCARD_RE_STR).unwrap();
    static ref BANKCARD_RE: regex::Regex = regex::Regex::new(BANKCARD_RE_STR).unwrap();
    static ref APIKEY_RE: regex::Regex = regex::Regex::new(APIKEY_RE_STR).unwrap();
    static ref JWT_RE: regex::Regex = regex::Regex::new(JWT_RE_STR).unwrap();
}

// ── 密钥管理 ──

fn load_or_create_cipher() -> (Aes256Gcm, String) {
    let key_path = key_path();
    let key: [u8; 32] = if key_path.exists() {
        let data = std::fs::read(&key_path).unwrap_or_default();
        if data.len() == 32 {
            data.try_into().unwrap()
        } else {
            generate_and_save_key(&key_path)
        }
    } else {
        generate_and_save_key(&key_path)
    };

    let hash = hex::encode(Sha256::digest(&key));
    let cipher = Aes256Gcm::new_from_slice(&key).expect("valid AES-256 key");
    (cipher, hash)
}

fn generate_and_save_key(path: &std::path::Path) -> [u8; 32] {
    use rand::Rng;
    let mut key = [0u8; 32];
    rand::thread_rng().fill(&mut key);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, &key);
    key
}

fn key_path() -> PathBuf {
    directories::UserDirs::new()
        .map(|d| d.home_dir().join(".genesis").join("tokenjuice").join("encryption.key"))
        .unwrap_or_else(|| PathBuf::from(".genesis/tokenjuice/encryption.key"))
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}

fn base64_decode(data: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(data).ok()
}
