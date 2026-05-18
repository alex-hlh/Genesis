#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_api_key_config_enabled() {
        let config = ApiKeyConfig::new(Some("test-key".to_string()));
        assert!(config.is_enabled());
        
        let config = ApiKeyConfig::new(None);
        assert!(!config.is_enabled());
        
        let config = ApiKeyConfig::new(Some("".to_string()));
        assert!(!config.is_enabled());
        
        let config = ApiKeyConfig::new(Some("  ".to_string()));
        assert!(config.is_enabled()); // 空格不应该被trim
    }
    
    #[test]
    fn test_auth_error_response() {
        let response = auth_error_response("Test error");
        let error = response.0.get("error").unwrap();
        assert_eq!(error.get("code").unwrap(), -32001);
        assert_eq!(error.get("message").unwrap(), "Test error");
        assert!(response.0.get("id").is_some());
    }
    
    #[test]
    fn test_auth_error_response_format() {
        let response = auth_error_response("Authentication failed");
        let json = response.0;
        
        // 验证JSON-RPC格式
        assert_eq!(json.get("jsonrpc").unwrap().as_str().unwrap(), "2.0");
        assert!(json.get("error").is_some());
        assert!(json.get("id").is_some());
        
        // 验证错误对象
        let error = json.get("error").unwrap();
        assert!(error.get("code").is_some());
        assert!(error.get("message").is_some());
    }
}