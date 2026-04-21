import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { OnboardingWizard } from "./OnboardingWizard";
import { useOnboardingStore } from "../../stores/onboardingStore";

describe("OnboardingWizard", () => {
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

  it("renders onboarding steps in deterministic order with status labels", () => {
    render(<OnboardingWizard />);

    const headings = screen.getAllByRole("heading", { level: 2 }).map((node) => node.textContent);
    expect(headings).toEqual(["Connect GitHub", "Select folders to protect", "Run setup checks"]);

    expect(screen.getAllByText(/^Status:/)).toHaveLength(3);
    expect(screen.getByRole("button", { name: "Connect GitHub" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Add Folder" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Complete Setup" })).toBeDisabled();
  });
});
