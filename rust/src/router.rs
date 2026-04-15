use crate::ollama::{self, DEFAULT_OLLAMA_HOST};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntendedTarget {
    Local,
    Cloud,
}

/// Uses a small local model to decide LOCAL vs CLOUD (same prompt contract as the TS router).
pub async fn determine_intent(
    prompt: &str,
    local_model: &str,
    ollama_host: &str,
) -> IntendedTarget {
    let router_prompt = format!(
        r#"
You are an intelligent Intent Router for an AI system.
Your job is to decide whether the user's prompt should be sent to a lightweight LOCAL model or a large CLOUD model.

Route to CLOUD if the prompt involves:
- Complex mathematical reasoning
- Deep programming or architectural design
- Advanced logical puzzles
- Very nuance-heavy analysis
- Complex system design
- CPU/GPU/TPU/Memory intensive tasks

Route to LOCAL if the prompt involves:
- Simple summarization
- Basic text generation (emails, simple drafts)
- General knowledge questions
- Casual conversation

User Prompt: "{}"

Output exactly one word: "LOCAL" or "CLOUD". Do not output anything else.
"#,
        prompt.replace('\\', "\\\\").replace('"', "\\\"")
    );

    let host = if ollama_host.is_empty() {
        DEFAULT_OLLAMA_HOST
    } else {
        ollama_host
    };

    match ollama::chat(host, local_model, &router_prompt, Some(0.1)).await {
        Ok(output) => {
            let upper = output.trim().to_uppercase();
            if upper.contains("CLOUD") {
                IntendedTarget::Cloud
            } else {
                IntendedTarget::Local
            }
        }
        Err(_) => {
            eprintln!("Failed to run local intent router. Defaulting to CLOUD.");
            IntendedTarget::Cloud
        }
    }
}
