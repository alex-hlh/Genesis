//! RouterProvider — 包装多个 Provider，按 hint/tier 解析路由。

use crate::domain::inference::policy::tier_to_hint;
use crate::domain::inference::traits::*;
use async_trait::async_trait;
use std::collections::HashMap;

/// 路由条目。
#[derive(Debug, Clone)]
pub struct Route {
    pub provider_name: String,
    pub model: String,
}

/// 多 Provider 路由器。
pub struct RouterProvider {
    /// hint → (provider_index, actual_model)
    routes: HashMap<String, (usize, String)>,
    /// (name, provider)
    providers: Vec<(String, Box<dyn Provider>)>,
    default_index: usize,
    default_model: String,
}

impl RouterProvider {
    pub fn new(
        providers: Vec<(String, Box<dyn Provider>)>,
        routes: Vec<(String, Route)>,
        default_model: String,
    ) -> Self {
        let name_to_index: HashMap<&str, usize> = providers
            .iter().enumerate().map(|(i, (n, _))| (n.as_str(), i)).collect();
        let mut resolved = HashMap::new();
        for (hint, route) in routes {
            if let Some(&idx) = name_to_index.get(route.provider_name.as_str()) {
                resolved.insert(hint, (idx, route.model));
            } else {
                log::warn!("[router] route {hint}: unknown provider {}", route.provider_name);
            }
        }
        Self { routes: resolved, providers, default_index: 0, default_model }
    }

    /// 解析模型名 → (provider_index, actual_model)。
    ///
    /// 1. `hint:*` 前缀查找路由表
    /// 2. tier 名称（`reasoning-v1`）→ hint → 路由表
    /// 3. 透传：默认 provider + 原模型名
    pub fn resolve(&self, model: &str) -> (usize, String) {
        // 1. hint 前缀
        if let Some(hint) = model.strip_prefix("hint:") {
            if let Some(&(idx, ref m)) = self.routes.get(hint) {
                log::info!("[router] hint:{hint} → model={m} (idx={idx})");
                return (idx, m.clone());
            }
            log::warn!("[router] unknown hint:{hint}, fallback to default");
        }
        // 2. tier → hint
        if let Some(hint) = tier_to_hint(model) {
            if let Some(&(idx, ref m)) = self.routes.get(hint) {
                log::info!("[router] tier {model} → hint:{hint} → model={m}");
                return (idx, m.clone());
            }
        }
        // 3. 透传
        log::info!("[router] passthrough model={model} (default)");
        (self.default_index, model.to_string())
    }
}

#[async_trait]
impl Provider for RouterProvider {
    fn name(&self) -> &str { "router" }

    fn capabilities(&self) -> ProviderCapabilities {
        self.providers.get(self.default_index)
            .map(|(_, p)| p.capabilities()).unwrap_or_default()
    }

    async fn chat_with_system(&self, system_prompt: Option<&str>, message: &str, model: &str, temperature: f64) -> Result<String, ProviderError> {
        let (idx, m) = self.resolve(model);
        self.providers[idx].1.chat_with_system(system_prompt, message, &m, temperature).await
    }

    async fn chat_with_history(&self, messages: &[ChatMessage], model: &str, temperature: f64) -> Result<String, ProviderError> {
        let (idx, m) = self.resolve(model);
        self.providers[idx].1.chat_with_history(messages, &m, temperature).await
    }

    async fn chat(&self, request: ChatRequest, model: &str, temperature: f64) -> Result<ChatResponse, ProviderError> {
        let (idx, m) = self.resolve(model);
        self.providers[idx].1.chat(request, &m, temperature).await
    }

    async fn chat_with_tools(&self, messages: &[ChatMessage], tools: &[ToolSpec], model: &str, temperature: f64) -> Result<ChatResponse, ProviderError> {
        let (idx, m) = self.resolve(model);
        self.providers[idx].1.chat_with_tools(messages, tools, &m, temperature).await
    }

    async fn stream_chat(&self, request: ChatRequest, model: &str, temperature: f64) -> Result<tokio::sync::mpsc::Receiver<String>, ProviderError> {
        let (idx, m) = self.resolve(model);
        self.providers[idx].1.stream_chat(request, &m, temperature).await
    }

    async fn warmup(&self) -> Result<(), ProviderError> {
        for (name, p) in &self.providers {
            if let Err(e) = p.warmup().await {
                log::warn!("[router] warmup {name} failed: {e}");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::inference::traits::*;
    use async_trait::async_trait;

    struct MockProvider { name: String }
    impl MockProvider { fn new(n: &str) -> Self { Self { name: n.into() } } }
    #[async_trait]
    impl Provider for MockProvider {
        fn name(&self) -> &str { &self.name }
        async fn chat_with_system(&self, _s: Option<&str>, msg: &str, _m: &str, _t: f64) -> Result<String, ProviderError> { Ok(format!("mock {}: {msg}", self.name)) }
        async fn chat_with_history(&self, msgs: &[ChatMessage], _m: &str, _t: f64) -> Result<String, ProviderError> { Ok(format!("mock {}: {} msgs", self.name, msgs.len())) }
        async fn chat(&self, req: ChatRequest, _m: &str, _t: f64) -> Result<ChatResponse, ProviderError> { Ok(ChatResponse::text(format!("mock {}: {} msgs", self.name, req.messages.len()))) }
    }

    #[test]
    fn test_resolve_hint_routes_to_correct_provider() {
        let dp = MockProvider::new("deepseek");
        let qp = MockProvider::new("qwen");
        let providers = vec![("deepseek".into(), Box::new(dp) as Box<dyn Provider>),
                             ("qwen".into(), Box::new(qp))];
        let routes = vec![
            ("reasoning".into(), Route { provider_name: "deepseek".into(), model: "deepseek-chat".into() }),
            ("fast".into(), Route { provider_name: "qwen".into(), model: "qwen-turbo".into() }),
        ];
        let router = RouterProvider::new(providers, routes, "deepseek-chat".into());

        let (idx, m) = router.resolve("hint:reasoning");
        assert_eq!(m, "deepseek-chat");
        assert_eq!(idx, 0);

        let (idx, m) = router.resolve("hint:fast");
        assert_eq!(m, "qwen-turbo");
        assert_eq!(idx, 1);
    }

    #[test]
    fn test_resolve_unknown_hint_falls_back() {
        let dp = MockProvider::new("deepseek");
        let router = RouterProvider::new(
            vec![("deepseek".into(), Box::new(dp))],
            vec![],
            "default-model".into(),
        );
        let (idx, m) = router.resolve("hint:nonexistent");
        assert_eq!(idx, 0);
        assert_eq!(m, "hint:nonexistent");
    }

    #[test]
    fn test_resolve_tier_maps_to_hint() {
        let dp = MockProvider::new("deepseek");
        let providers = vec![("deepseek".into(), Box::new(dp) as Box<dyn Provider>)];
        let routes = vec![("reasoning".into(), Route { provider_name: "deepseek".into(), model: "deepseek-reasoner".into() })];
        let router = RouterProvider::new(providers, routes, "default".into());

        let (_, m) = router.resolve("reasoning-v1");
        assert_eq!(m, "deepseek-reasoner");
    }

    #[test]
    fn test_passthrough_unknown_model() {
        let dp = MockProvider::new("deepseek");
        let router = RouterProvider::new(
            vec![("deepseek".into(), Box::new(dp))],
            vec![],
            "default".into(),
        );
        let (idx, m) = router.resolve("gpt-4o");
        assert_eq!(idx, 0);
        assert_eq!(m, "gpt-4o");
    }
}
