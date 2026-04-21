#[derive(Debug, Clone, serde::Serialize)]
pub struct GitHubConnectResult {
    pub account_name: String,
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn github_connect_device_flow() -> Result<GitHubConnectResult, String> {
    Ok(GitHubConnectResult {
        account_name: "pending".to_string(),
    })
}

