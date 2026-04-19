#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudProvider {
    OpenAi,
    Anthropic,
    Gemini,
    Glm,
}

pub fn get_cloud_provider(model: &str) -> CloudProvider {
    let name = model.to_ascii_lowercase();

    if name.contains("claude") {
        CloudProvider::Anthropic
    } else if name.contains("gemini") {
        CloudProvider::Gemini
    } else if name.contains("glm") {
        CloudProvider::Glm
    } else {
        CloudProvider::OpenAi
    }
}

#[cfg(test)]
mod tests {
    use super::{CloudProvider, get_cloud_provider};

    #[test]
    fn resolves_anthropic_models() {
        assert_eq!(
            get_cloud_provider("claude-3-5-sonnet-latest"),
            CloudProvider::Anthropic
        );
    }

    #[test]
    fn resolves_gemini_models() {
        assert_eq!(get_cloud_provider("gemini-2.5-pro"), CloudProvider::Gemini);
    }

    #[test]
    fn resolves_glm_models() {
        assert_eq!(get_cloud_provider("glm-4"), CloudProvider::Glm);
    }

    #[test]
    fn defaults_to_openai_for_unknown_models() {
        assert_eq!(get_cloud_provider("gpt-4o"), CloudProvider::OpenAi);
    }
}
