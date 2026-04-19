use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    MissingArgument(&'static str),
    UnsupportedCommand(String),
    LocalClient(String),
    CloudClient(String),
}

impl Display for AppError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingArgument(arg) => write!(f, "missing required argument: {arg}"),
            Self::UnsupportedCommand(command) => write!(f, "unsupported command: {command}"),
            Self::LocalClient(message) => write!(f, "local client error: {message}"),
            Self::CloudClient(message) => write!(f, "cloud client error: {message}"),
        }
    }
}

impl Error for AppError {}
