use std::path::PathBuf;

use vaultcut_tauri::{
    persistence::settings_store::{SettingsStore, SettingsStoreError},
    state::setup_state::SetupState,
};

#[derive(Debug, thiserror::Error)]
pub enum StartupLoadError {
    #[error("We couldn’t load saved setup data. Re-run setup from the first step.")]
    UserSafeStartupFailure,
}

pub fn load_startup_state(store: &SettingsStore) -> Result<SetupState, StartupLoadError> {
    store.load().map_err(|error| match error {
        SettingsStoreError::CorruptState { .. } | SettingsStoreError::IoFailure { .. } => {
            StartupLoadError::UserSafeStartupFailure
        }
        SettingsStoreError::WriteFailure { .. } => StartupLoadError::UserSafeStartupFailure,
    })
}

fn default_settings_path() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("vaultcut-setup-state.json")
}

#[cfg(feature = "desktop")]
fn main() {
    use vaultcut_tauri::commands::{
        folders::{folder_pick, folder_validate_access},
        github::{
            github_connect_device_flow, github_create_private_repo, github_poll_device_flow,
            github_start_device_flow, github_test_push, github_validate_repo_access,
        },
        health_checks::setup_run_health_checks,
    };

    let store = SettingsStore::new(default_settings_path());
    let startup_state = match load_startup_state(&store) {
        Ok(state) => state,
        Err(error) => {
            eprintln!("{error}");
            return;
        }
    };

    let _ = tauri::Builder::default()
        .manage(startup_state)
        .invoke_handler(tauri::generate_handler![
            github_connect_device_flow,
            github_start_device_flow,
            github_poll_device_flow,
            github_validate_repo_access,
            github_create_private_repo,
            github_test_push,
            folder_pick,
            folder_validate_access,
            setup_run_health_checks
        ]);
}

#[cfg(not(feature = "desktop"))]
fn main() {}


