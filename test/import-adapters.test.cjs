const { test } = require("node:test");
const assert = require("node:assert/strict");

const {
  MAX_IMPORT_BYTES,
  MAX_IMPORT_ENTRIES,
  ensureImportLimits,
  detectAndParseExternalImport,
} = require("../electron/import-adapters.cjs");

test("chrome csv keeps quoted commas inside passwords", () => {
  const csv = [
    "name,url,username,password,note",
    'GitHub,https://github.com,ada,"hello, world","primary, work"',
  ].join("\r\n");

  const result = detectAndParseExternalImport(csv, "chrome_passwords.csv");

  assert.equal(result.format, "chrome-csv");
  assert.deepEqual(result.folders, []);
  assert.equal(result.entries.length, 1);
  assert.deepEqual(result.entries[0], {
    service: "GitHub",
    username: "ada",
    password: "hello, world",
    url: "https://github.com",
    notes: "primary, work",
    tags: [],
    totpSecret: "",
  });
});

test("chrome csv skips empty name or password rows and allows BOM", () => {
  const csv = `\uFEFFname,url,username,password\n,https://empty.example,user,secret\nKeep,https://keep.example,ada,\nKeep,https://keep.example,ada,ok`;

  const result = detectAndParseExternalImport(csv);

  assert.equal(result.format, "chrome-csv");
  assert.equal(result.entries.length, 1);
  assert.equal(result.entries[0].service, "Keep");
  assert.equal(result.entries[0].password, "ok");
});

test("keepass csv maps Title/Username/Password/URL/Notes", () => {
  const csv = [
    "Title,Username,Password,URL,Notes",
    'Mail,ada,"p@ss,word",https://mail.example,inbox',
  ].join("\n");

  const result = detectAndParseExternalImport(csv, "keepass.csv");

  assert.equal(result.format, "keepass-csv");
  assert.deepEqual(result.folders, []);
  assert.deepEqual(result.entries[0], {
    service: "Mail",
    username: "ada",
    password: "p@ss,word",
    url: "https://mail.example",
    notes: "inbox",
    tags: [],
    totpSecret: "",
  });
});

test("keepass csv maps Account/Login Name/Web Site/Comments", () => {
  const csv = [
    "Account,Login Name,Password,Web Site,Comments",
    "Work VPN,ada,secret,https://vpn.example,office",
  ].join("\n");

  const result = detectAndParseExternalImport(csv);

  assert.equal(result.format, "keepass-csv");
  assert.equal(result.entries[0].service, "Work VPN");
  assert.equal(result.entries[0].username, "ada");
  assert.equal(result.entries[0].url, "https://vpn.example");
  assert.equal(result.entries[0].notes, "office");
});

test("bitwarden json imports folders and raw totp values", () => {
  const payload = {
    encrypted: false,
    folders: [
      { id: "folder-work", name: " Work " },
      { id: "", name: "ignored" },
    ],
    items: [
      {
        type: 1,
        name: " GitHub ",
        notes: " primary ",
        folderId: "folder-work",
        login: {
          username: " ada ",
          password: " secret ",
          totp: "otpauth://totp/GitHub:ada?secret=JBSWY3DPEHPK3PXP",
          uris: [{ uri: " https://github.com " }],
        },
      },
      {
        name: "Raw TOTP",
        login: {
          username: "bob",
          password: "pw",
          totp: " JBSWY3DPEHPK3PXP ",
        },
      },
      {
        type: 1,
        name: "Missing password",
        login: { username: "x", password: "  " },
      },
      {
        type: 2,
        name: "Secure note",
        notes: "not a login",
      },
    ],
  };

  const result = detectAndParseExternalImport(JSON.stringify(payload), "bitwarden.json");

  assert.equal(result.format, "bitwarden-json");
  assert.deepEqual(result.folders, [{ id: "folder-work", name: "Work" }]);
  assert.equal(result.entries.length, 2);
  assert.equal(result.entries[0].service, "GitHub");
  assert.equal(result.entries[0].username, "ada");
  assert.equal(result.entries[0].password, "secret");
  assert.equal(result.entries[0].url, "https://github.com");
  assert.equal(result.entries[0].notes, "primary");
  assert.equal(result.entries[0].folderId, "folder-work");
  assert.equal(
    result.entries[0].totpSecret,
    "otpauth://totp/GitHub:ada?secret=JBSWY3DPEHPK3PXP",
  );
  assert.equal(result.entries[1].totpSecret, "JBSWY3DPEHPK3PXP");
  assert.equal(result.entries[1].folderId, undefined);
  assert.deepEqual(result.entries[0].tags, []);
});

test("encrypted bitwarden exports are unsupported", () => {
  assert.throws(
    () =>
      detectAndParseExternalImport(
        JSON.stringify({
          encrypted: true,
          salt: "abc",
          kdfType: 0,
          data: "ciphertext",
        }),
      ),
    { message: "errors.importFormatUnsupported" },
  );

  assert.throws(
    () =>
      detectAndParseExternalImport(
        JSON.stringify({
          salt: "abc",
          kdfType: 1,
        }),
      ),
    { message: "errors.importFormatUnsupported" },
  );
});

test("garbage files are invalid", () => {
  assert.throws(() => detectAndParseExternalImport("not a password export"), {
    message: "errors.importFileInvalid",
  });
  assert.throws(() => detectAndParseExternalImport("{not json"), {
    message: "errors.importFileInvalid",
  });
  assert.throws(() => detectAndParseExternalImport("foo,bar\n1,2"), {
    message: "errors.importFileInvalid",
  });
  assert.throws(() => detectAndParseExternalImport(""), {
    message: "errors.importFileInvalid",
  });
});

test("ensureImportLimits rejects oversized content and entry counts", () => {
  assert.equal(MAX_IMPORT_BYTES, 10 * 1024 * 1024);
  assert.equal(MAX_IMPORT_ENTRIES, 10000);

  ensureImportLimits("ok", MAX_IMPORT_ENTRIES);
  ensureImportLimits("ok");

  assert.throws(() => ensureImportLimits("ok", MAX_IMPORT_ENTRIES + 1), {
    message: "errors.importTooLarge",
  });

  const originalByteLength = Buffer.byteLength;
  Buffer.byteLength = (value, encoding) => {
    if (value === "payload" && encoding === "utf8") {
      return MAX_IMPORT_BYTES + 1;
    }
    return originalByteLength(value, encoding);
  };

  try {
    assert.throws(() => ensureImportLimits("payload"), {
      message: "errors.importTooLarge",
    });
  } finally {
    Buffer.byteLength = originalByteLength;
  }
});

test("detectAndParseExternalImport rejects more than MAX_IMPORT_ENTRIES", () => {
  const rows = ["name,url,username,password"];
  for (let index = 0; index <= MAX_IMPORT_ENTRIES; index += 1) {
    rows.push(`s${index},https://ex.test,u,p`);
  }

  assert.throws(() => detectAndParseExternalImport(rows.join("\n")), {
    message: "errors.importTooLarge",
  });
});
