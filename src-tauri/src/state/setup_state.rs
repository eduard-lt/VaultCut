use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitHubRepoSettings {
    pub owner: String,
    pub name: String,
    pub default_branch: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupState {
    pub onboarding_completed: bool,
    pub github: Option<GitHubRepoSettings>,
    pub protected_folders: Vec<String>,
}

impl Default for SetupState {
    fn default() -> Self {
        Self {
            onboarding_completed: false,
            github: None,
            protected_folders: Vec::new(),
        }
    }
}

impl SetupState {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.protected_folders.iter().any(|folder| folder.trim().is_empty()) {
            return Err("Protected folders cannot include empty values.");
        }

        if let Some(github) = &self.github {
            if github.owner.trim().is_empty() || github.name.trim().is_empty() || github.default_branch.trim().is_empty() {
                return Err("GitHub repository settings are incomplete.");
            }
        }

        Ok(())
    }
}

