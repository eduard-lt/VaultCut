import { beforeEach, describe, expect, it } from "vitest";
import { useOnboardingStore } from "./onboardingStore";

describe("onboardingStore", () => {
  beforeEach(() => {
    useOnboardingStore.setState({
      stepStatus: {
        github: "idle",
        folders: "idle",
        setup_checks: "idle"
      },
      selectedFolders: [],
      checkStatus: {
        folder_access: "idle",
        disk_space_hint: "idle",
        github_test_push: "idle"
      }
    });
  });

  it("initializes with idle step statuses and completion disabled", () => {
    const { stepStatus, checkStatus, canCompleteSetup } = useOnboardingStore.getState();

    expect(stepStatus).toEqual({
      github: "idle",
      folders: "idle",
      setup_checks: "idle"
    });
    expect(checkStatus).toEqual({
      folder_access: "idle",
      disk_space_hint: "idle",
      github_test_push: "idle"
    });
    expect(canCompleteSetup()).toBe(false);
  });

  it("supports idle -> in_progress -> success and idle -> failed transitions", () => {
    const { setStepStatus } = useOnboardingStore.getState();

    setStepStatus("github", "in_progress");
    expect(useOnboardingStore.getState().stepStatus.github).toBe("in_progress");

    setStepStatus("github", "success");
    expect(useOnboardingStore.getState().stepStatus.github).toBe("success");

    setStepStatus("folders", "failed");
    expect(useOnboardingStore.getState().stepStatus.folders).toBe("failed");
  });

  it("throws on unknown step key updates", () => {
    const { setStepStatus } = useOnboardingStore.getState();

    expect(() => setStepStatus("unknown_step" as never, "success")).toThrow("Unknown onboarding step");
  });

  it("only enables completion when all blocking checks succeed", () => {
    const store = useOnboardingStore.getState();

    store.setCheckStatus("folder_access", "success");
    store.setCheckStatus("disk_space_hint", "success");
    expect(useOnboardingStore.getState().canCompleteSetup()).toBe(false);

    store.setCheckStatus("github_test_push", "success");
    expect(useOnboardingStore.getState().canCompleteSetup()).toBe(true);

    store.setCheckStatus("github_test_push", "failed");
    expect(useOnboardingStore.getState().canCompleteSetup()).toBe(false);
  });
});
