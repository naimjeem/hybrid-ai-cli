use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::json;

use crate::urls::{env_or, join_url};

pub async fn run_cloud_model(prompt: &str, model: &str) -> Result<String> {
    let model_name = model.to_lowercase();
    if model_name.contains("claude") {
        run_anthropic(prompt, model).await
    } else if model_name.contains("gemini") {
        run_gemini(prompt, model).await
    } else if model_name.contains("glm") {
        run_glm(prompt, model).await
    } else {
        run_openai(prompt, model).await
    }
}

async fn run_openai(prompt: &str, model: &str) -> Result<String> {
    let api_key = std::env::var("OPENAI_API_KEY")
        .context("OPENAI_API_KEY environment variable is not set.")?;

    #[derive(Deserialize)]
    struct ChatCompletion {
        choices: Vec<Choice>,
    }
    #[derive(Deserialize)]
    struct Choice {
        message: Msg,
    }
    #[derive(Deserialize)]
    struct Msg {
        content: Option<String>,
    }

    let base = env_or("OPENAI_BASE_URL", "https://api.openai.com/v1");
    let url = join_url(&base, "chat/completions");

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&json!({
            "model": model,
            "messages": [{ "role": "user", "content": prompt }]
        }))
        .send()
        .await
        .context("OpenAI request failed")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("OpenAI error {}: {}", status, text);
    }

    let body: ChatCompletion = resp.json().await.context("invalid OpenAI response")?;
    Ok(body
        .choices
        .first()
        .and_then(|c| c.message.content.clone())
        .unwrap_or_default())
}

async fn run_anthropic(prompt: &str, model: &str) -> Result<String> {
    let api_key = std::env::var("ANTHROPIC_API_KEY")
        .context("ANTHROPIC_API_KEY environment variable is not set.")?;

    #[derive(Deserialize)]
    struct AnthropicResponse {
        content: Vec<ContentBlock>,
    }
    #[derive(Deserialize)]
    struct ContentBlock {
        #[serde(rename = "type")]
        block_type: String,
        text: Option<String>,
    }

    let base = env_or("ANTHROPIC_BASE_URL", "https://api.anthropic.com");
    let url = join_url(&base, "v1/messages");

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("Content-Type", "application/json")
        .json(&json!({
            "model": model,
            "max_tokens": 4096,
            "messages": [{ "role": "user", "content": prompt }]
        }))
        .send()
        .await
        .context("Anthropic request failed")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("Anthropic error {}: {}", status, text);
    }

    let body: AnthropicResponse = resp.json().await.context("invalid Anthropic response")?;
    let mut out = String::new();
    for block in body.content {
        if block.block_type == "text" {
            if let Some(t) = block.text {
                out.push_str(&t);
            }
        }
    }
    Ok(out)
}

async fn run_gemini(prompt: &str, model: &str) -> Result<String> {
    let api_key = std::env::var("GEMINI_API_KEY")
        .context("GEMINI_API_KEY environment variable is not set.")?;

    #[derive(Deserialize)]
    struct GeminiResponse {
        candidates: Option<Vec<Candidate>>,
    }
    #[derive(Deserialize)]
    struct Candidate {
        content: Option<Content>,
    }
    #[derive(Deserialize)]
    struct Content {
        parts: Option<Vec<Part>>,
    }
    #[derive(Deserialize)]
    struct Part {
        text: Option<String>,
    }

    let base = env_or(
        "GEMINI_BASE_URL",
        "https://generativelanguage.googleapis.com/v1beta",
    );
    let url = format!(
        "{}/models/{}:generateContent?key={}",
        base.trim_end_matches('/'),
        model,
        urlencoding_encode(&api_key)
    );

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header("Content-Type", "application/json")
        .json(&json!({
            "contents": [{
                "parts": [{ "text": prompt }]
            }]
        }))
        .send()
        .await
        .context("Gemini request failed")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("Gemini error {}: {}", status, text);
    }

    let body: GeminiResponse = resp.json().await.context("invalid Gemini response")?;
    let text = body
        .candidates
        .and_then(|c| c.into_iter().next())
        .and_then(|c| c.content)
        .and_then(|c| c.parts)
        .and_then(|p| p.into_iter().next())
        .and_then(|p| p.text)
        .unwrap_or_default();
    Ok(text)
}

async fn run_glm(prompt: &str, model: &str) -> Result<String> {
    let api_key =
        std::env::var("ZHIPU_API_KEY").context("ZHIPU_API_KEY environment variable is not set.")?;

    #[derive(Deserialize)]
    struct ChatCompletion {
        choices: Vec<Choice>,
    }
    #[derive(Deserialize)]
    struct Choice {
        message: Msg,
    }
    #[derive(Deserialize)]
    struct Msg {
        content: Option<String>,
    }

    let base = env_or("ZHIPU_BASE_URL", "https://open.bigmodel.cn/api/paas/v4");
    let url = join_url(&base, "chat/completions");

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&json!({
            "model": model,
            "messages": [{ "role": "user", "content": prompt }]
        }))
        .send()
        .await
        .context("GLM request failed")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("GLM error {}: {}", status, text);
    }

    let body: ChatCompletion = resp.json().await.context("invalid GLM response")?;
    Ok(body
        .choices
        .first()
        .and_then(|c| c.message.content.clone())
        .unwrap_or_default())
}

/// Minimal query encoding for API key in URL (Gemini expects standard percent-encoding).
fn urlencoding_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
