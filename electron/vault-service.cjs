const fs = require("node:fs/promises");
const path = require("node:path");
const crypto = require("node:crypto");

const { clipboard } = require("electron");
const totp = require("./totp.cjs");
const autotype = require("./autotype.cjs");
const importAdapters = require("./import-adapters.cjs");

const DEFAULT_SETTINGS = {
  autoLockMinutes: 5,
  clipboardClearSeconds: 30,
  language: "en",
  autotypeDelayMs: 500,
  autotypePressEnter: false,
};
const PAYLOAD_SCHEMA_VERSION = 2;
const AUTOTYPE_DELAYS = new Set([250, 500, 1000, 2000]);
const CUSTOM_LOGO_MAX_CHARS = 90_000;
const MAX_VAULT_IMPORT_BYTES = 10 * 1024 * 1024;
const CLIPBOARD_MAX_CHARS = 100_000;
const SAFE_KDF_COSTS = new Set([16_384, 32_768, 65_536]);
const PASSWORD_HISTORY_MAX = 20;
const TRASH_MAX_ITEMS = 100;
const TRASH_MAX_AGE_MS = 30 * 24 * 60 * 60 * 1000;

const VERIFY_TOKEN = Buffer.from("passworder:master-key-check:v1", "utf8");
const KEY_LENGTH = 32;
const NONCE_LENGTH = 12;
const EXPORT_TYPE = "passworder.entries.export";
const EXPORT_VERSION = 2;
const EXPORT_LEGACY_VERSION = 1;
const MIN_NEW_PASSWORD_LENGTH = 8;
const SHORTCUT_MODIFIER_ORDER = ["Command", "Control", "Alt", "Shift"];
const SHORTCUT_MODIFIER_ALIASES = new Map([
  ["cmd", "Command"],
  ["command", "Command"],
  ["meta", "Command"],
  ["super", "Command"],
  ["ctrl", "Control"],
  ["control", "Control"],
  ["alt", "Alt"],
  ["option", "Alt"],
  ["shift", "Shift"],
]);
const SHORTCUT_KEY_ALIASES = new Map([
  ["esc", "Escape"],
  ["escape", "Escape"],
  ["return", "Enter"],
  ["enter", "Enter"],
  ["space", "Space"],
  ["spacebar", "Space"],
  ["tab", "Tab"],
  ["backspace", "Backspace"],
  ["delete", "Delete"],
  ["del", "Delete"],
  ["insert", "Insert"],
  ["ins", "Insert"],
  ["home", "Home"],
  ["end", "End"],
  ["pageup", "PageUp"],
  ["pagedown", "PageDown"],
  ["up", "Up"],
  ["down", "Down"],
  ["left", "Left"],
  ["right", "Right"],
  ["arrowup", "Up"],
  ["arrowdown", "Down"],
  ["arrowleft", "Left"],
  ["arrowright", "Right"],
  ["capslock", "Capslock"],
  ["numlock", "Numlock"],
  ["scrolllock", "Scrolllock"],
  ["printscreen", "PrintScreen"],
  ["space", "Space"],
  ["comma", "Comma"],
  [",", "Comma"],
  ["period", "Period"],
  [".", "Period"],
  ["slash", "Slash"],
  ["/", "Slash"],
  ["backslash", "Backslash"],
  ["\\", "Backslash"],
  ["minus", "Minus"],
  ["-", "Minus"],
  ["equal", "Equal"],
  ["=", "Equal"],
  ["semicolon", "Semicolon"],
  [";", "Semicolon"],
  ["quote", "Quote"],
  ["'", "Quote"],
  ["backquote", "Backquote"],
  ["`", "Backquote"],
  ["bracketleft", "BracketLeft"],
  ["[", "BracketLeft"],
  ["bracketright", "BracketRight"],
  ["]", "BracketRight"],
]);
const SHORTCUT_MOUSE_ALIASES = new Map([
  ["mousemiddle", "MouseMiddle"],
  ["middlemouse", "MouseMiddle"],
  ["middleclick", "MouseMiddle"],
  ["mouse3", "MouseMiddle"],
  ["button1", "MouseMiddle"],
  ["mouseback", "MouseBack"],
  ["backmouse", "MouseBack"],
  ["backbutton", "MouseBack"],
  ["mouse4", "MouseBack"],
  ["button3", "MouseBack"],
  ["mouseforward", "MouseForward"],
  ["forwardmouse", "MouseForward"],
  ["forwardbutton", "MouseForward"],
  ["mouse5", "MouseForward"],
  ["button4", "MouseForward"],
]);
const RESERVED_SHORTCUT_KEYS = new Set([
  "Escape",
  "Enter",
  "Tab",
  "Space",
  "Backspace",
  "Delete",
]);

let session = null;
let clipboardClearToken = 0;

function isoNow() {
  return new Date().toISOString();
}

function normalizeSettings(settings = {}) {
  const autotypeDelayMs = Number(settings.autotypeDelayMs);
  return {
    autoLockMinutes: Math.min(120, Math.max(1, Number(settings.autoLockMinutes) || 5)),
    clipboardClearSeconds: Math.min(
      180,
      Math.max(5, Number(settings.clipboardClearSeconds) || 30),
    ),
    language: settings.language === "tr" ? "tr" : "en",
    autotypeDelayMs: AUTOTYPE_DELAYS.has(autotypeDelayMs) ? autotypeDelayMs : 500,
    autotypePressEnter: Boolean(settings.autotypePressEnter),
  };
}

function normalizePayload(payload) {
  const folders = normalizeFolders(payload?.folders);
  const folderIds = new Set(folders.map((folder) => folder.id));
  const entries = Array.isArray(payload?.entries)
    ? payload.entries.map((entry) => normalizeStoredEntry(entry, folderIds))
    : [];
  const activeIds = new Set(entries.map((entry) => entry.id));
  const trash = normalizeTrash(payload?.trash, folderIds).filter(
    (item) => !activeIds.has(item.entry.id),
  );

  return {
    schemaVersion: PAYLOAD_SCHEMA_VERSION,
    entries,
    folders,
    trash,
    settings: normalizeSettings(payload?.settings),
    createdAt: typeof payload?.createdAt === "string" ? payload.createdAt : isoNow(),
    updatedAt: typeof payload?.updatedAt === "string" ? payload.updatedAt : isoNow(),
  };
}

function createEmptyPayload() {
  const now = isoNow();
  return {
    schemaVersion: PAYLOAD_SCHEMA_VERSION,
    entries: [],
    folders: [],
    trash: [],
    settings: normalizeSettings(DEFAULT_SETTINGS),
    createdAt: now,
    updatedAt: now,
  };
}

function randomBase64(size) {
  return crypto.randomBytes(size).toString("base64");
}

function isSafeKdfConfig(value) {
  if (!value || typeof value !== "object" || value.algorithm !== "scrypt") {
    return false;
  }

  if (typeof value.saltB64 !== "string") {
    return false;
  }

  let salt;
  try {
    salt = Buffer.from(value.saltB64, "base64");
  } catch {
    return false;
  }

  if (salt.length < 16 || salt.length > 64) {
    return false;
  }

  return (
    SAFE_KDF_COSTS.has(value.cost) &&
    value.blockSize === 8 &&
    value.parallelization === 1 &&
    value.keyLength === KEY_LENGTH
  );
}

function deriveKey(masterPassword, kdf) {
  if (!isSafeKdfConfig(kdf)) {
    throw new Error("errors.masterPasswordInvalid");
  }

  return crypto.scryptSync(masterPassword, Buffer.from(kdf.saltB64, "base64"), kdf.keyLength, {
    N: kdf.cost,
    r: kdf.blockSize,
    p: kdf.parallelization,
    maxmem: 256 * 1024 * 1024,
  });
}

function createKdfConfig() {
  return {
    algorithm: "scrypt",
    cost: 32768,
    blockSize: 8,
    parallelization: 1,
    keyLength: KEY_LENGTH,
    saltB64: randomBase64(32),
  };
}

function encryptBytes(key, plaintext) {
  const nonce = crypto.randomBytes(NONCE_LENGTH);
  const cipher = crypto.createCipheriv("aes-256-gcm", key, nonce);
  const ciphertext = Buffer.concat([cipher.update(plaintext), cipher.final()]);
  const tag = cipher.getAuthTag();

  return {
    nonceB64: nonce.toString("base64"),
    ciphertextB64: ciphertext.toString("base64"),
    authTagB64: tag.toString("base64"),
  };
}

function decryptBytes(key, encryptedBlob) {
  const decipher = crypto.createDecipheriv(
    "aes-256-gcm",
    key,
    Buffer.from(encryptedBlob.nonceB64, "base64"),
  );
  decipher.setAuthTag(Buffer.from(encryptedBlob.authTagB64, "base64"));

  return Buffer.concat([
    decipher.update(Buffer.from(encryptedBlob.ciphertextB64, "base64")),
    decipher.final(),
  ]);
}

function encryptJson(key, value) {
  return encryptBytes(key, Buffer.from(JSON.stringify(value), "utf8"));
}

function decryptJson(key, value) {
  return JSON.parse(decryptBytes(key, value).toString("utf8"));
}

async function ensureDirectory(storagePath) {
  await fs.mkdir(path.dirname(storagePath), { recursive: true });
}

async function writeVaultFile(storagePath, fileContent) {
  await ensureDirectory(storagePath);
  const temporaryPath = `${storagePath}.tmp`;
  await fs.writeFile(temporaryPath, JSON.stringify(fileContent, null, 2), "utf8");

  try {
    await fs.unlink(storagePath);
  } catch (error) {
    if (error && error.code !== "ENOENT") {
      throw error;
    }
  }

  await fs.rename(temporaryPath, storagePath);
}

async function readVaultFile(storagePath) {
  const content = await fs.readFile(storagePath, "utf8");
  return JSON.parse(content);
}

function createSession(key, payload) {
  return {
    key: Buffer.from(key),
    payload: normalizePayload(payload),
  };
}

function clearSession() {
  if (session?.key) {
    session.key.fill(0);
  }
  session = null;
}

function ensureUnlockedSession() {
  if (!session) {
    throw new Error("errors.vaultLocked");
  }

  return session;
}

function normalizeTags(tags) {
  return tags.map((tag) => tag.trim()).filter(Boolean);
}

function normalizeLogoId(logoId) {
  if (typeof logoId !== "string") {
    return undefined;
  }

  const trimmedLogoId = logoId.trim();
  return trimmedLogoId || undefined;
}

function normalizeStoredTotpSecret(value) {
  try {
    return totp.parseTotpInput(value).secret;
  } catch {
    return "";
  }
}

function parseTotpSecretInput(value) {
  try {
    return totp.parseTotpInput(value).secret;
  } catch (error) {
    if (error instanceof Error && error.message.startsWith("errors.")) {
      throw error;
    }

    throw new Error("errors.totpSecretInvalid");
  }
}

function normalizePasswordHistory(value) {
  if (!Array.isArray(value)) {
    return [];
  }

  const history = [];
  for (const item of value) {
    if (typeof item?.password !== "string" || !item.password) {
      continue;
    }

    history.push({
      password: item.password,
      changedAt: typeof item.changedAt === "string" ? item.changedAt : isoNow(),
    });

    if (history.length >= PASSWORD_HISTORY_MAX) {
      break;
    }
  }

  return history;
}

function pushPasswordHistory(existingHistory, previousPassword, changedAt, nextPassword) {
  if (!previousPassword) {
    return normalizePasswordHistory(existingHistory);
  }

  const history = normalizePasswordHistory(existingHistory).filter(
    (item) => item.password !== previousPassword && item.password !== nextPassword,
  );
  history.unshift({
    password: previousPassword,
    changedAt,
  });
  return history.slice(0, PASSWORD_HISTORY_MAX);
}

function prunePayloadTrash(payload) {
  const folders = Array.isArray(payload?.folders) ? payload.folders : [];
  const entries = Array.isArray(payload?.entries) ? payload.entries : [];
  const folderIds = new Set(folders.map((folder) => folder.id));
  const activeIds = new Set(entries.map((entry) => entry.id));
  payload.trash = normalizeTrash(payload?.trash, folderIds).filter(
    (item) => !activeIds.has(item.entry.id),
  );
}

function normalizeTrash(items, folderIds) {
  if (!Array.isArray(items)) {
    return [];
  }

  const now = Date.now();
  const seen = new Set();
  const trash = [];

  for (const item of items) {
    const entry = item?.entry;
    if (!entry || typeof entry.id !== "string" || !entry.id || seen.has(entry.id)) {
      continue;
    }

    const deletedAtMs = Date.parse(item.deletedAt);
    if (!Number.isFinite(deletedAtMs) || now - deletedAtMs > TRASH_MAX_AGE_MS) {
      continue;
    }

    seen.add(entry.id);
    trash.push({
      entry: normalizeStoredEntry(entry, folderIds),
      deletedAt: new Date(deletedAtMs).toISOString(),
      previousIndex: Number.isInteger(item.previousIndex) ? Math.max(0, item.previousIndex) : 0,
    });

    if (trash.length >= TRASH_MAX_ITEMS) {
      break;
    }
  }

  return trash;
}

function shortcutsConflict(entry, entries) {
  const used = new Set();
  for (const candidate of entries) {
    for (const shortcut of collectEntryShortcuts(candidate)) {
      if (shortcut) {
        used.add(shortcut);
      }
    }
  }

  const next = { ...entry };
  for (const field of ["usernameShortcut", "passwordShortcut", "totpShortcut", "autotypeShortcut"]) {
    if (next[field] && used.has(next[field])) {
      next[field] = "";
    }
  }
  return next;
}

function normalizeCustomLogoDataUrl(value) {
  if (typeof value !== "string") {
    return undefined;
  }

  const trimmed = value.trim();
  if (!trimmed) {
    return undefined;
  }

  if (trimmed.length > CUSTOM_LOGO_MAX_CHARS) {
    return undefined;
  }

  if (!/^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/]+=*$/.test(trimmed)) {
    return undefined;
  }

  return trimmed;
}

function normalizeFolderName(name) {
  return typeof name === "string" ? name.trim() : "";
}

function normalizeFolderNameKey(name) {
  return normalizeFolderName(name).toLocaleLowerCase("tr-TR");
}

function normalizeExistingFolderId(folderId, folderIds) {
  if (typeof folderId !== "string") {
    return undefined;
  }

  const trimmedFolderId = folderId.trim();
  return trimmedFolderId && folderIds.has(trimmedFolderId) ? trimmedFolderId : undefined;
}

function normalizeShortcutInput(value, { strict = false } = {}) {
  if (typeof value !== "string") {
    return "";
  }

  const trimmedValue = value.trim();
  if (!trimmedValue) {
    return "";
  }

  const mouseShortcut = normalizeMouseShortcut(trimmedValue);
  if (mouseShortcut) {
    return mouseShortcut;
  }

  const parts = trimmedValue
    .replace(/[()]/g, "")
    .split("+")
    .map((part) => part.trim())
    .filter(Boolean);
  const modifiers = new Set();
  let key = "";

  for (const part of parts) {
    const normalizedPart = part.toLocaleLowerCase("en-US").replace(/\s+/g, "");
    const modifier = SHORTCUT_MODIFIER_ALIASES.get(normalizedPart);

    if (modifier) {
      modifiers.add(modifier);
      continue;
    }

    if (key) {
      if (strict) {
        throw new Error("errors.shortcutInvalid");
      }

      return "";
    }

    key = normalizeShortcutKey(part);
  }

  if (!key || RESERVED_SHORTCUT_KEYS.has(key)) {
    if (strict) {
      throw new Error("errors.shortcutInvalid");
    }

    return "";
  }

  return [
    ...SHORTCUT_MODIFIER_ORDER.filter((modifier) => modifiers.has(modifier)),
    key,
  ].join("+");
}

function normalizeMouseShortcut(value) {
  const compactValue = String(value ?? "")
    .trim()
    .toLocaleLowerCase("en-US")
    .replace(/[\s+_-]+/g, "");

  return SHORTCUT_MOUSE_ALIASES.get(compactValue) ?? "";
}

function normalizeShortcutKey(value) {
  const trimmedValue = String(value ?? "").trim();
  const compactValue = trimmedValue.toLocaleLowerCase("en-US").replace(/\s+/g, "");
  const functionKeyMatch = compactValue.match(/^f([1-9]|1\d|2[0-4])$/);

  if (functionKeyMatch) {
    return `F${functionKeyMatch[1]}`;
  }

  if (/^[a-z]$/i.test(trimmedValue)) {
    return trimmedValue.toUpperCase();
  }

  if (/^\d$/.test(trimmedValue)) {
    return trimmedValue;
  }

  return SHORTCUT_KEY_ALIASES.get(compactValue) ?? "";
}

function isMouseShortcut(value) {
  return value === "MouseMiddle" || value === "MouseBack" || value === "MouseForward";
}

function readEntryShortcut(entry, field) {
  const directValue = entry?.[`${field}Shortcut`];
  const legacyValue = entry?.shortcuts?.[field];

  return normalizeShortcutInput(directValue ?? legacyValue);
}

function collectEntryShortcuts(entry) {
  return [
    entry.usernameShortcut,
    entry.passwordShortcut,
    entry.totpShortcut,
    entry.autotypeShortcut,
  ];
}

function validateShortcutAssignments(entries) {
  const shortcuts = new Set();

  for (const entry of entries) {
    for (const shortcut of collectEntryShortcuts(entry)) {
      if (!shortcut) {
        continue;
      }

      if (shortcuts.has(shortcut)) {
        throw new Error("errors.shortcutDuplicate");
      }

      shortcuts.add(shortcut);
    }
  }
}

function normalizeFolders(folders) {
  if (!Array.isArray(folders)) {
    return [];
  }

  const now = isoNow();
  const usedIds = new Set();
  const usedNames = new Set();
  const normalizedFolders = [];

  for (const folder of folders) {
    const name = normalizeFolderName(folder?.name);
    const nameKey = normalizeFolderNameKey(name);

    if (!name || usedNames.has(nameKey)) {
      continue;
    }

    let id = typeof folder?.id === "string" && folder.id.trim()
      ? folder.id.trim()
      : crypto.randomUUID();

    while (usedIds.has(id)) {
      id = crypto.randomUUID();
    }

    usedIds.add(id);
    usedNames.add(nameKey);
    normalizedFolders.push({
      id,
      name,
      logoId: normalizeLogoId(folder?.logoId),
      createdAt: typeof folder?.createdAt === "string" ? folder.createdAt : now,
      updatedAt: typeof folder?.updatedAt === "string" ? folder.updatedAt : now,
    });
  }

  return normalizedFolders;
}

function normalizeStoredEntry(entry, folderIds) {
  const now = isoNow();
  const folderId = normalizeExistingFolderId(entry?.folderId, folderIds);

  return {
    id: typeof entry?.id === "string" && entry.id ? entry.id : crypto.randomUUID(),
    service: typeof entry?.service === "string" ? entry.service : "",
    logoId: normalizeLogoId(entry?.logoId),
    folderId,
    username: typeof entry?.username === "string" ? entry.username : "",
    usernameShortcut: readEntryShortcut(entry, "username"),
    password: typeof entry?.password === "string" ? entry.password : "",
    passwordShortcut: readEntryShortcut(entry, "password"),
    totpSecret: normalizeStoredTotpSecret(entry?.totpSecret),
    totpShortcut: normalizeShortcutInput(entry?.totpShortcut),
    autotypeShortcut: normalizeShortcutInput(entry?.autotypeShortcut),
    url: typeof entry?.url === "string" ? entry.url : "",
    notes: typeof entry?.notes === "string" ? entry.notes : "",
    tags: Array.isArray(entry?.tags) ? normalizeTags(entry.tags) : [],
    customLogoDataUrl: normalizeCustomLogoDataUrl(entry?.customLogoDataUrl),
    favorite: Boolean(entry?.favorite),
    passwordHistory: normalizePasswordHistory(entry?.passwordHistory),
    createdAt: typeof entry?.createdAt === "string" ? entry.createdAt : now,
    updatedAt: typeof entry?.updatedAt === "string" ? entry.updatedAt : now,
  };
}

function cloneEntry(entry) {
  return {
    id: entry.id,
    service: entry.service,
    logoId: normalizeLogoId(entry.logoId),
    folderId: entry.folderId,
    username: entry.username,
    usernameShortcut: entry.usernameShortcut,
    password: entry.password,
    passwordShortcut: entry.passwordShortcut,
    totpSecret: entry.totpSecret,
    totpShortcut: entry.totpShortcut,
    autotypeShortcut: entry.autotypeShortcut,
    url: entry.url,
    notes: entry.notes,
    tags: [...entry.tags],
    customLogoDataUrl: normalizeCustomLogoDataUrl(entry.customLogoDataUrl),
    favorite: Boolean(entry.favorite),
    passwordHistory: normalizePasswordHistory(entry.passwordHistory),
    createdAt: entry.createdAt,
    updatedAt: entry.updatedAt,
  };
}

function cloneFolder(folder) {
  return {
    id: folder.id,
    name: folder.name,
    logoId: normalizeLogoId(folder.logoId),
    createdAt: folder.createdAt,
    updatedAt: folder.updatedAt,
  };
}

function validateMasterPassword(masterPassword) {
  if (!masterPassword || masterPassword.trim().length < MIN_NEW_PASSWORD_LENGTH) {
    throw new Error("errors.masterPasswordTooShort");
  }
}

async function verifyCurrentMasterPassword(storagePath, masterPassword) {
  ensureUnlockedSession();

  if (!masterPassword || !String(masterPassword).trim()) {
    throw new Error("errors.currentPasswordRequired");
  }

  const vaultFile = await readVaultFile(storagePath);
  const key = deriveKey(String(masterPassword), vaultFile.kdf);

  try {
    if (!verifyMasterPassword(key, vaultFile.verification)) {
      throw new Error("errors.masterPasswordInvalid");
    }
  } finally {
    key.fill(0);
  }
}

function verifyMasterPassword(key, verificationBlob) {
  try {
    const verification = decryptBytes(key, verificationBlob);
    return crypto.timingSafeEqual(verification, VERIFY_TOKEN);
  } catch {
    return false;
  }
}

function validateEntryInput(input) {
  if (!input.service?.trim()) {
    throw new Error("errors.entryServiceRequired");
  }

  if (!input.password) {
    throw new Error("errors.entryPasswordRequired");
  }
}

function validateFolderInput(input) {
  if (!normalizeFolderName(input?.name)) {
    throw new Error("errors.folderNameRequired");
  }
}

function ensureFolderNameAvailable(folders, name, ignoredFolderId) {
  const nameKey = normalizeFolderNameKey(name);
  const nameExists = folders.some(
    (folder) =>
      folder.id !== ignoredFolderId && normalizeFolderNameKey(folder.name) === nameKey,
  );

  if (nameExists) {
    throw new Error("errors.folderNameDuplicate");
  }
}

function validateEntryOrder(entryIds, entries) {
  if (!Array.isArray(entryIds) || entryIds.length !== entries.length) {
    throw new Error("errors.unexpected");
  }

  const currentIds = new Set(entries.map((entry) => entry.id));
  if (currentIds.size !== entryIds.length) {
    throw new Error("errors.unexpected");
  }

  for (const entryId of entryIds) {
    if (typeof entryId !== "string" || !currentIds.has(entryId)) {
      throw new Error("errors.unexpected");
    }
  }
}

function validateFolderOrder(folderIds, folders) {
  if (!Array.isArray(folderIds) || folderIds.length !== folders.length) {
    throw new Error("errors.unexpected");
  }

  const currentIds = new Set(folders.map((folder) => folder.id));
  if (currentIds.size !== folderIds.length) {
    throw new Error("errors.unexpected");
  }

  for (const folderId of folderIds) {
    if (typeof folderId !== "string" || !currentIds.has(folderId)) {
      throw new Error("errors.unexpected");
    }
  }
}

function normalizeImportedFolder(folder) {
  if (!folder || typeof folder !== "object") {
    throw new Error("errors.importFileInvalid");
  }

  const name = normalizeFolderName(folder.name);
  if (!name) {
    throw new Error("errors.importFileInvalid");
  }

  const now = isoNow();

  return {
    id: typeof folder.id === "string" && folder.id ? folder.id : crypto.randomUUID(),
    name,
    logoId: normalizeLogoId(folder.logoId),
    createdAt: typeof folder.createdAt === "string" ? folder.createdAt : now,
    updatedAt: typeof folder.updatedAt === "string" ? folder.updatedAt : now,
  };
}

function normalizeImportedEntry(entry, folderIds) {
  if (!entry || typeof entry !== "object") {
    throw new Error("errors.importFileInvalid");
  }

  const service = typeof entry.service === "string" ? entry.service.trim() : "";
  const password = typeof entry.password === "string" ? entry.password : "";

  if (!service || !password) {
    throw new Error("errors.importFileInvalid");
  }

  const now = isoNow();

  return {
    id: typeof entry.id === "string" && entry.id ? entry.id : crypto.randomUUID(),
    service,
    logoId: normalizeLogoId(entry.logoId),
    folderId: normalizeExistingFolderId(entry.folderId, folderIds),
    username: typeof entry.username === "string" ? entry.username.trim() : "",
    usernameShortcut: readEntryShortcut(entry, "username"),
    password,
    passwordShortcut: readEntryShortcut(entry, "password"),
    totpSecret: normalizeStoredTotpSecret(entry.totpSecret),
    totpShortcut: normalizeShortcutInput(entry.totpShortcut),
    autotypeShortcut: normalizeShortcutInput(entry.autotypeShortcut),
    url: typeof entry.url === "string" ? entry.url.trim() : "",
    notes: typeof entry.notes === "string" ? entry.notes.trim() : "",
    tags: Array.isArray(entry.tags) ? normalizeTags(entry.tags) : [],
    customLogoDataUrl: normalizeCustomLogoDataUrl(entry.customLogoDataUrl),
    favorite: Boolean(entry.favorite),
    passwordHistory: normalizePasswordHistory(entry.passwordHistory),
    createdAt: typeof entry.createdAt === "string" ? entry.createdAt : now,
    updatedAt: typeof entry.updatedAt === "string" ? entry.updatedAt : now,
  };
}

function isEncryptedExportBlob(value) {
  return (
    value &&
    typeof value === "object" &&
    typeof value.nonceB64 === "string" &&
    typeof value.ciphertextB64 === "string" &&
    typeof value.authTagB64 === "string"
  );
}

function isExportKdfConfig(value) {
  return isSafeKdfConfig(value);
}

function normalizeImportPayload(rawPayload) {
  if (!rawPayload || typeof rawPayload !== "object" || !Array.isArray(rawPayload.entries)) {
    throw new Error("errors.importFileInvalid");
  }

  const folders = Array.isArray(rawPayload.folders)
    ? normalizeFolders(rawPayload.folders.map((folder) => normalizeImportedFolder(folder)))
    : [];
  const folderIds = new Set(folders.map((folder) => folder.id));

  return {
    entries: rawPayload.entries.map((entry) => normalizeImportedEntry(entry, folderIds)),
    folders,
    trash: normalizeTrash(rawPayload.trash, folderIds),
  };
}

function parseLegacyImportFile(parsed) {
  return normalizeImportPayload(parsed);
}

function parseEncryptedImportFile(parsed, password) {
  if (!password || !password.trim()) {
    throw new Error("errors.exportPasswordRequired");
  }

  if (
    !isExportKdfConfig(parsed.kdf) ||
    parsed.cipher !== "aes-256-gcm" ||
    !isEncryptedExportBlob(parsed.verification) ||
    !isEncryptedExportBlob(parsed.payload)
  ) {
    throw new Error("errors.importFileInvalid");
  }

  const key = deriveKey(password, parsed.kdf);

  try {
    if (!verifyMasterPassword(key, parsed.verification)) {
      throw new Error("errors.exportPasswordInvalid");
    }

    const decryptedPayload = decryptJson(key, parsed.payload);
    return normalizeImportPayload(decryptedPayload);
  } catch (error) {
    if (error instanceof Error && error.message.startsWith("errors.")) {
      throw error;
    }

    throw new Error("errors.exportPasswordInvalid");
  } finally {
    key.fill(0);
  }
}

function parseImportFile(fileContent, password) {
  let parsed;

  try {
    parsed = JSON.parse(fileContent);
  } catch {
    throw new Error("errors.importFileInvalid");
  }

  if (parsed?.type !== EXPORT_TYPE) {
    throw new Error("errors.importFileInvalid");
  }

  if (parsed?.version === EXPORT_LEGACY_VERSION) {
    return {
      ...parseLegacyImportFile(parsed),
      unencrypted: true,
    };
  }

  if (parsed?.version === EXPORT_VERSION) {
    return {
      ...parseEncryptedImportFile(parsed, password),
      unencrypted: false,
    };
  }

  throw new Error("errors.importFileInvalid");
}

function resolveEntryFolderId(input, existingEntry, folderIds) {
  if (typeof input.folderId !== "string") {
    return existingEntry?.folderId;
  }

  const folderId = input.folderId.trim();
  if (!folderId) {
    return undefined;
  }

  if (!folderIds.has(folderId)) {
    throw new Error("errors.folderNotFound");
  }

  return folderId;
}

function buildEntry(input, existingEntry, folderIds) {
  const now = isoNow();
  const folderId = resolveEntryFolderId(input, existingEntry, folderIds);

  return {
    id: existingEntry?.id ?? crypto.randomUUID(),
    service: input.service.trim(),
    logoId: normalizeLogoId(input.logoId),
    folderId,
    username: input.username.trim(),
    usernameShortcut: normalizeShortcutInput(
      input.usernameShortcut ?? existingEntry?.usernameShortcut ?? "",
      { strict: true },
    ),
    password: input.password,
    passwordShortcut: normalizeShortcutInput(
      input.passwordShortcut ?? existingEntry?.passwordShortcut ?? "",
      { strict: true },
    ),
    totpSecret: parseTotpSecretInput(input.totpSecret ?? existingEntry?.totpSecret ?? ""),
    totpShortcut: normalizeShortcutInput(
      input.totpShortcut ?? existingEntry?.totpShortcut ?? "",
      { strict: true },
    ),
    autotypeShortcut: normalizeShortcutInput(
      input.autotypeShortcut ?? existingEntry?.autotypeShortcut ?? "",
      { strict: true },
    ),
    url: input.url.trim(),
    notes: input.notes.trim(),
    tags: normalizeTags(input.tags),
    customLogoDataUrl: normalizeCustomLogoDataUrl(
      input.customLogoDataUrl ?? existingEntry?.customLogoDataUrl,
    ),
    favorite:
      typeof input.favorite === "boolean"
        ? input.favorite
        : Boolean(existingEntry?.favorite),
    passwordHistory:
      existingEntry && input.password !== existingEntry.password
        ? pushPasswordHistory(
            existingEntry.passwordHistory,
            existingEntry.password,
            now,
            input.password,
          )
        : normalizePasswordHistory(existingEntry?.passwordHistory),
    createdAt: existingEntry?.createdAt ?? now,
    updatedAt: now,
  };
}

async function persistSession(storagePath) {
  const currentSession = ensureUnlockedSession();
  const vaultFile = await readVaultFile(storagePath);

  prunePayloadTrash(currentSession.payload);
  currentSession.payload.updatedAt = isoNow();
  currentSession.payload.settings = normalizeSettings(currentSession.payload.settings);
  vaultFile.vault = encryptJson(currentSession.key, currentSession.payload);
  vaultFile.updatedAt = currentSession.payload.updatedAt;

  await writeVaultFile(storagePath, vaultFile);
}

async function getStatus(storagePath) {
  let exists = true;

  try {
    await fs.access(storagePath);
  } catch {
    exists = false;
  }

  return {
    vaultExists: exists,
    isUnlocked: Boolean(session),
    defaultAutoLockMinutes: DEFAULT_SETTINGS.autoLockMinutes,
    storagePath,
  };
}

async function initializeVault(storagePath, masterPassword) {
  validateMasterPassword(masterPassword);

  try {
    await fs.access(storagePath);
    throw new Error("errors.vaultAlreadyExists");
  } catch (error) {
    if (error && error.message === "errors.vaultAlreadyExists") {
      throw error;
    }

    if (error && error.code !== "ENOENT") {
      throw error;
    }
  }

  const kdf = createKdfConfig();
  const key = deriveKey(masterPassword, kdf);
  const payload = createEmptyPayload();

  const vaultFile = {
    version: 1,
    kdf,
    cipher: "aes-256-gcm",
    verification: encryptBytes(key, VERIFY_TOKEN),
    vault: encryptJson(key, payload),
    updatedAt: payload.updatedAt,
  };

  await writeVaultFile(storagePath, vaultFile);
  clearSession();
  session = createSession(key, payload);
  key.fill(0);

  return payload;
}

async function unlockVault(storagePath, masterPassword) {
  const vaultFile = await readVaultFile(storagePath);
  if (!isSafeKdfConfig(vaultFile.kdf) || vaultFile.cipher !== "aes-256-gcm") {
    throw new Error("errors.masterPasswordInvalid");
  }

  const key = deriveKey(masterPassword, vaultFile.kdf);

  if (!verifyMasterPassword(key, vaultFile.verification)) {
    key.fill(0);
    throw new Error("errors.masterPasswordInvalid");
  }

  const payload = normalizePayload(decryptJson(key, vaultFile.vault));
  clearSession();
  session = createSession(key, payload);
  key.fill(0);

  return payload;
}

async function lockVault() {
  clearSession();
}

async function saveEntry(storagePath, input) {
  validateEntryInput(input);

  const currentSession = ensureUnlockedSession();
  const folderIds = new Set(currentSession.payload.folders.map((folder) => folder.id));
  const nextEntries = currentSession.payload.entries.slice();

  if (input.id) {
    const index = nextEntries.findIndex((entry) => entry.id === input.id);
    if (index === -1) {
      throw new Error("errors.entryNotFoundUpdate");
    }

    nextEntries[index] = buildEntry(
      input,
      nextEntries[index],
      folderIds,
    );
  } else {
    nextEntries.unshift(buildEntry(input, undefined, folderIds));
  }

  validateShortcutAssignments(nextEntries);
  currentSession.payload.entries = nextEntries;

  await persistSession(storagePath);
  return currentSession.payload;
}

async function createFolder(storagePath, input) {
  validateFolderInput(input);

  const currentSession = ensureUnlockedSession();
  const name = normalizeFolderName(input.name);
  ensureFolderNameAvailable(currentSession.payload.folders, name);

  const now = isoNow();
  currentSession.payload.folders.unshift({
    id: crypto.randomUUID(),
    name,
    logoId: normalizeLogoId(input.logoId),
    createdAt: now,
    updatedAt: now,
  });

  await persistSession(storagePath);
  return currentSession.payload;
}

async function updateFolder(storagePath, input) {
  validateFolderInput(input);

  const currentSession = ensureUnlockedSession();
  const folderId = typeof input?.id === "string" ? input.id.trim() : "";
  const folderIndex = currentSession.payload.folders.findIndex(
    (folder) => folder.id === folderId,
  );

  if (folderIndex === -1) {
    throw new Error("errors.folderNotFound");
  }

  const existingFolder = currentSession.payload.folders[folderIndex];
  const name = normalizeFolderName(input.name);
  ensureFolderNameAvailable(currentSession.payload.folders, name, existingFolder.id);

  currentSession.payload.folders[folderIndex] = {
    ...existingFolder,
    name,
    logoId: normalizeLogoId(input.logoId),
    updatedAt: isoNow(),
  };

  await persistSession(storagePath);
  return currentSession.payload;
}

async function deleteFolder(storagePath, id) {
  const currentSession = ensureUnlockedSession();
  const folderIndex = currentSession.payload.folders.findIndex(
    (folder) => folder.id === id,
  );

  if (folderIndex === -1) {
    throw new Error("errors.folderNotFound");
  }

  currentSession.payload.folders.splice(folderIndex, 1);
  currentSession.payload.entries = currentSession.payload.entries.map((entry) =>
    entry.folderId === id
      ? {
          ...entry,
          folderId: undefined,
          updatedAt: isoNow(),
        }
      : entry,
  );

  await persistSession(storagePath);
  return currentSession.payload;
}

function validateExportPassword(password) {
  if (!password || password.trim().length === 0) {
    throw new Error("errors.exportPasswordRequired");
  }

  if (password.length < MIN_NEW_PASSWORD_LENGTH) {
    throw new Error("errors.exportPasswordTooShort");
  }
}

async function exportEntries(storagePath, exportPath, password, masterPassword) {
  await verifyCurrentMasterPassword(storagePath, masterPassword);
  const currentSession = ensureUnlockedSession();
  validateExportPassword(password);

  const plainPayload = {
    folders: currentSession.payload.folders.map((folder) => cloneFolder(folder)),
    entries: currentSession.payload.entries.map((entry) => cloneEntry(entry)),
    trash: (currentSession.payload.trash ?? []).map((item) => ({
      entry: cloneEntry(item.entry),
      deletedAt: item.deletedAt,
      previousIndex: item.previousIndex,
    })),
  };

  const kdf = createKdfConfig();
  const key = deriveKey(password, kdf);

  try {
    const exportPayload = {
      type: EXPORT_TYPE,
      version: EXPORT_VERSION,
      app: "Passworder",
      exportedAt: isoNow(),
      kdf,
      cipher: "aes-256-gcm",
      verification: encryptBytes(key, VERIFY_TOKEN),
      payload: encryptJson(key, plainPayload),
    };

    await fs.writeFile(exportPath, JSON.stringify(exportPayload, null, 2), "utf8");
  } finally {
    key.fill(0);
  }
}

async function importEntries(storagePath, importPath, password, masterPassword) {
  await verifyCurrentMasterPassword(storagePath, masterPassword);
  const currentSession = ensureUnlockedSession();
  const importStat = await fs.stat(importPath);
  if (importStat.size > MAX_VAULT_IMPORT_BYTES) {
    throw new Error("errors.importTooLarge");
  }

  const fileContent = await fs.readFile(importPath, "utf8");
  if (Buffer.byteLength(fileContent, "utf8") > MAX_VAULT_IMPORT_BYTES) {
    throw new Error("errors.importTooLarge");
  }

  const importedPayload = parseImportFile(fileContent, password);
  const unencrypted = Boolean(importedPayload.unencrypted);
  let foldersAdded = 0;
  let added = 0;
  let updated = 0;
  const currentFolders = currentSession.payload.folders.slice();
  const folderIndexById = new Map(
    currentFolders.map((folder, index) => [folder.id, index]),
  );
  const folderIdByName = new Map(
    currentFolders.map((folder) => [normalizeFolderNameKey(folder.name), folder.id]),
  );
  const importedFolderIdMap = new Map();

  for (const importedFolder of importedPayload.folders) {
    const nameKey = normalizeFolderNameKey(importedFolder.name);
    const existingIdForName = folderIdByName.get(nameKey);

    if (existingIdForName && existingIdForName !== importedFolder.id) {
      importedFolderIdMap.set(importedFolder.id, existingIdForName);
      continue;
    }

    const existingIndex = folderIndexById.get(importedFolder.id);
    if (existingIndex === undefined) {
      currentFolders.push(importedFolder);
      folderIndexById.set(importedFolder.id, currentFolders.length - 1);
      folderIdByName.set(nameKey, importedFolder.id);
      foldersAdded += 1;
    } else {
      currentFolders[existingIndex] = importedFolder;
      folderIdByName.set(nameKey, importedFolder.id);
    }

    importedFolderIdMap.set(importedFolder.id, importedFolder.id);
  }

  const importedEntries = importedPayload.entries.map((entry) => ({
    ...entry,
    folderId: entry.folderId ? importedFolderIdMap.get(entry.folderId) : undefined,
  }));
  const currentEntries = currentSession.payload.entries.slice();
  const currentIndexById = new Map(
    currentEntries.map((entry, index) => [entry.id, index]),
  );

  for (const importedEntry of importedEntries) {
    const existingIndex = currentIndexById.get(importedEntry.id);

    if (existingIndex === undefined) {
      currentEntries.push(importedEntry);
      currentIndexById.set(importedEntry.id, currentEntries.length - 1);
      added += 1;
      continue;
    }

    currentEntries[existingIndex] = importedEntry;
    updated += 1;
  }

  validateShortcutAssignments(currentEntries);
  currentSession.payload.folders = currentFolders;
  currentSession.payload.entries = currentEntries;
  const liveIds = new Set(currentEntries.map((entry) => entry.id));
  const currentTrash = Array.isArray(currentSession.payload.trash)
    ? currentSession.payload.trash.slice()
    : [];
  for (const item of importedPayload.trash ?? []) {
    if (liveIds.has(item.entry.id)) {
      continue;
    }
    if (currentTrash.some((existing) => existing.entry.id === item.entry.id)) {
      continue;
    }
    currentTrash.push(item);
  }
  currentSession.payload.trash = currentTrash.slice(0, TRASH_MAX_ITEMS);

  await persistSession(storagePath);
  return {
    payload: currentSession.payload,
    summary: {
      added,
      updated,
      foldersAdded,
    },
    unencrypted,
  };
}

function entryDuplicateKey(entry) {
  return [entry.service, entry.username, entry.url, entry.password].join("\u0000");
}

async function importExternalEntries(storagePath, importPath, masterPassword) {
  await verifyCurrentMasterPassword(storagePath, masterPassword);
  const currentSession = ensureUnlockedSession();
  const importStat = await fs.stat(importPath);
  if (importStat.size > MAX_VAULT_IMPORT_BYTES) {
    throw new Error("errors.importTooLarge");
  }

  const fileContent = await fs.readFile(importPath, "utf8");
  const parsed = importAdapters.detectAndParseExternalImport(
    fileContent,
    path.basename(importPath),
  );

  const now = isoNow();
  const currentFolders = currentSession.payload.folders.slice();
  const folderIdByName = new Map(
    currentFolders.map((folder) => [normalizeFolderNameKey(folder.name), folder.id]),
  );
  const importedFolderIdMap = new Map();
  let foldersAdded = 0;

  for (const importedFolder of parsed.folders ?? []) {
    const name = normalizeFolderName(importedFolder.name);
    if (!name) {
      continue;
    }

    const nameKey = normalizeFolderNameKey(name);
    const existingId = folderIdByName.get(nameKey);
    if (existingId) {
      importedFolderIdMap.set(importedFolder.id, existingId);
      continue;
    }

    const id = crypto.randomUUID();
    currentFolders.push({
      id,
      name,
      createdAt: now,
      updatedAt: now,
    });
    folderIdByName.set(nameKey, id);
    importedFolderIdMap.set(importedFolder.id, id);
    foldersAdded += 1;
  }

  const folderIds = new Set(currentFolders.map((folder) => folder.id));
  const existingKeys = new Set(
    currentSession.payload.entries.map((entry) => entryDuplicateKey(entry)),
  );
  const currentEntries = currentSession.payload.entries.slice();
  let added = 0;
  let skipped = 0;

  for (const importedEntry of parsed.entries ?? []) {
    const nextEntry = normalizeImportedEntry(
      {
        ...importedEntry,
        id: crypto.randomUUID(),
        usernameShortcut: "",
        passwordShortcut: "",
        totpShortcut: "",
        autotypeShortcut: "",
        folderId: importedEntry.folderId
          ? importedFolderIdMap.get(importedEntry.folderId)
          : undefined,
      },
      folderIds,
    );

    const key = entryDuplicateKey(nextEntry);
    if (existingKeys.has(key)) {
      skipped += 1;
      continue;
    }

    existingKeys.add(key);
    currentEntries.push(nextEntry);
    added += 1;
  }

  validateShortcutAssignments(currentEntries);
  currentSession.payload.folders = currentFolders;
  currentSession.payload.entries = currentEntries;
  await persistSession(storagePath);

  return {
    payload: currentSession.payload,
    summary: {
      added,
      updated: 0,
      foldersAdded,
      skipped,
    },
  };
}

async function reorderEntries(storagePath, entryIds) {
  const currentSession = ensureUnlockedSession();
  validateEntryOrder(entryIds, currentSession.payload.entries);

  const entriesById = new Map(
    currentSession.payload.entries.map((entry) => [entry.id, entry]),
  );

  currentSession.payload.entries = entryIds.map((entryId) => entriesById.get(entryId));

  await persistSession(storagePath);
  return currentSession.payload;
}

async function reorderFolders(storagePath, folderIds) {
  const currentSession = ensureUnlockedSession();
  validateFolderOrder(folderIds, currentSession.payload.folders);

  const foldersById = new Map(
    currentSession.payload.folders.map((folder) => [folder.id, folder]),
  );

  currentSession.payload.folders = folderIds.map((folderId) => foldersById.get(folderId));

  await persistSession(storagePath);
  return currentSession.payload;
}

async function deleteEntry(storagePath, id) {
  const currentSession = ensureUnlockedSession();
  const index = currentSession.payload.entries.findIndex((entry) => entry.id === id);
  if (index === -1) {
    throw new Error("errors.entryNotFoundDelete");
  }

  const [removed] = currentSession.payload.entries.splice(index, 1);
  const trash = Array.isArray(currentSession.payload.trash)
    ? currentSession.payload.trash.filter((item) => item.entry.id !== id)
    : [];
  trash.unshift({
    entry: cloneEntry(removed),
    deletedAt: isoNow(),
    previousIndex: index,
  });
  currentSession.payload.trash = trash.slice(0, TRASH_MAX_ITEMS);

  await persistSession(storagePath);
  return currentSession.payload;
}

async function restoreEntry(storagePath, id) {
  const currentSession = ensureUnlockedSession();
  const trash = Array.isArray(currentSession.payload.trash)
    ? currentSession.payload.trash.slice()
    : [];
  const trashIndex = trash.findIndex((item) => item.entry.id === id);
  if (trashIndex === -1) {
    throw new Error("errors.entryNotFoundDelete");
  }

  if (currentSession.payload.entries.some((entry) => entry.id === id)) {
    throw new Error("errors.entryNotFoundDelete");
  }

  const [item] = trash.splice(trashIndex, 1);
  const folderIds = new Set(currentSession.payload.folders.map((folder) => folder.id));
  let restored = normalizeStoredEntry(item.entry, folderIds);
  restored = shortcutsConflict(restored, currentSession.payload.entries);

  const insertAt = Math.min(
    Math.max(0, item.previousIndex ?? 0),
    currentSession.payload.entries.length,
  );
  currentSession.payload.entries.splice(insertAt, 0, restored);
  validateShortcutAssignments(currentSession.payload.entries);
  currentSession.payload.trash = trash;

  await persistSession(storagePath);
  return currentSession.payload;
}

async function purgeTrashEntry(storagePath, id) {
  const currentSession = ensureUnlockedSession();
  const trash = Array.isArray(currentSession.payload.trash)
    ? currentSession.payload.trash
    : [];
  const nextTrash = trash.filter((item) => item.entry.id !== id);
  if (nextTrash.length === trash.length) {
    throw new Error("errors.entryNotFoundDelete");
  }

  currentSession.payload.trash = nextTrash;
  await persistSession(storagePath);
  return currentSession.payload;
}

async function emptyTrash(storagePath) {
  const currentSession = ensureUnlockedSession();
  currentSession.payload.trash = [];
  await persistSession(storagePath);
  return currentSession.payload;
}

async function updateSettings(storagePath, settings) {
  const currentSession = ensureUnlockedSession();
  currentSession.payload.settings = normalizeSettings({
    ...currentSession.payload.settings,
    ...settings,
  });

  await persistSession(storagePath);
  return currentSession.payload;
}

async function changeMasterPassword(storagePath, input) {
  const currentPassword =
    typeof input?.currentPassword === "string" ? input.currentPassword : "";
  const nextPassword = typeof input?.nextPassword === "string" ? input.nextPassword : "";

  if (!currentPassword.trim()) {
    throw new Error("errors.currentPasswordRequired");
  }

  if (!nextPassword.trim()) {
    throw new Error("errors.newMasterPasswordRequired");
  }

  validateMasterPassword(nextPassword);

  const currentSession = ensureUnlockedSession();
  const vaultFile = await readVaultFile(storagePath);
  const currentKey = deriveKey(currentPassword, vaultFile.kdf);

  if (!verifyMasterPassword(currentKey, vaultFile.verification)) {
    currentKey.fill(0);
    throw new Error("errors.masterPasswordInvalid");
  }

  currentSession.payload.updatedAt = isoNow();
  currentSession.payload.settings = normalizeSettings(currentSession.payload.settings);

  const nextKdf = createKdfConfig();
  const nextKey = deriveKey(nextPassword, nextKdf);

  vaultFile.kdf = nextKdf;
  vaultFile.verification = encryptBytes(nextKey, VERIFY_TOKEN);
  vaultFile.vault = encryptJson(nextKey, currentSession.payload);
  vaultFile.updatedAt = currentSession.payload.updatedAt;

  await writeVaultFile(storagePath, vaultFile);

  currentKey.fill(0);
  clearSession();
  session = createSession(nextKey, currentSession.payload);
  nextKey.fill(0);

  return currentSession.payload;
}

async function copyToClipboard(value, clearAfterSeconds) {
  if (typeof value !== "string" || !value || value.length > CLIPBOARD_MAX_CHARS) {
    throw new Error("errors.unexpected");
  }

  const token = ++clipboardClearToken;
  clipboard.writeText(value);

  let delaySeconds = Number(clearAfterSeconds);
  if (session) {
    delaySeconds = session.payload.settings.clipboardClearSeconds;
  }
  if (!Number.isFinite(delaySeconds)) {
    delaySeconds = 30;
  }
  delaySeconds = Math.min(180, Math.max(0, delaySeconds));
  const delayMs = delaySeconds * 1000;
  const timer = setTimeout(() => {
    if (token !== clipboardClearToken) {
      return;
    }

    if (clipboard.readText() === value) {
      clipboard.clear();
    }
  }, delayMs);

  timer.unref?.();
}

async function copyEntrySecret(entryId, field) {
  const currentSession = ensureUnlockedSession();
  const entry = currentSession.payload.entries.find((candidate) => candidate.id === entryId);

  if (!entry || (field !== "username" && field !== "password" && field !== "totp")) {
    throw new Error("errors.unexpected");
  }

  let value = "";
  if (field === "totp") {
    if (!entry.totpSecret) {
      return null;
    }

    value = totp.generateTotpCode(entry.totpSecret).code;
  } else {
    value = entry[field];
  }

  if (!value) {
    return null;
  }

  await copyToClipboard(value, currentSession.payload.settings.clipboardClearSeconds);
  return {
    entryId: entry.id,
    field,
  };
}

function assertUnlocked() {
  ensureUnlockedSession();
}

function getAutotypeJob(entryId) {
  const currentSession = ensureUnlockedSession();
  const entry = currentSession.payload.entries.find((candidate) => candidate.id === entryId);
  if (!entry) {
    throw new Error("errors.unexpected");
  }

  return {
    delayMs: currentSession.payload.settings.autotypeDelayMs,
    steps: autotype.buildAutotypeSequence(
      entry,
      currentSession.payload.settings.autotypePressEnter,
    ),
  };
}

function getShortcutAssignments() {
  if (!session) {
    return [];
  }

  return session.payload.entries.flatMap((entry) => {
    const assignments = [];

    if (entry.usernameShortcut) {
      assignments.push({
        accelerator: entry.usernameShortcut,
        entryId: entry.id,
        field: "username",
        kind: isMouseShortcut(entry.usernameShortcut) ? "mouse" : "keyboard",
      });
    }

    if (entry.passwordShortcut) {
      assignments.push({
        accelerator: entry.passwordShortcut,
        entryId: entry.id,
        field: "password",
        kind: isMouseShortcut(entry.passwordShortcut) ? "mouse" : "keyboard",
      });
    }

    if (entry.totpShortcut) {
      assignments.push({
        accelerator: entry.totpShortcut,
        entryId: entry.id,
        field: "totp",
        kind: isMouseShortcut(entry.totpShortcut) ? "mouse" : "keyboard",
      });
    }

    if (entry.autotypeShortcut) {
      assignments.push({
        accelerator: entry.autotypeShortcut,
        entryId: entry.id,
        field: "autotype",
        kind: isMouseShortcut(entry.autotypeShortcut) ? "mouse" : "keyboard",
      });
    }

    return assignments;
  });
}

module.exports = {
  getStatus,
  initializeVault,
  unlockVault,
  lockVault,
  saveEntry,
  createFolder,
  updateFolder,
  deleteFolder,
  exportEntries,
  importEntries,
  importExternalEntries,
  reorderEntries,
  reorderFolders,
  deleteEntry,
  restoreEntry,
  purgeTrashEntry,
  emptyTrash,
  updateSettings,
  changeMasterPassword,
  copyToClipboard,
  copyEntrySecret,
  getShortcutAssignments,
  assertUnlocked,
  getAutotypeJob,
  isMouseShortcut,
  isSafeKdfConfig,
  normalizeShortcutInput,
};
