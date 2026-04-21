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

export const useOnboardingStore = create<OnboardingStoreState>((set, get) => ({
  stepStatus: initialStepStatus,
  selectedFolders: [],
  checkStatus: initialCheckStatus,
  setStepStatus: (step, status) =>
    set((state) => ({
      stepStatus: {
        ...state.stepStatus,
        [step]: status
      }
    })),
  setSelectedFolders: (folders) => set({ selectedFolders: folders }),
  setCheckStatus: (check, status) =>
    set((state) => ({
      checkStatus: {
        ...state.checkStatus,
        [check]: status
      }
    })),
  canCompleteSetup: () => false
}));
