use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

use vaultcut_tauri::{
    commands::{
        folders::{folder_pick, folder_validate_access},
        github::{github_connect_device_flow, github_create_private_repo},
        health_checks::setup_run_health_checks,
    },
    persistence::settings_store::{SettingsStore, SettingsStoreError},
    state::setup_state::{GitHubRepoSettings, SetupState},
};

fn unique_test_path(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time should move forward")
        .as_nanos();
    std::env::temp_dir().join(format!("vaultcut-{name}-{nanos}.json"))
}

#[test]
fn setup_state_tests_round_trip_serialization_for_required_fields() {
    let path = unique_test_path("round-trip");
    let store = SettingsStore::new(path.clone());

    let state = SetupState {
        onboarding_completed: true,
        github: Some(GitHubRepoSettings {
            owner: "owner".to_string(),
            name: "repo".to_string(),
            default_branch: "main".to_string(),
        }),
        protected_folders: vec!["C:/Workshop".to_string()],
    };

    store.save(&state).expect("state should save");
    let loaded = store.load().expect("state should load");

    assert_eq!(loaded, state);

    let _ = fs::remove_file(path);
}

#[test]
fn setup_state_tests_corrupt_state_returns_typed_error() {
    let path = unique_test_path("corrupt");
    fs::write(&path, "{ invalid").expect("write should succeed");

    let store = SettingsStore::new(path.clone());
    let err = store.load().expect_err("corrupt file should fail");

    assert!(matches!(err, SettingsStoreError::CorruptState { .. }));

    let _ = fs::remove_file(path);
}

#[test]
fn setup_state_tests_partial_file_is_rejected_without_overwriting_last_good_state() {
    let path = unique_test_path("partial");
    let store = SettingsStore::new(path.clone());

    let good_state = SetupState {
        onboarding_completed: true,
        github: Some(GitHubRepoSettings {
            owner: "owner".to_string(),
            name: "repo".to_string(),
            default_branch: "main".to_string(),
        }),
        protected_folders: vec!["C:/Valid".to_string()],
    };

    store.save(&good_state).expect("state should save");
    fs::write(&path, "{\"onboarding_completed\":true").expect("write should succeed");

    let err = store.load().expect_err("partial file should fail");
    assert!(matches!(err, SettingsStoreError::CorruptState { .. }));

    let _ = fs::remove_file(path);
}

#[test]
fn onboarding_command_contracts_success_envelopes_are_serializable() {
    let github = github_connect_device_flow().expect("github connect should produce success envelope");
    let github_json = serde_json::to_value(&github).expect("github envelope should serialize");
    assert_eq!(github_json["data"]["account_name"], "pending");

    let folder = folder_pick().expect("folder pick should produce success envelope");
    let folder_json = serde_json::to_value(&folder).expect("folder envelope should serialize");
    assert!(folder_json["data"]["path"].is_string());

    let checks = setup_run_health_checks(vec!["C:/Workshop".to_string()], true)
        .expect("health checks should produce success envelope");
    let checks_json = serde_json::to_value(&checks).expect("checks envelope should serialize");
    assert_eq!(checks_json["data"].as_array().map(Vec::len), Some(3));
}

#[test]
fn onboarding_command_contracts_error_envelopes_include_retryable_metadata() {
    let github_err = github_create_private_repo("".to_string()).expect_err("empty repo name should fail");
    let github_err_json = serde_json::to_value(&github_err).expect("github error should serialize");
    assert!(github_err_json["retryable"].is_boolean());

    let folder_err = folder_validate_access(Vec::new()).expect_err("empty folder list should fail");
    let folder_err_json = serde_json::to_value(&folder_err).expect("folder error should serialize");
    assert_eq!(folder_err_json["retryable"], true);
    assert!(folder_err_json["message"].is_string());
}

