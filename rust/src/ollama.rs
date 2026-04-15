use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const DEFAULT_OLLAMA_HOST: &str = "http://127.0.0.1:11434";

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<OllamaOptions>,
}

#[derive(Serialize)]
struct OllamaOptions {
    temperature: f32,
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: OllamaMessage,
}

#[derive(Deserialize)]
struct OllamaMessage {
    content: String,
}

pub async fn chat(
    host: &str,
    model: &str,
    user_content: &str,
    temperature: Option<f32>,
) -> Result<String> {
    let url = format!("{}/api/chat", host.trim_end_matches('/'));
    let options = temperature.map(|t| OllamaOptions { temperature: t });
    let body = ChatRequest {
        model,
        messages: vec![Message {
            role: "user",
            content: user_content,
        }],
        stream: false,
        options,
    };

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .with_context(|| format!("failed to reach Ollama at {}", host))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("Ollama error {}: {}", status, text);
    }

    let parsed: ChatResponse = resp.json().await.context("invalid Ollama response")?;
    Ok(parsed.message.content)
}
