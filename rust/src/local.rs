use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalRequest {
    pub model: String,
    pub prompt: String,
}

pub trait LocalClient {
    fn chat(&self, request: &LocalRequest) -> Result<String, AppError>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct StubLocalClient;

impl LocalClient for StubLocalClient {
    fn chat(&self, request: &LocalRequest) -> Result<String, AppError> {
        Ok(format!(
            "stub-local-response(model={}, prompt_length={})",
            request.model,
            request.prompt.len()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{LocalClient, LocalRequest, StubLocalClient};

    #[test]
    fn stub_client_returns_a_deterministic_response() {
        let client = StubLocalClient;
        let response = client
            .chat(&LocalRequest {
                model: "llama3.2".to_string(),
                prompt: "Hello".to_string(),
            })
            .unwrap();

        assert!(response.contains("llama3.2"));
        assert!(response.contains("prompt_length=5"));
    }
}
