import { GitHubConnectStep } from "./components/GitHubConnectStep";
import { FolderPickerStep } from "./components/FolderPickerStep";
import { SetupChecksStep } from "./components/SetupChecksStep";
import { useOnboardingStore } from "../../stores/onboardingStore";

export function OnboardingWizard(): JSX.Element {
  const {
    stepStatus,
    checkStatus,
    selectedFolders,
    canCompleteSetup,
    setStepStatus,
    setSelectedFolders,
    setCheckStatus
  } = useOnboardingStore();

  const handleConnectGitHub = (): void => {
    setStepStatus("github", "in_progress");
  };

  const handleAddFolder = (): void => {
    setStepStatus("folders", "in_progress");
    if (selectedFolders.length === 0) {
      setSelectedFolders(["C:\\Workshop\\Projects"]);
      setStepStatus("folders", "success");
    }
  };

  const handleRunChecks = (): void => {
    setStepStatus("setup_checks", "in_progress");
    setCheckStatus("folder_access", "success");
    setCheckStatus("disk_space_hint", "success");
    setCheckStatus("github_test_push", "success");
    setStepStatus("setup_checks", "success");
  };

  const handleCompleteSetup = (): void => {
    if (!canCompleteSetup()) {
      setStepStatus("setup_checks", "failed");
    }
  };

  return (
    <main aria-label="Onboarding Wizard">
      <h1>Protect your work in three guided steps</h1>
      <p>Follow each step and VaultCut will guide you to a safe, ready backup setup.</p>

      <GitHubConnectStep status={stepStatus.github} onConnect={handleConnectGitHub} />
      <FolderPickerStep
        status={stepStatus.folders}
        selectedFolders={selectedFolders}
        onAddFolder={handleAddFolder}
      />
      <SetupChecksStep
        status={stepStatus.setup_checks}
        checks={checkStatus}
        canComplete={canCompleteSetup()}
        onRunChecks={handleRunChecks}
        onCompleteSetup={handleCompleteSetup}
      />
    </main>
  );
}
