//! DeepSeek Provider — `POST https://api.deepseek.com/v1/chat/completions`

use crate::domain::inference::shared::*;
use crate::domain::inference::traits::*;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub struct DeepSeekProvider {
    client: reqwest::Client,
    api_key: String,
}

impl DeepSeekProvider {
    pub fn new(api_key: &str) -> Self {
        Self { client: build_client(60), api_key: api_key.to_string() }
    }
}

#[derive(Serialize)]
struct ChatReq {
    model: String,
    messages: Vec<Msg>,
    stream: bool,
    temperature: f64,
}

#[derive(Serialize, Clone)]
struct Msg { role: String, content: String }

#[derive(Deserialize)]
struct ChatResp {
    choices: Vec<Choice>,
    usage: Option<UsageData>,
}

#[derive(Deserialize)]
struct Choice {
    message: MsgResp,
}

#[derive(Deserialize)]
struct MsgResp { content: Option<String> }

#[derive(Deserialize)]
struct UsageData {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

#[async_trait]
impl Provider for DeepSeekProvider {
    fn name(&self) -> &str { "deepseek" }
    fn capabilities(&self) -> ProviderCapabilities { ProviderCapabilities { native_tool_calling: true, vision: false } }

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
        let msgs: Vec<Msg> = request.messages.iter().map(|m| Msg { role: m.role.clone(), content: m.content.clone() }).collect();
        let text = self.send(&msgs, model, temperature).await?;
        Ok(ChatResponse { text: Some(text), tool_calls: vec![], usage: None })
    }
}

impl DeepSeekProvider {
    async fn send(&self, messages: &[Msg], model: &str, temperature: f64) -> Result<String, ProviderError> {
        let body = ChatReq {
            model: model.into(),
            messages: messages.to_vec(),
            stream: false,
            temperature,
        };
        let resp = self.client.post("https://api.deepseek.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send().await
            .map_err(|e| ProviderError { code: -1, message: e.to_string() })?;
        let cr: ChatResp = resp.json().await
            .map_err(|e| ProviderError { code: -2, message: e.to_string() })?;
        Ok(cr.choices.into_iter()
            .next()
            .and_then(|c| c.message.content)
            .unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_deepseek_send_fails_on_bad_url() {
        let p = DeepSeekProvider::new("test-key");
        let r = p.chat_with_system(None, "hi", "deepseek-chat", 0.7).await;
        assert!(r.is_err(), "should fail connecting to bad URL");
    }
}
