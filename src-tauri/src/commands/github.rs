use super::{CommandEnvelope, CommandResult, UserSafeError};
use crate::services::{
    github_device_flow::{poll_device_flow, start_device_flow},
    github_repo::{create_private_repo, repo_test_push, validate_repo_access},
};

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct GitHubConnectResult {
    pub account_name: String,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct GitHubDeviceFlowStartResult {
    pub request_id: String,
    pub user_code: String,
    pub verification_url: String,
    pub expires_in_seconds: u64,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct GitHubDeviceFlowPollResult {
    pub status: String,
    pub account_name: String,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct GitHubRepoValidationResult {
    pub owner: String,
    pub repository_name: String,
    pub missing_repo: bool,
    pub default_branch: String,
    pub can_write: bool,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct GitHubRepoCreateResult {
    pub owner: String,
    pub repository_name: String,
    pub visibility: String,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct GitHubTestPushResult {
    pub status: String,
    pub message: String,
}

fn redact_identifier(value: &str) -> String {
    if value.len() <= 6 {
        return "***".to_string();
    }

    let suffix = &value[value.len() - 4..];
    format!("***{suffix}")
}

fn default_owner() -> &'static str {
    "workshop-owner"
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn github_connect_device_flow() -> CommandResult<GitHubConnectResult> {
    eprintln!("github_connect_device_flow:start");

    Ok(CommandEnvelope {
        data: GitHubConnectResult {
            account_name: "pending".to_string(),
        },
    })
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn github_start_device_flow() -> CommandResult<GitHubDeviceFlowStartResult> {
    let start = start_device_flow().map_err(|error| {
        eprintln!("github_start_device_flow:fail");
        UserSafeError::retryable("We couldn't start GitHub sign-in", &error.message, &error.help)
    })?;

    eprintln!(
        "github_start_device_flow:success request={}",
        redact_identifier(&start.request_id)
    );

    Ok(CommandEnvelope {
        data: GitHubDeviceFlowStartResult {
            request_id: start.request_id,
            user_code: start.user_code,
            verification_url: start.verification_url,
            expires_in_seconds: start.expires_in_seconds,
        },
    })
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn github_poll_device_flow(request_id: String) -> CommandResult<GitHubDeviceFlowPollResult> {
    let poll = poll_device_flow(&request_id).map_err(|error| {
        if error.retryable {
            eprintln!(
                "github_poll_device_flow:retry request={}",
                redact_identifier(&request_id)
            );
            return UserSafeError::retryable(&error.title, &error.message, &error.help);
        }

        eprintln!(
            "github_poll_device_flow:fail request={}",
            redact_identifier(&request_id)
        );
        UserSafeError::non_retryable(&error.title, &error.message, &error.help)
    })?;

    eprintln!(
        "github_poll_device_flow:success request={} account={}",
        redact_identifier(&request_id),
        redact_identifier(&poll.account_name)
    );

    Ok(CommandEnvelope {
        data: GitHubDeviceFlowPollResult {
            status: poll.status,
            account_name: poll.account_name,
        },
    })
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn github_validate_repo_access(owner: String, name: String) -> CommandResult<GitHubRepoValidationResult> {
    let validation = validate_repo_access(owner.trim(), name.trim()).map_err(|error| {
        UserSafeError::non_retryable(&error.title, &error.message, &error.help)
    })?;

    Ok(CommandEnvelope {
        data: GitHubRepoValidationResult {
            owner: validation.owner,
            repository_name: validation.repository_name,
            missing_repo: validation.missing_repo,
            default_branch: validation.default_branch,
            can_write: validation.can_write,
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

    let created = create_private_repo(default_owner(), trimmed).map_err(|error| {
        UserSafeError::retryable(&error.title, &error.message, &error.help)
    })?;

    eprintln!(
        "github_create_private_repo:success repo={}",
        redact_identifier(&created.repository_name)
    );

    Ok(CommandEnvelope {
        data: GitHubRepoCreateResult {
            owner: created.owner,
            repository_name: created.repository_name,
            visibility: created.visibility,
        },
    })
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn github_test_push(owner: String, name: String) -> CommandResult<GitHubTestPushResult> {
    let push = repo_test_push(owner.trim(), name.trim()).map_err(|error| {
        if error.retryable {
            return UserSafeError::retryable(&error.title, &error.message, &error.help);
        }

        UserSafeError::non_retryable(&error.title, &error.message, &error.help)
    })?;

    Ok(CommandEnvelope {
        data: GitHubTestPushResult {
            status: push.status,
            message: push.message,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::{
        github_create_private_repo, github_poll_device_flow, github_start_device_flow,
        github_test_push, github_validate_repo_access,
    };

    #[test]
    fn commands_github_rejects_empty_repository_name() {
        let result = github_create_private_repo("   ".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn commands_github_device_flow_round_trip_authenticates() {
        let start = github_start_device_flow().expect("start should succeed");
        let poll = github_poll_device_flow(start.data.request_id).expect("poll should succeed");
        assert_eq!(poll.data.status, "authenticated");
    }

    #[test]
    fn commands_github_repo_validation_flags_missing_repo() {
        let validation = github_validate_repo_access("workshop-owner".to_string(), "missing".to_string())
            .expect("validation should return structured result");
        assert!(validation.data.missing_repo);
    }

    #[test]
    fn commands_github_test_push_requires_existing_repo() {
        let result = github_test_push("workshop-owner".to_string(), "missing".to_string());
        assert!(result.is_err());
    }
}
