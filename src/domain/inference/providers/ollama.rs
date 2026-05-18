//! Ollama Provider — `POST http://localhost:11434/api/chat`

use crate::domain::inference::shared::*;
use crate::domain::inference::traits::*;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub struct OllamaProvider {
    client: reqwest::Client,
    endpoint: String,
}

impl OllamaProvider {
    pub fn new(endpoint: &str) -> Self {
        Self { client: build_client(120), endpoint: endpoint.trim_end_matches('/').to_string() }
    }
}

#[derive(Serialize)]
struct ChatReq {
    model: String,
    messages: Vec<Msg>,
    stream: bool,
}

#[derive(Serialize, Clone)]
struct Msg { role: String, content: String }

#[derive(Deserialize)]
struct ChatResp {
    message: MsgResp,
}

#[derive(Deserialize)]
struct MsgResp { content: String }

#[async_trait]
impl Provider for OllamaProvider {
    fn name(&self) -> &str { "ollama" }
    fn capabilities(&self) -> ProviderCapabilities { ProviderCapabilities { native_tool_calling: false, vision: true } }

    async fn chat_with_system(&self, system: Option<&str>, message: &str, model: &str, temperature: f64) -> Result<String, ProviderError> {
        let mut msgs = Vec::new();
        if let Some(s) = system { msgs.push(Msg { role: "system".into(), content: s.into() }); }
        msgs.push(Msg { role: "user".into(), content: message.into() });
        self.send(&msgs, model).await
    }

    async fn chat_with_history(&self, messages: &[ChatMessage], model: &str, _temperature: f64) -> Result<String, ProviderError> {
        let msgs: Vec<Msg> = messages.iter().map(|m| Msg { role: m.role.clone(), content: m.content.clone() }).collect();
        self.send(&msgs, model).await
    }

    async fn chat(&self, request: ChatRequest, model: &str, _temperature: f64) -> Result<ChatResponse, ProviderError> {
        let text = self.chat_with_history(&request.messages, model, 0.7).await?;
        Ok(ChatResponse { text: Some(text), tool_calls: vec![], usage: None })
    }

    fn supports_streaming(&self) -> bool { true }

    async fn stream_chat(&self, request: ChatRequest, model: &str, _temperature: f64) -> Result<tokio::sync::mpsc::Receiver<String>, ProviderError> {
        let (tx, rx) = tokio::sync::mpsc::channel(64);
        let msgs: Vec<Msg> = request.messages.iter().map(|m| Msg { role: m.role.clone(), content: m.content.clone() }).collect();
        let client = self.client.clone();
        let url = format!("{}/api/chat", self.endpoint);
        let m = model.to_string();
        tokio::spawn(async move {
            let body = ChatReq { model: m, messages: msgs, stream: true };
            if let Ok(resp) = client.post(&url).json(&body).send().await {
                use futures_util::StreamExt;
                let mut stream = resp.bytes_stream();
                while let Some(chunk) = stream.next().await {
                    if let Ok(bytes) = chunk {
                        let text = String::from_utf8_lossy(&bytes);
                        for line in text.lines() {
                            if let Ok(part) = serde_json::from_str::<ChatResp>(line) {
                                let _ = tx.send(part.message.content).await;
                            }
                        }
                    }
                }
            }
        });
        Ok(rx)
    }
}

impl OllamaProvider {
    async fn send(&self, messages: &[Msg], model: &str) -> Result<String, ProviderError> {
        let body = ChatReq { model: model.into(), messages: messages.to_vec(), stream: false };
        let resp = self.client.post(&format!("{}/api/chat", self.endpoint))
            .json(&body).send().await
            .map_err(|e| ProviderError { code: -1, message: e.to_string() })?;
        let cr: ChatResp = resp.json().await.map_err(|e| ProviderError { code: -2, message: e.to_string() })?;
        Ok(cr.message.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::{Mock, MockServer, ResponseTemplate};
    use wiremock::matchers::{method, path};

    #[tokio::test]
    async fn test_ollama_chat() {
        let mock = MockServer::start().await;
        Mock::given(method("POST")).and(path("/api/chat"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"message":{"content":"hello from ollama"}}"#))
            .mount(&mock).await;

        let p = OllamaProvider { client: reqwest::Client::new(), endpoint: mock.uri() };
        let r = p.chat_with_system(None, "hi", "gemma3:4b", 0.7).await.unwrap();
        assert!(r.contains("ollama"));
    }
}
