export type OnboardingStepId = "github" | "folders" | "setup_checks";

export type StepStatus = "idle" | "in_progress" | "success" | "failed";

export type SetupCheckId = "folder_access" | "disk_space_hint" | "github_test_push";

export interface SetupCheckResult {
  id: SetupCheckId;
  status: StepStatus;
  message?: string;
}
