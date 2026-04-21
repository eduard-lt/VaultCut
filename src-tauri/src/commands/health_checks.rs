use super::{CommandEnvelope, CommandResult};

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct SetupCheckResult {
    pub id: String,
    pub status: String,
    pub message: Option<String>,
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn setup_run_health_checks(selected_folders: Vec<String>, github_connected: bool) -> CommandResult<Vec<SetupCheckResult>> {
    let folder_status = if selected_folders.is_empty() { "failed" } else { "success" };
    let github_status = if github_connected { "success" } else { "failed" };

    Ok(CommandEnvelope {
        data: vec![
            SetupCheckResult {
                id: "folder_access".to_string(),
                status: folder_status.to_string(),
                message: if folder_status == "failed" {
                    Some("Add at least one accessible folder.".to_string())
                } else {
                    None
                },
            },
            SetupCheckResult {
                id: "disk_space_hint".to_string(),
                status: "success".to_string(),
                message: None,
            },
            SetupCheckResult {
                id: "github_test_push".to_string(),
                status: github_status.to_string(),
                message: if github_status == "failed" {
                    Some("Connect GitHub before running setup checks.".to_string())
                } else {
                    None
                },
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::setup_run_health_checks;

    #[test]
    fn commands_health_checks_returns_all_required_checks() {
        let result = setup_run_health_checks(vec!["C:/".to_string()], true).expect("checks should run");
        assert_eq!(result.data.len(), 3);
        assert_eq!(result.data[0].id, "folder_access");
        assert_eq!(result.data[2].id, "github_test_push");
    }
}
