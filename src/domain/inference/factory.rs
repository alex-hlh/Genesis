//! Provider 工厂 — 组装 Provider 链。

use crate::domain::inference::providers::{deepseek, ollama, qwen};
use crate::domain::inference::router::{Route, RouterProvider};
use crate::domain::inference::traits::Provider;

/// 配置。
pub struct ProviderConfig {
    pub deepseek_api_key: Option<String>,
    pub deepseek_enabled: bool,
    pub qwen_api_key: Option<String>,
    pub qwen_enabled: bool,
    pub ollama_enabled: bool,
    pub ollama_endpoint: String,
    pub default_model: String,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            deepseek_api_key: None,
            deepseek_enabled: true,
            qwen_api_key: None,
            qwen_enabled: true,
            ollama_enabled: true,
            ollama_endpoint: "http://localhost:11434".into(),
            default_model: "hint:chat".into(),
        }
    }
}

/// 组装 Provider 链：DeepSeek → Qwen → Ollama。
///
/// 每个 Provider 可通过 `enabled` 开关独立控制。
/// 路由表将 hint 映射到具体模型。
pub fn make_provider(cfg: &ProviderConfig) -> Box<dyn Provider> {
    let mut providers: Vec<(String, Box<dyn Provider>)> = Vec::new();
    let mut routes: Vec<(String, Route)> = Vec::new();

    // 1. DeepSeek（默认远程）
    if cfg.deepseek_enabled {
        if let Some(key) = &cfg.deepseek_api_key {
            if !key.is_empty() {
                let ds = deepseek::DeepSeekProvider::new(key);
                providers.push(("deepseek".into(), Box::new(ds)));
                routes.extend(vec![
                    ("reasoning".into(),     Route { provider_name: "deepseek".into(), model: "deepseek-reasoner".into() }),
                    ("chat".into(),          Route { provider_name: "deepseek".into(), model: "deepseek-chat".into() }),
                    ("agentic".into(),       Route { provider_name: "deepseek".into(), model: "deepseek-chat".into() }),
                    ("coding".into(),        Route { provider_name: "deepseek".into(), model: "deepseek-coder".into() }),
                    ("summarization".into(), Route { provider_name: "deepseek".into(), model: "deepseek-chat".into() }),
                ]);
            }
        }
    }

    // 2. 通义千问
    if cfg.qwen_enabled {
        if let Some(key) = &cfg.qwen_api_key {
            if !key.is_empty() {
                let qw = qwen::QwenProvider::new(key);
                providers.push(("qwen".into(), Box::new(qw)));
                routes.push(("fast".into(), Route { provider_name: "qwen".into(), model: "qwen-turbo".into() }));
            }
        }
    }

    // 3. Ollama（本地）
    if cfg.ollama_enabled {
        let ol = ollama::OllamaProvider::new(&cfg.ollama_endpoint);
        providers.push(("ollama".into(), Box::new(ol)));
        routes.push(("local".into(), Route { provider_name: "ollama".into(), model: "gemma3:4b".into() }));
    }

    // 至少需要一个 Provider
    if providers.is_empty() {
        log::warn!("[factory] no providers configured, using Ollama fallback");
        let ol = ollama::OllamaProvider::new("http://localhost:11434");
        providers.push(("ollama".into(), Box::new(ol)));
    }

    let router = RouterProvider::new(providers, routes, cfg.default_model.clone());
    Box::new(router)
}
