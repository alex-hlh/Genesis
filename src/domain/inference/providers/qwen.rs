//! 通义千问 Provider — `POST https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions`

use crate::domain::inference::shared::*;
use crate::domain::inference::traits::*;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub struct QwenProvider {
    client: reqwest::Client,
    api_key: String,
}

impl QwenProvider {
    pub fn new(api_key: &str) -> Self {
        Self { client: build_client(60), api_key: api_key.to_string() }
    }
}

#[derive(Serialize)]
struct Req { model: String, messages: Vec<Msg>, stream: bool, temperature: f64 }
#[derive(Serialize, Clone)]
struct Msg { role: String, content: String }
#[derive(Deserialize)]
struct Resp { choices: Vec<Choice> }
#[derive(Deserialize)]
struct Choice { message: MsgResp }
#[derive(Deserialize)]
struct MsgResp { content: String }

#[async_trait]
impl Provider for QwenProvider {
    fn name(&self) -> &str { "qwen" }
    fn capabilities(&self) -> ProviderCapabilities { ProviderCapabilities { native_tool_calling: false, vision: true } }

    async fn chat_with_system(&self, system: Option<&str>, message: &str, model: &str, temperature: f64) -> Result<String, ProviderError> {
        let mut msgs = Vec::new();
        if let Some(s) = system { msgs.push(Msg { role: "system".into(), content: s.into() }); }
        msgs.push(Msg { role: "user".into(), content: message.into() });
        self.send(&msgs, model, temperature).await
    }

    async fn chat_with_history(&self, messages: &[ChatMessage], model: &str, temperature: f64) -> Result<String, ProviderError> {
        let msgs: Vec<Msg> = messages.iter().map(|m| Msg { role: m.role.clone(), content: m.content.clone() }).collect();
        self.send(&msgs, model, temperature).await
    }

    async fn chat(&self, request: ChatRequest, model: &str, temperature: f64) -> Result<ChatResponse, ProviderError> {
        let text = self.chat_with_history(&request.messages, model, temperature).await?;
        Ok(ChatResponse { text: Some(text), tool_calls: vec![], usage: None })
    }
}

impl QwenProvider {
    async fn send(&self, messages: &[Msg], model: &str, temperature: f64) -> Result<String, ProviderError> {
        let body = Req { model: model.into(), messages: messages.to_vec(), stream: false, temperature };
        let resp = self.client.post("https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body).send().await
            .map_err(|e| ProviderError { code: -1, message: e.to_string() })?;
        let r: Resp = resp.json().await.map_err(|e| ProviderError { code: -2, message: e.to_string() })?;
        Ok(r.choices.into_iter().next().map(|c| c.message.content).unwrap_or_default())
    }
}
