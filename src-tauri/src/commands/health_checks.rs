#[derive(Debug, Clone, serde::Serialize)]
pub struct SetupCheckResult {
    pub id: String,
    pub status: String,
}

#[cfg_attr(feature = "desktop", tauri::command)]
pub fn setup_run_health_checks() -> Result<Vec<SetupCheckResult>, String> {
    Ok(vec![])
}

