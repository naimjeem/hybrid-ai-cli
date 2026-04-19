use crate::error::AppError;
use crate::local::{LocalClient, LocalRequest};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntendedTarget {
    Local,
    Cloud,
}

pub fn build_router_prompt(prompt: &str) -> String {
    format!(
        r#"You are an intelligent Intent Router for an AI system.
Your job is to decide whether the user's prompt should be sent to a lightweight LOCAL model or a large CLOUD model.

Route to CLOUD if the prompt involves:
- Complex mathematical reasoning
- Deep programming or architectural design
- Advanced logical puzzles
- Very nuance-heavy analysis

Route to LOCAL if the prompt involves:
- Simple summarization
- Basic text generation (emails, simple drafts)
- General knowledge questions
- Casual conversation

User Prompt: "{prompt}"

Output exactly one word: "LOCAL" or "CLOUD". Do not output anything else."#
    )
}

pub fn parse_router_output(output: &str) -> IntendedTarget {
    if output.trim().to_ascii_uppercase().contains("CLOUD") {
        IntendedTarget::Cloud
    } else {
        IntendedTarget::Local
    }
}

pub fn determine_intent<C: LocalClient>(
    client: &C,
    prompt: &str,
    local_model: &str,
) -> IntendedTarget {
    let request = LocalRequest {
        model: local_model.to_string(),
        prompt: build_router_prompt(prompt),
    };

    match client.chat(&request) {
        Ok(response) => parse_router_output(&response),
        Err(AppError::LocalClient(_)) | Err(_) => IntendedTarget::Cloud,
    }
}

#[cfg(test)]
mod tests {
    use super::{IntendedTarget, build_router_prompt, determine_intent, parse_router_output};
    use crate::error::AppError;
    use crate::local::{LocalClient, LocalRequest};
    use std::cell::RefCell;

    struct RecordingClient {
        response: Result<String, AppError>,
        requests: RefCell<Vec<LocalRequest>>,
    }

    impl RecordingClient {
        fn new(response: Result<String, AppError>) -> Self {
            Self {
                response,
                requests: RefCell::new(Vec::new()),
            }
        }
    }

    impl LocalClient for RecordingClient {
        fn chat(&self, request: &LocalRequest) -> Result<String, AppError> {
            self.requests.borrow_mut().push(request.clone());
            self.response.clone()
        }
    }

    #[test]
    fn prompt_contains_user_prompt_and_contract() {
        let prompt = build_router_prompt("Summarize this email");
        assert!(prompt.contains("Summarize this email"));
        assert!(prompt.contains(r#"Output exactly one word: "LOCAL" or "CLOUD""#));
    }

    #[test]
    fn parser_maps_cloud_like_output_to_cloud() {
        assert_eq!(parse_router_output(" cloud "), IntendedTarget::Cloud);
    }

    #[test]
    fn parser_defaults_unknown_output_to_local() {
        assert_eq!(parse_router_output("anything else"), IntendedTarget::Local);
    }

    #[test]
    fn determine_intent_uses_local_model_and_prompt() {
        let client = RecordingClient::new(Ok("LOCAL".to_string()));
        let target = determine_intent(&client, "Draft a thank-you note", "phi3");

        assert_eq!(target, IntendedTarget::Local);
        let requests = client.requests.borrow();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].model, "phi3");
        assert!(requests[0].prompt.contains("Draft a thank-you note"));
    }

    #[test]
    fn determine_intent_falls_back_to_cloud_on_local_failure() {
        let client = RecordingClient::new(Err(AppError::LocalClient("offline".to_string())));
        let target = determine_intent(&client, "Solve a proof", "llama3.2");

        assert_eq!(target, IntendedTarget::Cloud);
    }
}
