use regex::Regex;
use lazy_static::lazy_static;
use tracing::Subscriber;
use tracing_subscriber::Layer;
use std::fmt;

lazy_static! {
    // 手机号正则（中国大陆）
    static ref PHONE_REGEX: Regex = Regex::new(r"1[3-9]\d{9}").unwrap();
    
    // 身份证号正则（18位）
    static ref IDCARD_REGEX: Regex = Regex::new(r"\d{17}[\dXx]").unwrap();
    
    // API Key正则（常见格式）
    static ref APIKEY_REGEX: Regex = Regex::new(r"sk-[a-zA-Z0-9]{32,}").unwrap();
    
    // JWT Token正则
    static ref JWT_REGEX: Regex = Regex::new(r"eyJ[a-zA-Z0-9_-]*\.eyJ[a-zA-Z0-9_-]*\.[a-zA-Z0-9_-]*").unwrap();
    
    // 银行卡号正则（16-19位）
    static ref BANKCARD_REGEX: Regex = Regex::new(r"\d{16,19}").unwrap();
    
    // 邮箱正则
    static ref EMAIL_REGEX: Regex = Regex::new(r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}").unwrap();
}

/// 日志脱敏过滤器
pub struct LogSanitizeFilter;

impl<S> Layer<S> for LogSanitizeFilter
where
    S: Subscriber,
{
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        // 获取事件信息
        let metadata = event.metadata();
        let message = format!("{}", event);
        
        // 脱敏处理
        let sanitized = sanitize_log(&message);
        
        // 输出脱敏后的日志
        println!(
            "[{}] {}",
            metadata.level(),
            sanitized
        );
    }
}

/// 日志脱敏函数
pub fn sanitize_log(message: &str) -> String {
    let mut result = message.to_string();
    
    // 脱敏手机号
    result = PHONE_REGEX.replace_all(&result, "[PHONE-REDACTED]").to_string();
    
    // 脱敏身份证号
    result = IDCARD_REGEX.replace_all(&result, "[IDCARD-REDACTED]").to_string();
    
    // 脱敏API Key
    result = APIKEY_REGEX.replace_all(&result, "[APIKEY-REDACTED]").to_string();
    
    // 脱敏JWT Token
    result = JWT_REGEX.replace_all(&result, "[JWT-REDACTED]").to_string();
    
    // 脱敏银行卡号（只对连续16-19位数字脱敏）
    result = BANKCARD_REGEX.replace_all(&result, |caps: &regex::Captures| {
        let matched = caps.get(0).unwrap().as_str();
        // 简单验证：银行卡号通常以62、4、5开头
        if matched.starts_with("62") || matched.starts_with("4") || matched.starts_with("5") {
            "[BANKCARD-REDACTED]".to_string()
        } else {
            matched.to_string()
        }
    }).to_string();
    
    // 脱敏邮箱
    result = EMAIL_REGEX.replace_all(&result, |caps: &regex::Captures| {
        let email = caps.get(0).unwrap().as_str();
        let parts: Vec<&str> = email.split('@').collect();
        if parts.len() == 2 {
            let username = parts[0];
            let domain = parts[1];
            let masked_username = if username.len() > 2 {
                format!("{}***{}", &username[..1], &username[username.len()-1..])
            } else {
                "***".to_string()
            };
            format!("{}@{}", masked_username, domain)
        } else {
            "[EMAIL-REDACTED]".to_string()
        }
    }).to_string();
    
    result
}

/// 创建日志过滤器
pub fn create_log_filter() -> tracing_subscriber::EnvFilter {
    let env_filter = std::env::var("RUST_LOG")
        .unwrap_or_else(|_| "info,genesis=debug".into());
    
    tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| env_filter.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sanitize_phone() {
        let input = "Phone: 13812345678";
        let result = sanitize_log(input);
        assert!(!result.contains("13812345678"));
        assert!(result.contains("[PHONE-REDACTED]"));
    }
    
    #[test]
    fn test_sanitize_idcard() {
        let input = "ID: 110101199001011234";
        let result = sanitize_log(input);
        assert!(!result.contains("110101199001011234"));
        assert!(result.contains("[IDCARD-REDACTED]"));
    }
    
    #[test]
    fn test_sanitize_apikey() {
        let input = "API Key: sk-abcdefghijklmnopqrstuvwxyz123456";
        let result = sanitize_log(input);
        assert!(!result.contains("sk-abcdefghijklmnopqrstuvwxyz123456"));
        assert!(result.contains("[APIKEY-REDACTED]"));
    }
    
    #[test]
    fn test_sanitize_jwt() {
        let input = "Token: eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        let result = sanitize_log(input);
        assert!(!result.contains("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U"));
        assert!(result.contains("[JWT-REDACTED]"));
    }
    
    #[test]
    fn test_sanitize_email() {
        let input = "Email: user@example.com";
        let result = sanitize_log(input);
        assert!(!result.contains("user@example.com"));
        assert!(result.contains("[EMAIL-REDACTED]"));
    }
    
    #[test]
    fn test_sanitize_bankcard() {
        let input = "Card: 6222021234567890123";
        let result = sanitize_log(input);
        assert!(!result.contains("6222021234567890123"));
        assert!(result.contains("[BANKCARD-REDACTED]"));
    }
    
    #[test]
    fn test_sanitize_multiple() {
        let input = "Phone: 13812345678, ID: 110101199001011234, API: sk-abcdefghijklmnopqrstuvwxyz123456";
        let result = sanitize_log(input);
        assert!(!result.contains("13812345678"));
        assert!(!result.contains("110101199001011234"));
        assert!(!result.contains("sk-abcdefghijklmnopqrstuvwxyz123456"));
        assert!(result.contains("[PHONE-REDACTED]"));
        assert!(result.contains("[IDCARD-REDACTED]"));
        assert!(result.contains("[APIKEY-REDACTED]"));
    }
    
    #[test]
    fn test_sanitize_no_match() {
        let input = "No sensitive data here";
        let result = sanitize_log(input);
        assert_eq!(result, input);
    }
}