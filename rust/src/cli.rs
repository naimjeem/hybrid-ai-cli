use crate::config::AppConfig;
use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCommand {
    Chat,
    Ask { query: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedArgs {
    pub command: CliCommand,
    pub local_model: String,
    pub cloud_model: String,
}

pub fn parse_args(args: &[String], config: &AppConfig) -> Result<ParsedArgs, AppError> {
    let Some(command) = args.get(1) else {
        return Err(AppError::MissingArgument("command"));
    };

    let local_model = read_option(args, "--local-model")?
        .unwrap_or_else(|| config.local_model.clone());
    let cloud_model = read_option(args, "--cloud-model")?
        .unwrap_or_else(|| config.cloud_model.clone());

    match command.as_str() {
        "chat" => Ok(ParsedArgs {
            command: CliCommand::Chat,
            local_model,
            cloud_model,
        }),
        "ask" => {
            let query = find_query_arg(args).ok_or(AppError::MissingArgument("query"))?;

            Ok(ParsedArgs {
                command: CliCommand::Ask { query },
                local_model,
                cloud_model,
            })
        }
        other => Err(AppError::UnsupportedCommand(other.to_string())),
    }
}

fn read_option(args: &[String], flag: &str) -> Result<Option<String>, AppError> {
    args.windows(2)
        .find(|window| window[0] == flag)
        .map(|window| {
            let value = &window[1];
            if value.starts_with("--") {
                Err(AppError::MissingArgument(match flag {
                    "--local-model" => "local-model",
                    "--cloud-model" => "cloud-model",
                    _ => "option",
                }))
            } else {
                Ok(value.clone())
            }
        })
        .transpose()
}

fn find_query_arg(args: &[String]) -> Option<String> {
    let mut index = 2;

    while index < args.len() {
        match args[index].as_str() {
            "--local-model" | "--cloud-model" => {
                index += 2;
            }
            value if value.starts_with("--") => {
                index += 1;
            }
            value => {
                return Some(value.to_string());
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::{CliCommand, parse_args};
    use crate::config::AppConfig;
    use crate::error::AppError;

    #[test]
    fn parses_chat_command_with_defaults() {
        let args = vec!["hyai-rs".to_string(), "chat".to_string()];
        let parsed = parse_args(&args, &AppConfig::default()).unwrap();

        assert_eq!(parsed.command, CliCommand::Chat);
        assert_eq!(parsed.local_model, "llama3.2");
        assert_eq!(parsed.cloud_model, "gpt-4o");
    }

    #[test]
    fn parses_ask_command_with_overrides() {
        let args = vec![
            "hyai-rs".to_string(),
            "ask".to_string(),
            "hello".to_string(),
            "--local-model".to_string(),
            "phi3".to_string(),
            "--cloud-model".to_string(),
            "claude-3-5-sonnet-latest".to_string(),
        ];
        let parsed = parse_args(&args, &AppConfig::default()).unwrap();

        assert_eq!(
            parsed.command,
            CliCommand::Ask {
                query: "hello".to_string()
            }
        );
        assert_eq!(parsed.local_model, "phi3");
        assert_eq!(parsed.cloud_model, "claude-3-5-sonnet-latest");
    }

    #[test]
    fn parses_ask_command_when_options_come_before_query() {
        let args = vec![
            "hyai-rs".to_string(),
            "ask".to_string(),
            "--local-model".to_string(),
            "phi3".to_string(),
            "--cloud-model".to_string(),
            "gpt-4o".to_string(),
            "hello".to_string(),
        ];
        let parsed = parse_args(&args, &AppConfig::default()).unwrap();

        assert_eq!(
            parsed.command,
            CliCommand::Ask {
                query: "hello".to_string()
            }
        );
        assert_eq!(parsed.local_model, "phi3");
        assert_eq!(parsed.cloud_model, "gpt-4o");
    }

    #[test]
    fn rejects_missing_local_model_value() {
        let args = vec![
            "hyai-rs".to_string(),
            "chat".to_string(),
            "--local-model".to_string(),
            "--cloud-model".to_string(),
            "gpt-4o".to_string(),
        ];

        let error = parse_args(&args, &AppConfig::default()).unwrap_err();

        assert_eq!(error, AppError::MissingArgument("local-model"));
    }
}
