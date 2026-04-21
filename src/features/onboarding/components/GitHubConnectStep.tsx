import type { StepStatus } from "../types";
import { useState } from "react";
import {
  connectWithDeviceFlow,
  createPrivateRepo,
  retryGitHubConnection,
  type OnboardingApiError
} from "../../../lib/api/github";

interface GitHubConnectStepProps {
  status: StepStatus;
  onConnect: () => void;
}

export function GitHubConnectStep({ status, onConnect }: GitHubConnectStepProps): JSX.Element {
  const [uiStatus, setUiStatus] = useState<StepStatus>(status);
  const [accountName, setAccountName] = useState<string | null>(null);
  const [repoMissing, setRepoMissing] = useState(false);
  const [repoName, setRepoName] = useState<string | null>(null);
  const [error, setError] = useState<OnboardingApiError | null>(null);

  const applyConnection = (account: string, missingRepo: boolean, repository: string): void => {
    setAccountName(account);
    setRepoMissing(missingRepo);
    setRepoName(repository);
    setUiStatus("success");
    setError(null);
  };

  const handleConnect = async (): Promise<void> => {
    onConnect();
    setUiStatus("in_progress");
    setError(null);

    try {
      const result = await connectWithDeviceFlow();
      applyConnection(result.accountName, result.missingRepo, result.repositoryName);
    } catch (err) {
      setUiStatus("failed");
      setError(err as OnboardingApiError);
    }
  };

  const handleRetry = async (): Promise<void> => {
    setUiStatus("in_progress");
    setError(null);

    try {
      const result = await retryGitHubConnection();
      applyConnection(result.accountName, result.missingRepo, result.repositoryName);
    } catch (err) {
      setUiStatus("failed");
      setError(err as OnboardingApiError);
    }
  };

  const handleCreateRepo = async (): Promise<void> => {
    setUiStatus("in_progress");
    setError(null);

    try {
      const created = await createPrivateRepo(repoName ?? "vaultcut-backups");
      setRepoName(created.repositoryName);
      setRepoMissing(false);
      setUiStatus("success");
    } catch (err) {
      setUiStatus("failed");
      setError(err as OnboardingApiError);
    }
  };

  return (
    <section aria-label="GitHub Connection Step">
      <h2>Connect GitHub</h2>
      <p>Connect your GitHub account so VaultCut can safely sync your protected history in the app.</p>
      <p>
        Status: <strong>{uiStatus}</strong>
      </p>

      <button type="button" onClick={() => void handleConnect()} disabled={uiStatus === "in_progress"}>
        Connect GitHub
      </button>

      {accountName ? <p>Connected as {accountName}</p> : null}
      {repoMissing ? (
        <p>Your backup repository is missing. Create a private repository with one click.</p>
      ) : null}
      {repoMissing ? (
        <button type="button" onClick={() => void handleCreateRepo()} disabled={uiStatus === "in_progress"}>
          Create private repository
        </button>
      ) : null}
      {repoName && !repoMissing ? <p>Private repository ready: {repoName}</p> : null}

      {error ? (
        <div role="alert">
          <p>{error.title}</p>
          <p>{error.message}</p>
          <p>{error.help}</p>
          {error.retryable ? (
            <button type="button" onClick={() => void handleRetry()} disabled={uiStatus === "in_progress"}>
              Retry
            </button>
          ) : null}
          {error.helpLink ? (
            <a href={error.helpLink} target="_blank" rel="noreferrer">
              Help
            </a>
          ) : null}
        </div>
      ) : null}
    </section>
  );
}
