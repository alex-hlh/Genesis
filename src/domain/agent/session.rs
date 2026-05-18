//! SessionAgent — Agent 会话的主循环。

use crate::domain::agent::traits::*;
use crate::domain::agent::types::*;
use std::time::Instant;

/// Agent 会话实例。
pub struct SessionAgent {
    pub provider: Box<dyn ProviderRef>,
    pub tools: Vec<Box<dyn Tool>>,
    pub dispatcher: Box<dyn ToolDispatcher>,
    pub config: AgentConfig,
    pub history: Vec<ConversationMessage>,
    pub system_prompt: String,
    pub hooks: Vec<Box<dyn PostTurnHook>>,
}

impl SessionAgent {
    /// 从构建器创建 Agent。
    pub fn build(builder: AgentBuilder) -> Result<Self, String> {
        let provider = builder.provider.ok_or("provider required")?;
        let config = builder.config.unwrap_or_default();
        let system_prompt = builder.definition.as_ref()
            .map(|d| d.prompt.clone())
            .or(builder.system_prompt)
            .unwrap_or_else(|| "You are a helpful AI assistant.".into());
        let dispatcher: Box<dyn ToolDispatcher> = Box::new(NativeDispatcher);
        Ok(Self {
            provider,
            tools: builder.tools,
            dispatcher,
            config,
            history: Vec::new(),
            system_prompt,
            hooks: Vec::new(),
        })
    }

    /// 添加后置钩子。
    pub fn add_hook(&mut self, hook: Box<dyn PostTurnHook>) {
        self.hooks.push(hook);
    }

    /// 执行一个 turn（主循环）。
    ///
    /// 1. 首次 turn 注入系统提示词
    /// 2. 用户消息入历史
    /// 3. 工具循环：调用 LLM → 执行工具 → 结果回注 → 直到无工具调用或达上限
    /// 4. 后置钩子
    pub async fn turn(&mut self, user_message: &str) -> Result<String, String> {
        let start = Instant::now();

        // 1. 首次：系统提示词
        if self.history.is_empty() {
            self.history.push(ConversationMessage::Chat(ChatMsg::system(&self.system_prompt)));
        }

        // 2. 用户消息
        self.history.push(ConversationMessage::Chat(ChatMsg::user(user_message)));

        // 3. 工具循环
        let mut iterations = 0u32;
        let tool_specs: Vec<ToolSpec> = self.tools.iter().map(|t| t.spec()).collect();
        let mut tool_call_summary: Vec<ToolCallContext> = Vec::new();

        loop {
            if iterations >= self.config.max_tool_iterations {
                return Err(format!("max tool iterations ({}) reached", self.config.max_tool_iterations));
            }
            iterations += 1;

            // 3a. 调用 LLM
            let msgs: Vec<ChatMsg> = self.history.iter().filter_map(|m| match m {
                ConversationMessage::Chat(c) => Some(c.clone()),
                _ => None,
            }).collect();

            let response = self.provider.chat(&msgs, &tool_specs, &self.config.model, self.config.temperature).await
                .map_err(|e| format!("LLM error: {e}"))?;

            // 3b. 检查是否有工具调用（从文本中解析 <invoke> 标签）
            if let Some(tc) = self.parse_tool_call(&response) {
                // 记录工具调用
                self.history.push(ConversationMessage::AssistantToolCalls {
                    text: Some(response.clone()),
                    tool_calls: vec![ToolCallInfo { id: tc.id.clone(), name: tc.name.clone(), arguments: tc.arguments.clone() }],
                });

                // 执行工具
                let tool_start = Instant::now();
                let args: serde_json::Value = serde_json::from_str(&tc.arguments).unwrap_or(serde_json::Value::Null);
                let result = self.execute_tool(&tc.name, args).await;
                let duration = tool_start.elapsed().as_millis() as u64;

                tool_call_summary.push(ToolCallContext {
                    name: tc.name.clone(),
                    success: !result.is_error,
                    duration_ms: duration,
                    output_summary: result.output.chars().take(200).collect(),
                });

                self.history.push(ConversationMessage::ToolResults(vec![
                    ToolResultInfo { tool_call_id: tc.id, content: result.output, is_error: result.is_error }
                ]));
                continue;
            }

            // 3c. 无工具调用 → 最终回复
            let final_text = response.trim().to_string();
            self.history.push(ConversationMessage::Chat(ChatMsg::assistant(&final_text)));

            // 4. 后置钩子
            let ctx = TurnContext {
                session_id: None,
                user_message: user_message.into(),
                assistant_response: final_text.clone(),
                tool_calls: tool_call_summary,
                turn_duration_ms: start.elapsed().as_millis() as u64,
                iteration_count: iterations,
            };
            for hook in &self.hooks {
                hook.on_turn_complete(&ctx).await;
            }

            return Ok(final_text);
        }
    }

    /// 返回历史消息。
    pub fn history(&self) -> &[ConversationMessage] { &self.history }

    /// 清空历史（保留系统提示词缓存）。
    pub fn clear_history(&mut self) { self.history.clear(); }

    /// 解析 LLM 响应中的工具调用（<invoke>{json}</invoke> 或 markdown 代码块）。
    fn parse_tool_call(&self, response: &str) -> Option<ToolCallInfo> {
        // 格式 1: <invoke>{"name":"xxx","arguments":{...}}</invoke>
        if let Some(start) = response.find("<invoke>") {
            let rest = &response[start + 8..];
            if let Some(end) = rest.find("</invoke>") {
                let json_str = &rest[..end];
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(json_str) {
                    let name = v.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
                    let args = v.get("arguments").map(|a| a.to_string()).unwrap_or_else(|| "{}".into());
                    return Some(ToolCallInfo { id: uuid::Uuid::new_v4().to_string(), name, arguments: args });
                }
            }
        }
        None
    }

    /// 执行工具。
    async fn execute_tool(&self, name: &str, args: serde_json::Value) -> ToolResult {
        if let Some(tool) = self.tools.iter().find(|t| t.name() == name) {
            tool.execute(args).await
        } else {
            // 尝试调度器
            match self.dispatcher.dispatch(name, args).await {
                Ok(output) => ToolResult { output, is_error: false },
                Err(e) => ToolResult { output: format!("Unknown tool: {name} — {e}"), is_error: true },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use crate::domain::inference::traits::ProviderError;
    use serde_json::json;

    struct EchoTool;
    #[async_trait]
    impl Tool for EchoTool {
        fn name(&self) -> &str { "echo" }
        fn description(&self) -> &str { "echoes input" }
        fn parameters_schema(&self) -> serde_json::Value { json!({}) }
        async fn execute(&self, args: serde_json::Value) -> ToolResult {
            ToolResult { output: args.to_string(), is_error: false }
        }
    }

    struct MockProvider;
    #[async_trait]
    impl ProviderRef for MockProvider {
        fn name(&self) -> &str { "mock" }
        async fn chat(&self, _msgs: &[ChatMsg], _tools: &[ToolSpec], _model: &str, _temp: f64) -> Result<String, ProviderError> {
            Ok("Hello world".into())
        }
    }

    #[tokio::test]
    async fn test_turn_returns_text() {
        let builder = AgentBuilder::new()
            .provider(Box::new(MockProvider))
            .tool(Box::new(EchoTool));
        let mut agent = SessionAgent::build(builder).unwrap();
        let r = agent.turn("hi").await.unwrap();
        assert_eq!(r, "Hello world");
    }

    #[tokio::test]
    async fn test_turn_multi_step_history_grows() {
        let builder = AgentBuilder::new()
            .provider(Box::new(MockProvider))
            .tool(Box::new(EchoTool));
        let mut agent = SessionAgent::build(builder).unwrap();
        let _ = agent.turn("msg1").await.unwrap();
        let len1 = agent.history().len();
        let _ = agent.turn("msg2").await.unwrap();
        let len2 = agent.history().len();
        assert!(len2 > len1, "history should grow");
    }

    #[tokio::test]
    async fn test_clear_history() {
        let builder = AgentBuilder::new()
            .provider(Box::new(MockProvider))
            .tool(Box::new(EchoTool));
        let mut agent = SessionAgent::build(builder).unwrap();
        let _ = agent.turn("hi").await.unwrap();
        assert!(!agent.history().is_empty());
        agent.clear_history();
        assert!(agent.history().is_empty());
    }

    #[tokio::test]
    async fn test_tool_invoke_parsing() {
        let builder = AgentBuilder::new()
            .provider(Box::new(MockProvider))
            .tool(Box::new(EchoTool));
        let agent = SessionAgent::build(builder).unwrap();
        let tc = agent.parse_tool_call(r#"Some text <invoke>{"name":"echo","arguments":{"msg":"hello"}}</invoke> more"#);
        assert!(tc.is_some());
        assert_eq!(tc.unwrap().name, "echo");
    }
}
