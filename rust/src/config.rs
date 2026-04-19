#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub ollama_host: String,
    pub local_model: String,
    pub cloud_model: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ollama_host: "http://127.0.0.1:11434".to_string(),
            local_model: "llama3.2".to_string(),
            cloud_model: "gpt-4o".to_string(),
        }
    }
}
