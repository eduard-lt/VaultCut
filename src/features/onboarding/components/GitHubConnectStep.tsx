import type { StepStatus } from "../types";

interface GitHubConnectStepProps {
  status: StepStatus;
  onConnect: () => void;
}

export function GitHubConnectStep({ status, onConnect }: GitHubConnectStepProps): JSX.Element {
  return (
    <section aria-label="GitHub Connection Step">
      <h2>Connect GitHub</h2>
      <p>Connect your GitHub account so VaultCut can safely sync your protected history.</p>
      <p>
        Status: <strong>{status}</strong>
      </p>
      <button type="button" onClick={onConnect}>
        Connect GitHub
      </button>
    </section>
  );
}
