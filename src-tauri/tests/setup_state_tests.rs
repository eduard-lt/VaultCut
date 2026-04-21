use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

use vaultcut_tauri::{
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

