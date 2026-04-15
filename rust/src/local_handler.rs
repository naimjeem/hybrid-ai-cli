use anyhow::Result;

use crate::ollama::{self, DEFAULT_OLLAMA_HOST};

pub async fn run_local_model(prompt: &str, model: &str, ollama_host: &str) -> Result<String> {
    let host = if ollama_host.is_empty() {
        DEFAULT_OLLAMA_HOST
    } else {
        ollama_host
    };
    ollama::chat(host, model, prompt, None).await
}
