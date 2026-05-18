use axum::http::{HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::extract::{Request, State};
use axum::response::Response;
use tracing::{info, warn};

/// API Key 认证配置
#[derive(Debug, Clone)]
pub struct ApiKeyConfig {
    pub api_key: Option<String>,
}

impl ApiKeyConfig {
    pub fn new(api_key: Option<String>) -> Self {
        Self { api_key }
    }
    
    /// 检查是否启用了认证
    pub fn is_enabled(&self) -> bool {
        self.api_key.as_ref().map_or(false, |key| !key.is_empty())
    }
}

/// 认证中间件
pub async fn auth_middleware(
    State(config): State<ApiKeyConfig>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // 如果未启用认证，直接放行
    if !config.is_enabled() {
        return Ok(next.run(req).await);
    }
    
    // 获取请求头中的Authorization
    let headers = req.headers();
    let auth_header = headers.get("Authorization")
        .and_then(|value| value.to_str().ok());
    
    match auth_header {
        Some(auth) if auth.starts_with("Bearer ") => {
            let token = &auth[7..]; // 移除 "Bearer " 前缀
            if let Some(expected_key) = &config.api_key {
                if token == expected_key {
                    info!("[auth] Authentication successful");
                    Ok(next.run(req).await)
                } else {
                    warn!("[auth] Invalid API key provided");
                    Err(StatusCode::UNAUTHORIZED)
                }
            } else {
                warn!("[auth] API key not configured");
                Err(StatusCode::UNAUTHORIZED)
            }
        }
        Some(_) => {
            warn!("[auth] Invalid Authorization header format");
            Err(StatusCode::UNAUTHORIZED)
        }
        None => {
            warn!("[auth] Missing Authorization header");
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

/// 创建认证错误响应
pub fn auth_error_response(message: &str) -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "jsonrpc": "2.0",
        "error": {
            "code": -32001,
            "message": message
        },
        "id": null
    }))
}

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
    }
    
    #[test]
    fn test_auth_error_response() {
        let response = auth_error_response("Test error");
        let error = response.0.get("error").unwrap();
        assert_eq!(error.get("code").unwrap(), -32001);
        assert_eq!(error.get("message").unwrap(), "Test error");
    }
}