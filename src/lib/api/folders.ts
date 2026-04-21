import type { OnboardingApiError } from "./github";

export interface FolderSelectionResult {
  path: string;
}

const DEFAULT_FOLDER_ERROR: OnboardingApiError = {
  title: "We couldn't finish that folder step yet",
  message: "Please check the selected folder and try again.",
  help: "Choose a folder you can access and that has enough free space for backups.",
  retryable: true
};

const sanitizeFolderErrorMessage = (error: unknown): string => {
  if (!error || typeof error !== "object" || !("message" in error)) {
    return DEFAULT_FOLDER_ERROR.message;
  }

  const rawMessage = String((error as { message: string }).message).trim();
  if (!rawMessage || rawMessage.toLowerCase().includes("trace")) {
    return DEFAULT_FOLDER_ERROR.message;
  }

  return rawMessage.length > 200 ? `${rawMessage.slice(0, 197)}...` : rawMessage;
};

const normalizeFolderError = (error: unknown, fallback: OnboardingApiError): OnboardingApiError => ({
  ...fallback,
  message: sanitizeFolderErrorMessage(error)
});

const invokeCommand = async <T>(command: string, payload?: Record<string, unknown>): Promise<T> => {
  const tauriCore = (globalThis as { __TAURI_INVOKE__?: <R>(cmd: string, args?: unknown) => Promise<R> })
    .__TAURI_INVOKE__;

  if (!tauriCore) {
    throw new Error("Desktop command bridge is not available yet.");
  }

  return tauriCore<T>(command, payload);
};

export async function openFolderPicker(): Promise<FolderSelectionResult> {
  try {
    return await invokeCommand<FolderSelectionResult>("folder_pick");
  } catch (error) {
    throw normalizeFolderError(error, DEFAULT_FOLDER_ERROR);
  }
}

export async function validateProtectedFolders(paths: string[]): Promise<{ invalidPaths: string[] }> {
  try {
    return await invokeCommand<{ invalidPaths: string[] }>("folder_validate_access", { paths });
  } catch (error) {
    throw normalizeFolderError(error, {
      title: "We couldn't validate your folders yet",
      message: "Please try running the folder check again.",
      help: "Make sure the selected folders still exist and your account has access.",
      retryable: true
    });
  }
}
