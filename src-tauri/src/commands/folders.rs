use std::path::Path;

use super::{CommandEnvelope, CommandResult, UserSafeError};

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct FolderSelectionResult {
    pub path: String,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct FolderValidationResult {
    pub invalid_paths: Vec<String>,
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn folder_pick() -> CommandResult<FolderSelectionResult> {
    let fallback_path = std::env::current_dir()
        .ok()
        .and_then(|path| path.to_str().map(ToOwned::to_owned))
        .unwrap_or_else(|| "C:/".to_string());

    Ok(CommandEnvelope {
        data: FolderSelectionResult {
            path: fallback_path,
        },
    })
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn folder_validate_access(paths: Vec<String>) -> CommandResult<FolderValidationResult> {
    if paths.is_empty() {
        return Err(UserSafeError::non_retryable(
            "No folders selected",
            "Add at least one folder to continue setup.",
            "Click Add folder and choose the folder you want to protect.",
        ));
    }

    let invalid_paths = paths
        .into_iter()
        .filter(|path| {
            let trimmed = path.trim();
            trimmed.is_empty() || !Path::new(trimmed).is_dir()
        })
        .collect::<Vec<_>>();

    Ok(CommandEnvelope {
        data: FolderValidationResult { invalid_paths },
    })
}

#[cfg(test)]
mod tests {
    use super::folder_validate_access;

    #[test]
    fn commands_folders_errors_when_no_paths_are_provided() {
        let result = folder_validate_access(Vec::new());
        assert!(result.is_err());
    }
}
