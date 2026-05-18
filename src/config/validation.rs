use anyhow::{Result, Context};
use tracing::warn;

/// 配置验证器
pub struct ConfigValidator;

impl ConfigValidator {
    /// 验证服务器配置
    pub fn validate_server(port: u16) -> Result<()> {
        if port < 1024 || port > 65535 {
            anyhow::bail!("Invalid port number: {}. Must be between 1024 and 65535", port);
        }
        Ok(())
    }
    
    /// 验证工作空间路径
    pub fn validate_workspace(workspace: &str) -> Result<()> {
        if workspace.is_empty() {
            anyhow::bail!("Workspace path cannot be empty");
        }
        
        // 检查路径是否包含非法字符
        let invalid_chars = ['<', '>', ':', '"', '|', '?', '*'];
        for (i, c) in workspace.chars().enumerate() {
            if invalid_chars.contains(&c) {
                anyhow::bail!(
                    "Invalid character '{}' at position {} in workspace path",
                    c, i
                );
            }
        }
        
        Ok(())
    }
    
    /// 验证连接器配置
    pub fn validate_connector(name: &str, enabled: bool, has_token: bool, has_api_key: bool) -> Result<()> {
        if enabled && !has_token && !has_api_key {
            warn!(
                "[config] Connector '{}' is enabled but has no credentials (access_token or api_key)",
                name
            );
            // 这只是一个警告，不是错误，因为连接器可能使用其他认证方式
        }
        Ok(())
    }
    
    /// 验证调度器配置
    pub fn validate_scheduler(autofetch_interval: u32, subconscious_interval: u32) -> Result<()> {
        if autofetch_interval == 0 {
            anyhow::bail!("autofetch_interval_minutes cannot be 0");
        }
        
        if subconscious_interval == 0 {
            anyhow::bail!("subconscious_interval_minutes cannot be 0");
        }
        
        if autofetch_interval < 1 {
            anyhow::bail!("autofetch_interval_minutes must be at least 1 minute");
        }
        
        if subconscious_interval < 1 {
            anyhow::bail!("subconscious_interval_minutes must be at least 1 minute");
        }
        
        Ok(())
    }
    
    /// 验证推理配置
    pub fn validate_inference(default_model: &str) -> Result<()> {
        if default_model.is_empty() {
            anyhow::bail!("default_model cannot be empty");
        }
        
        // 验证模型格式
        if !default_model.contains(":") && !default_model.starts_with("hint:") {
            warn!(
                "[config] default_model '{}' doesn't follow expected format (e.g., 'hint:chat' or 'provider:model')",
                default_model
            );
        }
        
        Ok(())
    }
    
    /// 验证事件总线配置
    pub fn validate_eventbus(capacity: usize) -> Result<()> {
        if capacity == 0 {
            anyhow::bail!("eventbus capacity cannot be 0");
        }
        
        if capacity < 16 {
            warn!(
                "[config] eventbus capacity {} is very small, consider increasing",
                capacity
            );
        }
        
        if capacity > 1_000_000 {
            warn!(
                "[config] eventbus capacity {} is very large, consider decreasing",
                capacity
            );
        }
        
        Ok(())
    }
    
    /// 验证日志配置
    pub fn validate_logging(level: &str) -> Result<()> {
        let valid_levels = ["debug", "info", "warn", "error"];
        let level_part = level.split(',').next().unwrap_or("").trim();
        
        if !valid_levels.contains(&level_part) {
            anyhow::bail!(
                "Invalid log level '{}'. Valid levels: {:?}",
                level_part,
                valid_levels
            );
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_validate_server() {
        assert!(ConfigValidator::validate_server(7788).is_ok());
        assert!(ConfigValidator::validate_server(1024).is_ok());
        assert!(ConfigValidator::validate_server(65535).is_ok());
        assert!(ConfigValidator::validate_server(80).is_err());
        assert!(ConfigValidator::validate_server(0).is_err());
        assert!(ConfigValidator::validate_server(70000).is_err());
    }
    
    #[test]
    fn test_validate_workspace() {
        assert!(ConfigValidator::validate_workspace("~/.genesis").is_ok());
        assert!(ConfigValidator::validate_workspace("/home/user/genesis").is_ok());
        assert!(ConfigValidator::validate_workspace("").is_err());
        assert!(ConfigValidator::validate_workspace("path/with:colon").is_err());
    }
    
    #[test]
    fn test_validate_scheduler() {
        assert!(ConfigValidator::validate_scheduler(30, 5).is_ok());
        assert!(ConfigValidator::validate_scheduler(1, 1).is_ok());
        assert!(ConfigValidator::validate_scheduler(0, 5).is_err());
        assert!(ConfigValidator::validate_scheduler(30, 0).is_err());
    }
    
    #[test]
    fn test_validate_inference() {
        assert!(ConfigValidator::validate_inference("hint:chat").is_ok());
        assert!(ConfigValidator::validate_inference("deepseek:deepseek-chat").is_ok());
        assert!(ConfigValidator::validate_inference("").is_err());
    }
    
    #[test]
    fn test_validate_eventbus() {
        assert!(ConfigValidator::validate_eventbus(1024).is_ok());
        assert!(ConfigValidator::validate_eventbus(16).is_ok());
        assert!(ConfigValidator::validate_eventbus(0).is_err());
    }
    
    #[test]
    fn test_validate_logging() {
        assert!(ConfigValidator::validate_logging("info").is_ok());
        assert!(ConfigValidator::validate_logging("debug,genesis=debug").is_ok());
        assert!(ConfigValidator::validate_logging("invalid").is_err());
    }
}