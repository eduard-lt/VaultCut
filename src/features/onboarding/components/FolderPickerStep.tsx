import type { StepStatus } from "../types";

interface FolderPickerStepProps {
  status: StepStatus;
  selectedFolders: string[];
  onAddFolder: () => void;
}

export function FolderPickerStep({
  status,
  selectedFolders,
  onAddFolder
}: FolderPickerStepProps): JSX.Element {
  return (
    <section aria-label="Folder Selection Step">
      <h2>Select folders to protect</h2>
      <p>Choose the folders you want VaultCut to keep safe with automatic backups.</p>
      <p>
        Status: <strong>{status}</strong>
      </p>
      <button type="button" onClick={onAddFolder}>
        Add Folder
      </button>
      {selectedFolders.length === 0 ? (
        <p>No folders protected yet. Add a folder to start safeguarding your work.</p>
      ) : (
        <ul>
          {selectedFolders.map((folder) => (
            <li key={folder}>{folder}</li>
          ))}
        </ul>
      )}
    </section>
  );
}
