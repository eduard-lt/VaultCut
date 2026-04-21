use super::{CommandEnvelope, CommandResult, UserSafeError};

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct GitHubConnectResult {
    pub account_name: String,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct GitHubRepoCreateResult {
    pub repository_name: String,
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn github_connect_device_flow() -> CommandResult<GitHubConnectResult> {
    Ok(CommandEnvelope {
        data: GitHubConnectResult {
        account_name: "pending".to_string(),
        },
    })
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn github_create_private_repo(name: String) -> CommandResult<GitHubRepoCreateResult> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(UserSafeError::non_retryable(
            "Repository name is required",
            "Enter a repository name to continue setup.",
            "Use a short name like vaultcut-backups.",
        ));
    }

    if trimmed.len() > 100 {
        return Err(UserSafeError::non_retryable(
            "Repository name is too long",
            "Use a shorter repository name.",
            "Keep it under 100 characters.",
        ));
    }

    Ok(CommandEnvelope {
        data: GitHubRepoCreateResult {
            repository_name: trimmed.to_string(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::github_create_private_repo;

    #[test]
    fn commands_github_rejects_empty_repository_name() {
        let result = github_create_private_repo("   ".to_string());
        assert!(result.is_err());
    }
}
