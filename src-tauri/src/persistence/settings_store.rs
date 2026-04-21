use std::{
    fs,
    path::PathBuf,
};

use tempfile::NamedTempFile;

use crate::state::setup_state::SetupState;

#[derive(Debug, thiserror::Error)]
pub enum SettingsStoreError {
    #[error("We couldn't load saved setup settings. Re-run setup to refresh your settings file.")]
    CorruptState { reason: String },
    #[error("We couldn't access saved setup settings right now. Please try again.")]
    IoFailure { reason: String },
    #[error("We couldn't save setup settings. Please try again.")]
    WriteFailure { reason: String },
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

        let content = fs::read_to_string(&self.path).map_err(|error| SettingsStoreError::IoFailure {
            reason: error.to_string(),
        })?;

        let state: SetupState = serde_json::from_str(&content).map_err(|error| SettingsStoreError::CorruptState {
            reason: error.to_string(),
        })?;

        state.validate().map_err(|reason| SettingsStoreError::CorruptState {
            reason: reason.to_string(),
        })?;

        Ok(state)
    }

    pub fn save(&self, state: &SetupState) -> Result<(), SettingsStoreError> {
        state.validate().map_err(|reason| SettingsStoreError::CorruptState {
            reason: reason.to_string(),
        })?;

        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| SettingsStoreError::WriteFailure {
                reason: error.to_string(),
            })?;
        }

        let content = serde_json::to_vec_pretty(state).map_err(|error| SettingsStoreError::WriteFailure {
            reason: error.to_string(),
        })?;

        let parent = self.path.parent().unwrap_or(std::path::Path::new("."));
        let mut temp_file = NamedTempFile::new_in(parent).map_err(|error| SettingsStoreError::WriteFailure {
            reason: error.to_string(),
        })?;
        use std::io::Write;
        temp_file.write_all(&content).map_err(|error| SettingsStoreError::WriteFailure {
            reason: error.to_string(),
        })?;
        temp_file.flush().map_err(|error| SettingsStoreError::WriteFailure {
            reason: error.to_string(),
        })?;
        temp_file.as_file().sync_all().map_err(|error| SettingsStoreError::WriteFailure {
            reason: error.to_string(),
        })?;

        temp_file.persist(&self.path).map_err(|error| SettingsStoreError::WriteFailure {
            reason: error.error.to_string(),
        })?;

        Ok(())
    }
}

