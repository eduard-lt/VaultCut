#[derive(Debug, Clone, serde::Serialize)]
pub struct FolderSelectionResult {
    pub path: String,
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn folder_pick() -> Result<FolderSelectionResult, String> {
    Ok(FolderSelectionResult {
        path: "C:/".to_string(),
    })
}

