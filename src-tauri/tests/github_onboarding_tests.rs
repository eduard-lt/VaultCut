use vaultcut_tauri::commands::github::{
    github_create_private_repo, github_poll_device_flow, github_start_device_flow,
    github_test_push, github_validate_repo_access,
};

#[test]
fn github_onboarding_tests_happy_path_validates_existing_repo_and_test_push() {
    let started = github_start_device_flow().expect("device flow should start");
    let polled = github_poll_device_flow(started.data.request_id.clone())
        .expect("poll should complete authenticated session");
    assert_eq!(polled.data.status, "authenticated");

    let validated = github_validate_repo_access("workshop-owner".to_string(), "vaultcut-backups".to_string())
        .expect("existing repo should validate");
    assert!(!validated.data.missing_repo);

    let push = github_test_push("workshop-owner".to_string(), "vaultcut-backups".to_string())
        .expect("test push should succeed for validated repo");
    assert_eq!(push.data.status, "success");
}

#[test]
fn github_onboarding_tests_missing_repo_can_be_created_and_revalidated() {
    let validated = github_validate_repo_access("workshop-owner".to_string(), "new-vaultcut-repo".to_string())
        .expect("validation should return missing state");
    assert!(validated.data.missing_repo);

    let created = github_create_private_repo("new-vaultcut-repo".to_string())
        .expect("private repo should be created");
    assert_eq!(created.data.repository_name, "new-vaultcut-repo");
    assert_eq!(created.data.visibility, "private");

    let validated_after_create =
        github_validate_repo_access("workshop-owner".to_string(), "new-vaultcut-repo".to_string())
            .expect("repo should exist after creation");
    assert!(!validated_after_create.data.missing_repo);
}

#[test]
fn github_onboarding_tests_retryable_failure_has_plain_language_error_with_help_link() {
    let started = github_start_device_flow().expect("device flow should start");
    let error = github_poll_device_flow(format!("{}-network-down", started.data.request_id))
        .expect_err("simulated network issue should fail");

    assert!(error.retryable);
    assert!(!error.title.to_lowercase().contains("oauth"));
    assert!(error.help.contains("https://"));
}
