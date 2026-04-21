use std::{fs, path::PathBuf};

use crate::state::setup_state::SetupState;

#[derive(Debug, thiserror::Error)]
pub enum SettingsStoreError {
    #[error("Unable to read settings file.")]
    ReadFailure,
    #[error("Unable to write settings file.")]
    WriteFailure,
}

#[derive(Debug, Clone)]
pub struct SettingsStore {
    pub path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<SetupState, SettingsStoreError> {
        if !self.path.exists() {
            return Ok(SetupState::default());
        }

        let content = fs::read_to_string(&self.path).map_err(|_| SettingsStoreError::ReadFailure)?;
        serde_json::from_str(&content).map_err(|_| SettingsStoreError::ReadFailure)
    }

    pub fn save(&self, state: &SetupState) -> Result<(), SettingsStoreError> {
        let content = serde_json::to_string_pretty(state).map_err(|_| SettingsStoreError::WriteFailure)?;
        fs::write(&self.path, content).map_err(|_| SettingsStoreError::WriteFailure)
    }
}

