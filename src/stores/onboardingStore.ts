import { create } from "zustand";
import type { OnboardingStepId, SetupCheckId, StepStatus } from "../features/onboarding/types";

export interface OnboardingStoreState {
  stepStatus: Record<OnboardingStepId, StepStatus>;
  selectedFolders: string[];
  checkStatus: Record<SetupCheckId, StepStatus>;
  setStepStatus: (step: OnboardingStepId, status: StepStatus) => void;
  setSelectedFolders: (folders: string[]) => void;
  setCheckStatus: (check: SetupCheckId, status: StepStatus) => void;
  canCompleteSetup: () => boolean;
}

const initialStepStatus: Record<OnboardingStepId, StepStatus> = {
  github: "idle",
  folders: "idle",
  setup_checks: "idle"
};

const initialCheckStatus: Record<SetupCheckId, StepStatus> = {
  folder_access: "idle",
  disk_space_hint: "idle",
  github_test_push: "idle"
};

const onboardingStepIds = Object.keys(initialStepStatus) as OnboardingStepId[];
const setupCheckIds = Object.keys(initialCheckStatus) as SetupCheckId[];

const allowedStatusTransitions: Record<StepStatus, StepStatus[]> = {
  idle: ["idle", "in_progress", "success", "failed"],
  in_progress: ["in_progress", "success", "failed"],
  success: ["success", "in_progress", "failed"],
  failed: ["failed", "in_progress"]
};

const isTransitionAllowed = (currentStatus: StepStatus, nextStatus: StepStatus): boolean =>
  allowedStatusTransitions[currentStatus].includes(nextStatus);

export const useOnboardingStore = create<OnboardingStoreState>((set, get) => ({
  stepStatus: { ...initialStepStatus },
  selectedFolders: [],
  checkStatus: { ...initialCheckStatus },
  setStepStatus: (step, status) => {
    if (!onboardingStepIds.includes(step)) {
      throw new Error("Unknown onboarding step");
    }

    const currentStatus = get().stepStatus[step];
    if (!isTransitionAllowed(currentStatus, status)) {
      return;
    }

    set((state) => ({
      stepStatus: {
        ...state.stepStatus,
        [step]: status
      }
    }));
  },
  setSelectedFolders: (folders) => set({ selectedFolders: folders }),
  setCheckStatus: (check, status) => {
    if (!setupCheckIds.includes(check)) {
      throw new Error("Unknown setup check");
    }

    const currentStatus = get().checkStatus[check];
    if (!isTransitionAllowed(currentStatus, status)) {
      return;
    }

    set((state) => ({
      checkStatus: {
        ...state.checkStatus,
        [check]: status
      }
    }));
  },
  canCompleteSetup: () => setupCheckIds.every((check) => get().checkStatus[check] === "success")
}));
