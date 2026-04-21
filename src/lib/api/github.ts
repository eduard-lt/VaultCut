export interface OnboardingApiError {
  title: string;
  message: string;
  help: string;
  helpLink?: string;
  retryable: boolean;
}

export interface GitHubConnectionResult {
  accountName: string;
  repositoryName: string;
  missingRepo: boolean;
}

export interface GitHubCreateRepoResult {
  owner: string;
  repositoryName: string;
  visibility: "private";
}

const DEFAULT_GITHUB_ERROR: OnboardingApiError = {
  title: "We couldn't connect to GitHub yet",
  message: "Please try again. If this keeps happening, open Help for step-by-step guidance.",
  help: "Check your internet connection and GitHub sign-in status, then retry. If device sign-in is unavailable, use fallback support guidance.",
  helpLink: "https://docs.github.com/en/authentication",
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

const parseErrorObject = (error: unknown): Partial<OnboardingApiError> => {
  if (!error || typeof error !== "object") {
    return {};
  }

  const record = error as Record<string, unknown>;
  const title = typeof record.title === "string" ? record.title : undefined;
  const message = typeof record.message === "string" ? record.message : undefined;
  const help = typeof record.help === "string" ? record.help : undefined;
  const retryable = typeof record.retryable === "boolean" ? record.retryable : undefined;
  const urlMatch = help?.match(/https?:\/\/\S+/);

  return {
    ...(title ? { title } : {}),
    ...(message ? { message } : {}),
    ...(help ? { help } : {}),
    ...(retryable !== undefined ? { retryable } : {}),
    ...(urlMatch ? { helpLink: urlMatch[0] } : {})
  };
};

const normalizeGitHubError = (error: unknown, fallback: OnboardingApiError): OnboardingApiError => {
  const parsed = parseErrorObject(error);
  return {
    ...fallback,
    ...parsed,
    message: parsed.message ?? sanitizeErrorMessage(error)
  };
};

interface CommandEnvelope<T> {
  data: T;
}

const invokeCommand = async <T>(command: string, payload?: Record<string, unknown>): Promise<T> => {
  const tauriCore = (globalThis as { __TAURI_INVOKE__?: <R>(cmd: string, args?: unknown) => Promise<R> })
    .__TAURI_INVOKE__;

  if (!tauriCore) {
    throw new Error("Desktop command bridge is not available yet.");
  }

  return tauriCore<T>(command, payload);
};

interface GitHubDeviceFlowStartPayload {
  request_id: string;
}

interface GitHubDeviceFlowPollPayload {
  account_name: string;
}

interface GitHubRepoValidationPayload {
  repository_name: string;
  missing_repo: boolean;
}

export async function connectWithDeviceFlow(): Promise<GitHubConnectionResult> {
  try {
    const start = await invokeCommand<CommandEnvelope<GitHubDeviceFlowStartPayload>>("github_start_device_flow");
    const poll = await invokeCommand<CommandEnvelope<GitHubDeviceFlowPollPayload>>("github_poll_device_flow", {
      requestId: start.data.request_id
    });

    const repoValidation = await invokeCommand<CommandEnvelope<GitHubRepoValidationPayload>>(
      "github_validate_repo_access",
      {
        owner: poll.data.account_name,
        name: "vaultcut-backups"
      }
    );

    return {
      accountName: poll.data.account_name,
      repositoryName: repoValidation.data.repository_name,
      missingRepo: repoValidation.data.missing_repo
    };
  } catch (error) {
    throw normalizeGitHubError(error, DEFAULT_GITHUB_ERROR);
  }
}

export async function retryGitHubConnection(): Promise<GitHubConnectionResult> {
  return connectWithDeviceFlow();
}

interface GitHubCreateRepoPayload {
  owner: string;
  repository_name: string;
  visibility: "private";
}

export async function createPrivateRepo(name: string): Promise<GitHubCreateRepoResult> {
  try {
    const response = await invokeCommand<CommandEnvelope<GitHubCreateRepoPayload>>("github_create_private_repo", {
      name
    });

    return {
      owner: response.data.owner,
      repositoryName: response.data.repository_name,
      visibility: response.data.visibility
    };
  } catch (error) {
    throw normalizeGitHubError(error, {
      title: "We couldn't create your private repository yet",
      message: "Please try creating the repository again.",
      help: "Confirm your GitHub account has permission to create private repositories.",
      helpLink:
        "https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-new-repository",
      retryable: true
    });
  }
}
