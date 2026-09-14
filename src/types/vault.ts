export type AppLanguage = "en" | "tr";
export type CopyableEntryField = "username" | "password" | "totp";
export type ShortcutFormField =
  | "usernameShortcut"
  | "passwordShortcut"
  | "totpShortcut"
  | "autotypeShortcut";

export interface EntryCopyFeedback {
  entryId: string;
  field: CopyableEntryField;
  sequence: number;
}

export interface VaultSettings {
  autoLockMinutes: number;
  clipboardClearSeconds: number;
  language: AppLanguage;
  autotypeDelayMs: number;
  autotypePressEnter: boolean;
}

export interface VaultEntry {
  id: string;
  service: string;
  logoId?: string;
  folderId?: string;
  username: string;
  usernameShortcut: string;
  password: string;
  passwordShortcut: string;
  totpSecret: string;
  totpShortcut: string;
  autotypeShortcut: string;
  url: string;
  notes: string;
  tags: string[];
  customLogoDataUrl?: string;
  favorite?: boolean;
  passwordHistory?: PasswordHistoryItem[];
  createdAt: string;
  updatedAt: string;
}

export interface PasswordHistoryItem {
  password: string;
  changedAt: string;
}

export interface TrashItem {
  entry: VaultEntry;
  deletedAt: string;
  previousIndex: number;
}

export interface VaultFolder {
  id: string;
  name: string;
  logoId?: string;
  createdAt: string;
  updatedAt: string;
}

export interface VaultPayload {
  schemaVersion?: number;
  entries: VaultEntry[];
  folders: VaultFolder[];
  trash?: TrashItem[];
  settings: VaultSettings;
  createdAt: string;
  updatedAt: string;
}

export interface ExportEntriesResult {
  completed: boolean;
  error?: string;
}

export interface ImportSummary {
  added: number;
  updated: number;
  foldersAdded: number;
  skipped?: number;
}

export interface ImportEntriesResult {
  completed: boolean;
  payload?: VaultPayload;
  summary?: ImportSummary;
  unencrypted?: boolean;
  error?: string;
}

export interface AppStatus {
  vaultExists: boolean;
  isUnlocked: boolean;
  defaultAutoLockMinutes: number;
  storagePath?: string;
}

export interface EntryFormValues {
  id?: string;
  service: string;
  logoId: string;
  folderId: string;
  username: string;
  usernameShortcut: string;
  password: string;
  passwordShortcut: string;
  totpSecret: string;
  totpShortcut: string;
  autotypeShortcut: string;
  url: string;
  notes: string;
  tags: string;
  customLogoDataUrl: string;
  favorite: boolean;
}

export interface EntryMutationInput {
  id?: string;
  service: string;
  logoId?: string;
  folderId?: string;
  username: string;
  usernameShortcut: string;
  password: string;
  passwordShortcut: string;
  totpSecret: string;
  totpShortcut: string;
  autotypeShortcut: string;
  url: string;
  notes: string;
  tags: string[];
  customLogoDataUrl?: string;
  favorite?: boolean;
}

export interface FolderMutationInput {
  id?: string;
  name: string;
  logoId?: string;
}

export interface MasterPasswordChangeInput {
  currentPassword: string;
  nextPassword: string;
}

export interface PasswordGeneratorOptions {
  length: number;
  uppercase: boolean;
  lowercase: boolean;
  numbers: boolean;
  symbols: boolean;
}
