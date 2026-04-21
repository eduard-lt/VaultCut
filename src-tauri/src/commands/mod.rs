pub mod folders;
pub mod github;
pub mod health_checks;

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UserSafeError {
    pub title: String,
    pub message: String,
    pub help: String,
    pub retryable: bool,
}

impl UserSafeError {
    pub fn retryable(title: &str, message: &str, help: &str) -> Self {
        Self {
            title: title.to_string(),
            message: message.to_string(),
            help: help.to_string(),
            retryable: true,
        }
    }

    pub fn non_retryable(title: &str, message: &str, help: &str) -> Self {
        Self {
            title: title.to_string(),
            message: message.to_string(),
            help: help.to_string(),
            retryable: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CommandEnvelope<T>
where
    T: Serialize,
{
    pub data: T,
}

pub type CommandResult<T> = Result<CommandEnvelope<T>, UserSafeError>;


