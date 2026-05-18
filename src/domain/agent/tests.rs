//! Agent 运行时测试。

#[cfg(test)]
mod tests {
    use crate::domain::agent::session::SessionAgent;
    use crate::domain::agent::traits::*;
    use crate::domain::agent::triage::*;
    use crate::domain::agent::queue::SessionQueue;
    use crate::domain::agent::types::*;
    use crate::domain::inference::traits::ProviderError;
    use async_trait::async_trait;
    use serde_json::json;

    // ── Mock 工具 ──────────────────────────────────────────────────────

    struct EchoTool;
    #[async_trait]
    impl Tool for EchoTool {
        fn name(&self) -> &str { "echo" }
        fn description(&self) -> &str { "echoes" }
        fn parameters_schema(&self) -> serde_json::Value { json!({}) }
        async fn execute(&self, args: serde_json::Value) -> ToolResult {
            ToolResult { output: args.to_string(), is_error: false }
        }
    }

    struct CountingTool {
        count: std::sync::Arc<std::sync::Mutex<u32>>,
    }
    impl CountingTool {
        fn new() -> (Self, std::sync::Arc<std::sync::Mutex<u32>>) {
            let count = std::sync::Arc::new(std::sync::Mutex::new(0));
            (Self { count: count.clone() }, count)
        }
    }
    #[async_trait]
    impl Tool for CountingTool {
        fn name(&self) -> &str { "counter" }
        fn description(&self) -> &str { "counts" }
        fn parameters_schema(&self) -> serde_json::Value { json!({}) }
        async fn execute(&self, _args: serde_json::Value) -> ToolResult {
            let mut c = self.count.lock().unwrap();
            *c += 1;
            ToolResult { output: format!("count: {}", *c), is_error: false }
        }
    }

    struct FailingTool;
    #[async_trait]
    impl Tool for FailingTool {
        fn name(&self) -> &str { "fail" }
        fn description(&self) -> &str { "always fails" }
        fn parameters_schema(&self) -> serde_json::Value { json!({}) }
        async fn execute(&self, _args: serde_json::Value) -> ToolResult {
            ToolResult { output: "tool error".into(), is_error: true }
        }
    }

    // ── Mock Provider ──────────────────────────────────────────────────

    struct ScriptedProvider {
        responses: std::sync::Mutex<Vec<String>>,
    }
    impl ScriptedProvider {
        fn new(responses: Vec<&str>) -> Self {
            Self { responses: std::sync::Mutex::new(responses.into_iter().map(String::from).collect()) }
        }
    }
    #[async_trait]
    impl ProviderRef for ScriptedProvider {
        fn name(&self) -> &str { "scripted" }
        async fn chat(&self, _msgs: &[ChatMsg], _tools: &[ToolSpec], _model: &str, _temp: f64) -> Result<String, ProviderError> {
            let mut r = self.responses.lock().unwrap();
            if r.is_empty() {
                return Ok("Hello world".into());
            }
            Ok(r.remove(0))
        }
    }

    // ── 测试：文本回复 ──────────────────────────────────────────────────

    #[tokio::test]
    async fn test_turn_returns_text() {
        let mut agent = SessionAgent::build(
            AgentBuilder::new()
                .provider(Box::new(ScriptedProvider::new(vec![])))
                .tool(Box::new(EchoTool))
        ).unwrap();
        let r = agent.turn("hi").await.unwrap();
        assert_eq!(r, "Hello world");
    }

    // ── 测试：工具调用 ──────────────────────────────────────────────────

    #[tokio::test]
    async fn test_turn_executes_tool() {
        let mut agent = SessionAgent::build(
            AgentBuilder::new()
                .provider(Box::new(ScriptedProvider::new(vec![
                    r#"Let me check <invoke>{"name":"echo","arguments":{"msg":"test"}}</invoke>"#,
                    "Tool completed",
                ])))
                .tool(Box::new(EchoTool))
        ).unwrap();
        let r = agent.turn("run echo").await.unwrap();
        assert_eq!(r, "Tool completed");
    }

    // ── 测试：多步工具链 ────────────────────────────────────────────────

    #[tokio::test]
    async fn test_multi_step_tool_chain() {
        let (ct, count) = CountingTool::new();
        let responses = vec![
            r#"<invoke>{"name":"counter"}</invoke>"#,
            r#"<invoke>{"name":"counter"}</invoke>"#,
            r#"<invoke>{"name":"counter"}</invoke>"#,
            "Done after 3 calls",
        ];
        let responses: Vec<&str> = responses.into_iter().collect();
        let mut agent = SessionAgent::build(
            AgentBuilder::new()
                .provider(Box::new(ScriptedProvider::new(responses)))
                .tool(Box::new(ct))
        ).unwrap();
        let r = agent.turn("count 3 times").await.unwrap();
        assert_eq!(r, "Done after 3 calls");
        assert_eq!(*count.lock().unwrap(), 3);
    }

    // ── 测试：历史增长 ──────────────────────────────────────────────────

    #[tokio::test]
    async fn test_history_grows() {
        let mut agent = SessionAgent::build(
            AgentBuilder::new()
                .provider(Box::new(ScriptedProvider::new(vec![])))
        ).unwrap();
        let _ = agent.turn("msg1").await.unwrap();
        let len1 = agent.history().len();
        let _ = agent.turn("msg2").await.unwrap();
        let len2 = agent.history().len();
        assert!(len2 > len1);
    }

    // ── 测试：Triage ────────────────────────────────────────────────────

    #[tokio::test]
    async fn test_triage_keyword_match() {
        let agents = crate::domain::agent::builtins::load_builtins();
        let engine = TriageEngine::new(agents);
        let d = engine.route(&TriageEnvelope {
            message: "please remember this fact".into(),
            context: json!({}),
        }).await;
        assert_eq!(d.target_agent, "archivist");
    }

    #[tokio::test]
    async fn test_triage_default_to_orchestrator() {
        let agents = crate::domain::agent::builtins::load_builtins();
        let engine = TriageEngine::new(agents);
        let d = engine.route(&TriageEnvelope {
            message: "some random query".into(),
            context: json!({}),
        }).await;
        assert_eq!(d.target_agent, "orchestrator");
    }

    // ── 测试：SessionQueue ──────────────────────────────────────────────

    #[tokio::test]
    async fn test_session_queue_serializes_same_session() {
        let q = SessionQueue::new();
        let a = q.acquire("s1").await;
        let b = q.acquire("s1").await;
        assert!(b > a);
    }

    #[tokio::test]
    async fn test_session_queue_parallel_different() {
        let q = SessionQueue::new();
        let a = q.acquire("s1").await;
        let b = q.acquire("s2").await;
        assert_eq!(a, 1);
        assert_eq!(b, 1);
    }
}
