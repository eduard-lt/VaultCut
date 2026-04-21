import type { SetupCheckId, StepStatus } from "../types";

const checkLabels: Record<SetupCheckId, string> = {
  folder_access: "Folder access",
  disk_space_hint: "Disk space",
  github_test_push: "GitHub test push"
};

interface SetupChecksStepProps {
  status: StepStatus;
  checks: Record<SetupCheckId, StepStatus>;
  canComplete: boolean;
  onRunChecks: () => void;
  onCompleteSetup: () => void;
}

export function SetupChecksStep({
  status,
  checks,
  canComplete,
  onRunChecks,
  onCompleteSetup
}: SetupChecksStepProps): JSX.Element {
  return (
    <section aria-label="Setup Checks Step">
      <h2>Run setup checks</h2>
      <p>We verify everything is ready before you finish setup.</p>
      <p>
        Status: <strong>{status}</strong>
      </p>

      <ul>
        {(Object.keys(checks) as SetupCheckId[]).map((check) => (
          <li key={check}>
            {checkLabels[check]}: <strong>{checks[check]}</strong>
          </li>
        ))}
      </ul>

      <button type="button" onClick={onRunChecks}>
        Run Checks
      </button>
      <button type="button" onClick={onCompleteSetup} disabled={!canComplete}>
        Complete Setup
      </button>
    </section>
  );
}
