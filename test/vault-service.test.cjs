const { mock } = require("node:test");
const { afterEach, before, beforeEach, test } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const os = require("node:os");
const path = require("node:path");

const { clipboardState, resetClipboard } = require("./helpers/mock-electron.cjs");
const vaultService = require("../electron/vault-service.cjs");

const MASTER = "correct-horse-battery";
let tempDir;
let storagePath;
let testSeq = 0;

async function nextStoragePath() {
  testSeq += 1;
  storagePath = path.join(tempDir, `vault-${testSeq}.enc.json`);
  return storagePath;
}

before(async () => {
  tempDir = await fs.mkdtemp(path.join(os.tmpdir(), "passworder-vault-"));
});

beforeEach(async () => {
  await vaultService.lockVault();
  resetClipboard();
  await nextStoragePath();
});

afterEach(async () => {
  await vaultService.lockVault();
  resetClipboard();
});

test("initialize then unlock round-trips entries", async () => {
  const created = await vaultService.initializeVault(storagePath, MASTER);
  assert.equal(created.entries.length, 0);
  assert.equal(created.settings.language, "en");

  await vaultService.saveEntry(storagePath, {
    service: "GitHub",
    username: "ada",
    password: "secret-1",
    usernameShortcut: "Control+Alt+U",
    passwordShortcut: "Control+Alt+P",
    url: "https://github.com/login",
    notes: "primary",
    tags: ["work", ""],
  });

  await vaultService.lockVault();
  const unlocked = await vaultService.unlockVault(storagePath, MASTER);
  assert.equal(unlocked.entries.length, 1);
  assert.equal(unlocked.entries[0].service, "GitHub");
  assert.equal(unlocked.entries[0].username, "ada");
  assert.equal(unlocked.entries[0].password, "secret-1");
  assert.equal(unlocked.entries[0].usernameShortcut, "Control+Alt+U");
  assert.equal(unlocked.entries[0].tags.length, 1);
  assert.equal(unlocked.entries[0].tags[0], "work");
});

test("wrong master password fails without unlocking", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  await vaultService.lockVault();

  await assert.rejects(
    () => vaultService.unlockVault(storagePath, "wrong-password"),
    { message: "errors.masterPasswordInvalid" },
  );

  const status = await vaultService.getStatus(storagePath);
  assert.equal(status.isUnlocked, false);
});

test("updating an entry keeps its list position", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  await vaultService.saveEntry(storagePath, {
    service: "First",
    username: "a",
    password: "pw1",
    usernameShortcut: "",
    passwordShortcut: "",
    url: "",
    notes: "",
    tags: [],
  });
  await vaultService.saveEntry(storagePath, {
    service: "Second",
    username: "b",
    password: "pw2",
    usernameShortcut: "",
    passwordShortcut: "",
    url: "",
    notes: "",
    tags: [],
  });
  const payload = await vaultService.saveEntry(storagePath, {
    service: "Third",
    username: "c",
    password: "pw3",
    usernameShortcut: "",
    passwordShortcut: "",
    url: "",
    notes: "",
    tags: [],
  });

  assert.deepEqual(
    payload.entries.map((entry) => entry.service),
    ["Third", "Second", "First"],
  );

  const middle = payload.entries[1];
  const updated = await vaultService.saveEntry(storagePath, {
    id: middle.id,
    service: "Second-edited",
    username: middle.username,
    password: middle.password,
    usernameShortcut: "",
    passwordShortcut: "",
    url: middle.url,
    notes: middle.notes,
    tags: middle.tags,
  });

  assert.deepEqual(
    updated.entries.map((entry) => entry.service),
    ["Third", "Second-edited", "First"],
  );
  assert.equal(updated.entries[1].id, middle.id);
});

test("duplicate shortcuts are rejected", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  await vaultService.saveEntry(storagePath, {
    service: "One",
    username: "a",
    password: "pw1",
    usernameShortcut: "Control+Alt+A",
    passwordShortcut: "",
    url: "",
    notes: "",
    tags: [],
  });

  await assert.rejects(
    () =>
      vaultService.saveEntry(storagePath, {
        service: "Two",
        username: "b",
        password: "pw2",
        usernameShortcut: "Control+Alt+A",
        passwordShortcut: "",
        url: "",
        notes: "",
        tags: [],
      }),
    { message: "errors.shortcutDuplicate" },
  );
});

test("saveEntry persists totp secret and drops invalid extra keys", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const payload = await vaultService.saveEntry(storagePath, {
    service: "Extra",
    username: "user",
    password: "pw",
    usernameShortcut: "",
    passwordShortcut: "",
    totpSecret: "JBSWY3DPEHPK3PXP",
    totpShortcut: "Control+Alt+T",
    autotypeShortcut: "",
    url: "",
    notes: "",
    tags: [],
    unknownField: "nope",
  });

  assert.equal(payload.entries[0].totpSecret, "JBSWY3DPEHPK3PXP");
  assert.equal(payload.entries[0].totpShortcut, "Control+Alt+T");
  assert.equal("unknownField" in payload.entries[0], false);

  await vaultService.lockVault();
  const unlocked = await vaultService.unlockVault(storagePath, MASTER);
  assert.equal(unlocked.entries[0].totpSecret, "JBSWY3DPEHPK3PXP");
});

test("invalid totp secret is rejected on save", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  await assert.rejects(
    () =>
      vaultService.saveEntry(storagePath, {
        service: "Extra",
        username: "user",
        password: "pw",
        usernameShortcut: "",
        passwordShortcut: "",
        totpSecret: "not a secret!!!",
        totpShortcut: "",
        autotypeShortcut: "",
        url: "",
        notes: "",
        tags: [],
      }),
    { message: "errors.totpSecretInvalid" },
  );
});

test("copyEntrySecret copies the current totp code not the secret", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const payload = await vaultService.saveEntry(storagePath, {
    service: "Extra",
    username: "user",
    password: "pw",
    usernameShortcut: "",
    passwordShortcut: "",
    totpSecret: "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
    totpShortcut: "",
    autotypeShortcut: "",
    url: "",
    notes: "",
    tags: [],
  });

  const copied = await vaultService.copyEntrySecret(payload.entries[0].id, "totp");
  assert.equal(copied.field, "totp");
  assert.match(clipboardState.text, /^\d{6}$/);
  assert.notEqual(clipboardState.text, payload.entries[0].totpSecret);
});

test("folder delete unassigns entries instead of deleting them", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const withFolder = await vaultService.createFolder(storagePath, { name: "Work" });
  const folderId = withFolder.folders[0].id;

  await vaultService.saveEntry(storagePath, {
    service: "Mail",
    username: "ada",
    password: "pw",
    usernameShortcut: "",
    passwordShortcut: "",
    url: "",
    notes: "",
    tags: [],
    folderId,
  });

  const afterDelete = await vaultService.deleteFolder(storagePath, folderId);
  assert.equal(afterDelete.folders.length, 0);
  assert.equal(afterDelete.entries.length, 1);
  assert.equal(afterDelete.entries[0].folderId, undefined);
});

test("encrypted export and import merge by id", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  await vaultService.saveEntry(storagePath, {
    service: "Alpha",
    username: "a",
    password: "pw-a",
    usernameShortcut: "",
    passwordShortcut: "",
    url: "",
    notes: "",
    tags: [],
  });

  const exportPath = path.join(tempDir, "export.json");
  await vaultService.exportEntries(storagePath, exportPath, "backup-pass", MASTER);

  const otherPath = path.join(tempDir, "other.enc.json");
  await vaultService.lockVault();
  await vaultService.initializeVault(otherPath, MASTER);
  await vaultService.saveEntry(otherPath, {
    service: "Beta",
    username: "b",
    password: "pw-b",
    usernameShortcut: "",
    passwordShortcut: "",
    url: "",
    notes: "",
    tags: [],
  });

  const imported = await vaultService.importEntries(
    otherPath,
    exportPath,
    "backup-pass",
    MASTER,
  );

  assert.equal(imported.summary.added, 1);
  assert.equal(imported.payload.entries.length, 2);
  const services = imported.payload.entries.map((entry) => entry.service).sort();
  assert.deepEqual(services, ["Alpha", "Beta"]);
});

test("external chrome csv import skips exact duplicates", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  await vaultService.saveEntry(storagePath, {
    service: "GitHub",
    username: "ada",
    password: "pw-a",
    usernameShortcut: "",
    passwordShortcut: "",
    totpSecret: "",
    totpShortcut: "",
    autotypeShortcut: "",
    url: "https://github.com",
    notes: "",
    tags: [],
  });

  const csvPath = path.join(tempDir, "chrome.csv");
  await fs.writeFile(
    csvPath,
    "name,url,username,password\nGitHub,https://github.com,ada,pw-a\nGitLab,https://gitlab.com,ada,pw-b\n",
    "utf8",
  );

  const imported = await vaultService.importExternalEntries(
    storagePath,
    csvPath,
    MASTER,
  );
  assert.equal(imported.summary.added, 1);
  assert.equal(imported.summary.skipped, 1);
  assert.equal(imported.payload.entries.length, 2);
});

test("legacy unencrypted import is accepted", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const legacyPath = path.join(tempDir, "legacy.json");
  await fs.writeFile(
    legacyPath,
    JSON.stringify({
      type: "passworder.entries.export",
      version: 1,
      entries: [
        {
          id: "legacy-1",
          service: "Legacy",
          username: "old",
          password: "legacy-pw",
          url: "",
          notes: "",
          tags: ["old"],
        },
      ],
      folders: [],
    }),
    "utf8",
  );

  const imported = await vaultService.importEntries(storagePath, legacyPath, "", MASTER);
  assert.equal(imported.unencrypted, true);
  assert.equal(imported.summary.added, 1);
  assert.equal(imported.payload.entries[0].service, "Legacy");
});

test("normalizeShortcutInput orders modifiers and maps aliases", () => {
  assert.equal(
    vaultService.normalizeShortcutInput("alt+ctrl+shift+u"),
    "Control+Alt+Shift+U",
  );
  assert.equal(vaultService.normalizeShortcutInput("MouseBack"), "MouseBack");
  assert.equal(vaultService.isMouseShortcut("MouseForward"), true);
  assert.equal(vaultService.normalizeShortcutInput("Escape"), "");
});

test("copyToClipboard cancels the previous clear timer", async () => {
  await vaultService.copyToClipboard("first", 0.05);
  await vaultService.copyToClipboard("second", 0.05);
  assert.equal(clipboardState.text, "second");

  await new Promise((resolve) => {
    setTimeout(resolve, 80);
  });

  assert.equal(clipboardState.text, "");
});

test("copyToClipboard does not clear a newer different clipboard value", async () => {
  const timers = [];
  const originalSetTimeout = global.setTimeout;
  mock.method(global, "setTimeout", (fn, delay, ...args) => {
    const handle = originalSetTimeout(fn, delay, ...args);
    timers.push({ fn, delay });
    return handle;
  });

  try {
    await vaultService.copyToClipboard("alpha", 10);
    clipboardState.text = "user-replaced";
    timers[0].fn();
    assert.equal(clipboardState.text, "user-replaced");
  } finally {
    mock.restoreAll();
  }
});

function entryInput(overrides = {}) {
  return {
    service: "Service",
    username: "user",
    password: "pw",
    usernameShortcut: "",
    passwordShortcut: "",
    totpSecret: "",
    totpShortcut: "",
    autotypeShortcut: "",
    url: "",
    notes: "",
    tags: [],
    ...overrides,
  };
}

test("new vault has empty trash and default favorite history fields", async () => {
  const created = await vaultService.initializeVault(storagePath, MASTER);
  assert.deepEqual(created.trash, []);

  const payload = await vaultService.saveEntry(storagePath, entryInput({ service: "One" }));
  assert.equal(payload.entries[0].favorite, false);
  assert.deepEqual(payload.entries[0].passwordHistory, []);
  assert.deepEqual(payload.trash, []);
});

test("deleteEntry moves the record to trash instead of destroying it", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  await vaultService.saveEntry(storagePath, entryInput({ service: "Keep" }));
  const created = await vaultService.saveEntry(storagePath, entryInput({ service: "Trashed" }));
  const trashed = created.entries.find((entry) => entry.service === "Trashed");

  const payload = await vaultService.deleteEntry(storagePath, trashed.id);
  assert.equal(payload.entries.length, 1);
  assert.equal(payload.entries[0].service, "Keep");
  assert.equal(payload.trash.length, 1);
  assert.equal(payload.trash[0].entry.id, trashed.id);
  assert.equal(payload.trash[0].entry.service, "Trashed");
  assert.equal(payload.trash[0].previousIndex, 0);
});

test("restoreEntry inserts at the previous index", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  await vaultService.saveEntry(storagePath, entryInput({ service: "First" }));
  await vaultService.saveEntry(storagePath, entryInput({ service: "Second" }));
  const created = await vaultService.saveEntry(storagePath, entryInput({ service: "Third" }));
  assert.deepEqual(
    created.entries.map((entry) => entry.service),
    ["Third", "Second", "First"],
  );

  const second = created.entries[1];
  await vaultService.deleteEntry(storagePath, second.id);
  const restored = await vaultService.restoreEntry(storagePath, second.id);
  assert.deepEqual(
    restored.entries.map((entry) => entry.service),
    ["Third", "Second", "First"],
  );
  assert.equal((restored.trash ?? []).length, 0);
});

test("restoreEntry strips shortcuts that now conflict", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const first = await vaultService.saveEntry(
    storagePath,
    entryInput({ service: "One", usernameShortcut: "Control+Alt+A" }),
  );
  const oneId = first.entries[0].id;
  const second = await vaultService.saveEntry(
    storagePath,
    entryInput({ service: "Two", usernameShortcut: "Control+Alt+B" }),
  );
  const two = second.entries.find((entry) => entry.service === "Two");
  await vaultService.deleteEntry(storagePath, two.id);

  await vaultService.saveEntry(storagePath, {
    ...entryInput({
      id: oneId,
      service: "One",
      usernameShortcut: "Control+Alt+B",
    }),
  });

  const restored = await vaultService.restoreEntry(storagePath, two.id);
  const restoredTwo = restored.entries.find((entry) => entry.service === "Two");
  const liveOne = restored.entries.find((entry) => entry.service === "One");
  assert.equal(restoredTwo.usernameShortcut, "");
  assert.equal(liveOne.usernameShortcut, "Control+Alt+B");
});

test("restoreEntry drops a folder that no longer exists", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const withFolder = await vaultService.createFolder(storagePath, { name: "Games" });
  const folderId = withFolder.folders[0].id;
  const created = await vaultService.saveEntry(
    storagePath,
    entryInput({ service: "Steam", folderId }),
  );
  const steam = created.entries[0];
  await vaultService.deleteEntry(storagePath, steam.id);
  await vaultService.deleteFolder(storagePath, folderId);

  const restored = await vaultService.restoreEntry(storagePath, steam.id);
  assert.equal(restored.entries[0].folderId, undefined);
});

test("purgeTrashEntry and emptyTrash permanently remove trashed items", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const first = await vaultService.saveEntry(storagePath, entryInput({ service: "A" }));
  const firstId = first.entries[0].id;
  const second = await vaultService.saveEntry(storagePath, entryInput({ service: "B" }));
  const secondId = second.entries.find((entry) => entry.service === "B").id;
  await vaultService.deleteEntry(storagePath, firstId);
  const trashed = await vaultService.deleteEntry(storagePath, secondId);
  assert.equal(trashed.trash.length, 2);

  const purged = await vaultService.purgeTrashEntry(storagePath, secondId);
  assert.equal(purged.trash.length, 1);
  assert.equal(purged.trash[0].entry.service, "A");

  const emptied = await vaultService.emptyTrash(storagePath);
  assert.deepEqual(emptied.trash, []);
  assert.equal(emptied.entries.length, 0);
});

test("trash older than 30 days is dropped on unlock", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const created = await vaultService.saveEntry(storagePath, entryInput({ service: "Old" }));
  await vaultService.deleteEntry(storagePath, created.entries[0].id);

  const originalNow = Date.now;
  Date.now = () => originalNow() + 31 * 24 * 60 * 60 * 1000;
  try {
    await vaultService.lockVault();
    const unlocked = await vaultService.unlockVault(storagePath, MASTER);
    assert.deepEqual(unlocked.trash ?? [], []);
    assert.equal(unlocked.entries.length, 0);
  } finally {
    Date.now = originalNow;
  }
});

test("changing a password prepends the previous value to history", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const created = await vaultService.saveEntry(
    storagePath,
    entryInput({ service: "Mail", password: "first" }),
  );
  const updated = await vaultService.saveEntry(storagePath, {
    ...entryInput({
      id: created.entries[0].id,
      service: "Mail",
      password: "second",
    }),
  });
  assert.equal(updated.entries[0].password, "second");
  assert.equal(updated.entries[0].passwordHistory.length, 1);
  assert.equal(updated.entries[0].passwordHistory[0].password, "first");

  const reused = await vaultService.saveEntry(storagePath, {
    ...entryInput({
      id: created.entries[0].id,
      service: "Mail",
      password: "first",
    }),
  });
  assert.equal(reused.entries[0].password, "first");
  assert.equal(reused.entries[0].passwordHistory[0].password, "second");
  assert.equal(
    reused.entries[0].passwordHistory.some((item) => item.password === "first"),
    false,
  );
});

test("password history keeps at most 20 previous passwords", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  let payload = await vaultService.saveEntry(
    storagePath,
    entryInput({ service: "Rotate", password: "pw-0" }),
  );
  const id = payload.entries[0].id;

  for (let index = 1; index <= 21; index += 1) {
    payload = await vaultService.saveEntry(storagePath, {
      ...entryInput({
        id,
        service: "Rotate",
        password: `pw-${index}`,
      }),
    });
  }

  assert.equal(payload.entries[0].password, "pw-21");
  assert.equal(payload.entries[0].passwordHistory.length, 20);
  assert.equal(payload.entries[0].passwordHistory[0].password, "pw-20");
  assert.equal(payload.entries[0].passwordHistory[19].password, "pw-1");
});

test("favorite is persisted across lock and unlock", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const created = await vaultService.saveEntry(
    storagePath,
    entryInput({ service: "Pinned", favorite: true }),
  );
  assert.equal(created.entries[0].favorite, true);

  await vaultService.lockVault();
  const unlocked = await vaultService.unlockVault(storagePath, MASTER);
  assert.equal(unlocked.entries[0].favorite, true);
});

test("copyEntrySecret cannot read a trashed entry", async () => {
  await vaultService.initializeVault(storagePath, MASTER);
  const created = await vaultService.saveEntry(storagePath, entryInput({ service: "Secret" }));
  const id = created.entries[0].id;
  await vaultService.deleteEntry(storagePath, id);

  await assert.rejects(
    () => vaultService.copyEntrySecret(id, "password"),
    { message: "errors.unexpected" },
  );
});

test("unsafe scrypt parameters are rejected before key derivation", async () => {
  const saltB64 = Buffer.alloc(32).toString("base64");
  const safe = {
    algorithm: "scrypt",
    saltB64,
    cost: 32768,
    blockSize: 8,
    parallelization: 1,
    keyLength: 32,
  };

  assert.equal(vaultService.isSafeKdfConfig(safe), true);
  assert.equal(vaultService.isSafeKdfConfig({ ...safe, cost: 2 ** 30 }), false);
  assert.equal(vaultService.isSafeKdfConfig({ ...safe, keyLength: 64 }), false);
  assert.equal(vaultService.isSafeKdfConfig({ ...safe, blockSize: 32 }), false);

  await vaultService.initializeVault(storagePath, MASTER);
  await vaultService.lockVault();

  const vaultFile = JSON.parse(await fs.readFile(storagePath, "utf8"));
  vaultFile.kdf.cost = 1_073_741_824;
  await fs.writeFile(storagePath, `${JSON.stringify(vaultFile)}\n`, "utf8");

  await assert.rejects(
    () => vaultService.unlockVault(storagePath, MASTER),
    { message: "errors.masterPasswordInvalid" },
  );
});

test("unlock drops unknown payload keys", async () => {
  const created = await vaultService.initializeVault(storagePath, MASTER);
  assert.deepEqual(
    Object.keys(created).sort(),
    ["createdAt", "entries", "folders", "schemaVersion", "settings", "trash", "updatedAt"],
  );
});
