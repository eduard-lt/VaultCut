use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHubRepoSettings {
    pub owner: String,
    pub name: String,
    pub default_branch: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

