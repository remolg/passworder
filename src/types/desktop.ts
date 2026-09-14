import {
  AppStatus,
  EntryMutationInput,
  FolderMutationInput,
  ExportEntriesResult,
  ImportEntriesResult,
  MasterPasswordChangeInput,
  CopyableEntryField,
  VaultPayload,
  PasswordGeneratorOptions,
  VaultSettings,
} from "@/types/vault";

export interface AppUpdateInfo {
  updateAvailable: boolean;
  currentVersion: string;
  latestVersion?: string;
  releaseUrl: string;
  downloadUrl?: string;
  downloadName?: string;
}

export type UpdateDownloadStatus =
  | "idle"
  | "downloading"
  | "ready"
  | "installing"
  | "error";

export interface UpdateDownloadState {
  status: UpdateDownloadStatus;
  progress: number;
  latestVersion?: string;
  downloadName?: string;
  error?: string;
}

export type WindowAnchor =
  | "top-left"
  | "top-center"
  | "top-right"
  | "center-left"
  | "center"
  | "center-right"
  | "bottom-left"
  | "bottom-center"
  | "bottom-right";

export interface EntrySecretCopiedEvent {
  entryId: string;
  field: CopyableEntryField;
}

export interface DesktopVaultApi {
  getStatus: () => Promise<AppStatus>;
  initializeVault: (masterPassword: string) => Promise<VaultPayload>;
  unlockVault: (masterPassword: string) => Promise<VaultPayload>;
  lockVault: () => Promise<void>;
  saveEntry: (input: EntryMutationInput) => Promise<VaultPayload>;
  createFolder: (input: FolderMutationInput) => Promise<VaultPayload>;
  updateFolder: (input: FolderMutationInput) => Promise<VaultPayload>;
  deleteFolder: (id: string) => Promise<VaultPayload>;
  exportEntries: (
    password: string,
    masterPassword: string,
  ) => Promise<ExportEntriesResult>;
  importEntries: (
    password: string | undefined,
    masterPassword: string,
  ) => Promise<ImportEntriesResult>;
  importExternalEntries?: (masterPassword: string) => Promise<ImportEntriesResult>;
  revealStorage?: () => Promise<void>;
  reorderEntries: (entryIds: string[]) => Promise<VaultPayload>;
  reorderFolders: (folderIds: string[]) => Promise<VaultPayload>;
  deleteEntry: (id: string) => Promise<VaultPayload>;
  restoreEntry?: (id: string) => Promise<VaultPayload>;
  purgeTrashEntry?: (id: string) => Promise<VaultPayload>;
  emptyTrash?: () => Promise<VaultPayload>;
  updateSettings: (settings: VaultSettings) => Promise<VaultPayload>;
  changeMasterPassword: (input: MasterPasswordChangeInput) => Promise<VaultPayload>;
  copyToClipboard: (value: string, clearAfterSeconds: number) => Promise<void>;
  runAutotype?: (entryId: string) => Promise<void>;
  decodeTotpQrClipboard?: () => Promise<{
    secret?: string;
    error?: string;
    cancelled?: boolean;
  }>;
  decodeTotpQrFile?: () => Promise<{
    secret?: string;
    error?: string;
    cancelled?: boolean;
  }>;
  onEntrySecretCopied?: (
    callback: (event: EntrySecretCopiedEvent) => void,
  ) => number | null;
  offEntrySecretCopied?: (subscriptionId: number) => void;
  onRuntimeNotice?: (
    callback: (event: { key: string; tone?: "notice" | "error" }) => void,
  ) => number | null;
  offRuntimeNotice?: (subscriptionId: number) => void;
  onSessionLocked?: (callback: () => void) => number | null;
  offSessionLocked?: (subscriptionId: number) => void;
  setShortcutsSuspended?: (suspended: boolean) => Promise<void>;
  getUpdateInfo?: () => Promise<AppUpdateInfo>;
  getUpdateDownloadState?: () => Promise<UpdateDownloadState>;
  downloadUpdate?: () => Promise<UpdateDownloadState>;
  installUpdate?: () => Promise<UpdateDownloadState>;
  onUpdateDownloadProgress?: (
    callback: (state: UpdateDownloadState) => void,
  ) => number | null;
  offUpdateDownloadProgress?: (subscriptionId: number) => void;
  minimizeWindow: () => Promise<void>;
  closeWindow: () => Promise<void>;
  openExternalUrl: (url: string) => Promise<void>;
  getWindowAnchor?: () => Promise<WindowAnchor | null>;
  setWindowAnchor?: (anchor: WindowAnchor) => Promise<WindowAnchor>;
  onWindowAnchorChanged?: (
    callback: (anchor: WindowAnchor | null) => void,
  ) => number | null;
  offWindowAnchorChanged?: (subscriptionId: number) => void;
  getWindowLocked?: () => Promise<boolean>;
  setWindowLocked?: (locked: boolean) => Promise<boolean>;
  onWindowLockChanged?: (callback: (locked: boolean) => void) => number | null;
  offWindowLockChanged?: (subscriptionId: number) => void;
  getShowShortcut?: () => Promise<string>;
  setShowShortcut?: (shortcut: string) => Promise<string>;
  getDeveloperMode?: () => Promise<boolean>;
  setDeveloperMode?: (enabled: boolean) => Promise<boolean>;
  isDeveloperModeAvailable?: () => Promise<boolean>;
  getOpenAtLogin?: () => Promise<boolean>;
  setOpenAtLogin?: (enabled: boolean) => Promise<boolean>;
  setUiLanguage?: (language: "en" | "tr") => Promise<"en" | "tr">;
  getGeneratorOptions?: () => PasswordGeneratorOptions | null;
  setGeneratorOptions?: (options: PasswordGeneratorOptions) => PasswordGeneratorOptions;
}

declare global {
  interface Window {
    passworder?: DesktopVaultApi;
  }
}
