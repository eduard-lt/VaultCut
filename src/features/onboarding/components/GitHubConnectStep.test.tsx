import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi, beforeEach } from "vitest";
import { GitHubConnectStep } from "./GitHubConnectStep";
import type { OnboardingApiError } from "../../../lib/api/github";
import {
  connectWithDeviceFlow,
  createPrivateRepo,
  retryGitHubConnection
} from "../../../lib/api/github";

vi.mock("../../../lib/api/github", () => ({
  connectWithDeviceFlow: vi.fn(),
  createPrivateRepo: vi.fn(),
  retryGitHubConnection: vi.fn()
}));

const connectWithDeviceFlowMock = vi.mocked(connectWithDeviceFlow);
const createPrivateRepoMock = vi.mocked(createPrivateRepo);
const retryGitHubConnectionMock = vi.mocked(retryGitHubConnection);

describe("GitHubConnectStep", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("starts device flow from one clear action", async () => {
    connectWithDeviceFlowMock.mockResolvedValue({
      accountName: "workshop-owner",
      missingRepo: false
    });

    const onConnect = vi.fn();
    render(<GitHubConnectStep status="idle" onConnect={onConnect} />);

    fireEvent.click(screen.getByRole("button", { name: "Connect GitHub" }));

    await waitFor(() => expect(connectWithDeviceFlowMock).toHaveBeenCalledTimes(1));
    expect(onConnect).toHaveBeenCalledTimes(1);
    expect(screen.getByText("Connected as workshop-owner")).toBeInTheDocument();
  });

  it("shows one-click private repository creation when repo is missing", async () => {
    connectWithDeviceFlowMock.mockResolvedValue({
      accountName: "workshop-owner",
      missingRepo: true
    });
    createPrivateRepoMock.mockResolvedValue({
      owner: "workshop-owner",
      repositoryName: "vaultcut-backups",
      visibility: "private"
    });

    render(<GitHubConnectStep status="idle" onConnect={() => undefined} />);
    fireEvent.click(screen.getByRole("button", { name: "Connect GitHub" }));

    const createButton = await screen.findByRole("button", { name: "Create private repository" });
    fireEvent.click(createButton);

    await waitFor(() => expect(createPrivateRepoMock).toHaveBeenCalledWith("vaultcut-backups"));
    expect(screen.getByText("Private repository ready: vaultcut-backups")).toBeInTheDocument();
  });

  it("renders plain-language failure, retry action, and help link", async () => {
    const apiError: OnboardingApiError = {
      title: "We couldn't finish GitHub connection yet",
      message: "Please check your connection and try again.",
      help: "You can retry now or review setup guidance.",
      helpLink: "https://docs.github.com/en/authentication",
      retryable: true
    };

    connectWithDeviceFlowMock.mockRejectedValue(apiError);
    retryGitHubConnectionMock.mockResolvedValue({
      accountName: "workshop-owner",
      missingRepo: false
    });

    render(<GitHubConnectStep status="idle" onConnect={() => undefined} />);
    fireEvent.click(screen.getByRole("button", { name: "Connect GitHub" }));

    expect(await screen.findByText(apiError.message)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Retry" }));
    await waitFor(() => expect(retryGitHubConnectionMock).toHaveBeenCalledTimes(1));

    const helpLink = screen.getByRole("link", { name: "Help" });
    expect(helpLink).toHaveAttribute("href", apiError.helpLink);
  });
});
