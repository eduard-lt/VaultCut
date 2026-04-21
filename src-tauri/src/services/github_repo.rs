use std::{
    collections::HashSet,
    sync::{Mutex, OnceLock},
};

#[derive(Debug, Clone)]
pub struct RepoServiceError {
    pub title: String,
    pub message: String,
    pub help: String,
    pub retryable: bool,
}

#[derive(Debug, Clone)]
pub struct RepoValidation {
    pub owner: String,
    pub repository_name: String,
    pub missing_repo: bool,
    pub default_branch: String,
    pub can_write: bool,
}

#[derive(Debug, Clone)]
pub struct RepoCreated {
    pub owner: String,
    pub repository_name: String,
    pub visibility: String,
}

#[derive(Debug, Clone)]
pub struct RepoTestPush {
    pub status: String,
    pub message: String,
}

fn repos() -> &'static Mutex<HashSet<String>> {
    static REPOS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    REPOS.get_or_init(|| {
        let mut initial = HashSet::new();
        initial.insert("workshop-owner/vaultcut-backups".to_string());
        Mutex::new(initial)
    })
}

fn normalize_key(owner: &str, name: &str) -> String {
    format!("{owner}/{name}").to_lowercase()
}

fn validate_repo_input(owner: &str, name: &str) -> Result<(), RepoServiceError> {
    if owner.trim().is_empty() || name.trim().is_empty() {
        return Err(RepoServiceError {
            title: "Repository details are incomplete".to_string(),
            message: "Add both repository owner and name to continue.".to_string(),
            help: "https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories".to_string(),
            retryable: false,
        });
    }

    Ok(())
}

pub fn validate_repo_access(owner: &str, name: &str) -> Result<RepoValidation, RepoServiceError> {
    validate_repo_input(owner, name)?;
    let key = normalize_key(owner, name);
    let repo_exists = repos()
        .lock()
        .map_err(|_| RepoServiceError {
            title: "We couldn't verify repository access".to_string(),
            message: "Please retry repository verification.".to_string(),
            help: "https://docs.github.com/en/repositories".to_string(),
            retryable: true,
        })?
        .contains(&key);

    Ok(RepoValidation {
        owner: owner.trim().to_string(),
        repository_name: name.trim().to_string(),
        missing_repo: !repo_exists,
        default_branch: "main".to_string(),
        can_write: repo_exists,
    })
}

pub fn create_private_repo(owner: &str, name: &str) -> Result<RepoCreated, RepoServiceError> {
    validate_repo_input(owner, name)?;
    let key = normalize_key(owner.trim(), name.trim());
    repos()
        .lock()
        .map_err(|_| RepoServiceError {
            title: "We couldn't create your private repository".to_string(),
            message: "Retry repository creation in a moment.".to_string(),
            help: "https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-new-repository".to_string(),
            retryable: true,
        })?
        .insert(key);

    Ok(RepoCreated {
        owner: owner.trim().to_string(),
        repository_name: name.trim().to_string(),
        visibility: "private".to_string(),
    })
}

pub fn repo_test_push(owner: &str, name: &str) -> Result<RepoTestPush, RepoServiceError> {
    let validation = validate_repo_access(owner, name)?;
    if validation.missing_repo {
        return Err(RepoServiceError {
            title: "We couldn't confirm repository sync yet".to_string(),
            message: "Create the private repository first, then run the test again.".to_string(),
            help: "https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-new-repository".to_string(),
            retryable: true,
        });
    }

    Ok(RepoTestPush {
        status: "success".to_string(),
        message: "GitHub test push succeeded.".to_string(),
    })
}
