export interface OnboardingApiError {
  title: string;
  message: string;
  help: string;
  retryable: boolean;
}

export interface GitHubConnectionResult {
  accountName: string;
  repositoryName?: string;
}

const DEFAULT_GITHUB_ERROR: OnboardingApiError = {
  title: "We couldn't connect to GitHub yet",
  message: "Please try again. If this keeps happening, open Help for step-by-step guidance.",
  help: "Check your internet connection and GitHub sign-in status, then retry.",
  retryable: true
};

const sanitizeErrorMessage = (error: unknown): string => {
  if (!error || typeof error !== "object" || !("message" in error)) {
    return DEFAULT_GITHUB_ERROR.message;
  }

  const rawMessage = String((error as { message: string }).message).trim();
  if (!rawMessage || rawMessage.toLowerCase().includes("stack")) {
    return DEFAULT_GITHUB_ERROR.message;
  }

  return rawMessage.length > 200 ? `${rawMessage.slice(0, 197)}...` : rawMessage;
};

const normalizeGitHubError = (error: unknown, fallback: OnboardingApiError): OnboardingApiError => ({
  ...fallback,
  message: sanitizeErrorMessage(error)
});

const invokeCommand = async <T>(command: string, payload?: Record<string, unknown>): Promise<T> => {
  const tauriCore = (globalThis as { __TAURI_INVOKE__?: <R>(cmd: string, args?: unknown) => Promise<R> })
    .__TAURI_INVOKE__;

  if (!tauriCore) {
    throw new Error("Desktop command bridge is not available yet.");
  }

  return tauriCore<T>(command, payload);
};

export async function connectGitHubWithDeviceFlow(): Promise<GitHubConnectionResult> {
  try {
    return await invokeCommand<GitHubConnectionResult>("github_connect_device_flow");
  } catch (error) {
    throw normalizeGitHubError(error, DEFAULT_GITHUB_ERROR);
  }
}

export async function createPrivateRepository(name: string): Promise<{ repositoryName: string }> {
  try {
    return await invokeCommand<{ repositoryName: string }>("github_create_private_repo", { name });
  } catch (error) {
    throw normalizeGitHubError(error, {
      title: "We couldn't create your private repository yet",
      message: "Please try creating the repository again.",
      help: "Confirm your GitHub account has permission to create private repositories.",
      retryable: true
    });
  }
}
