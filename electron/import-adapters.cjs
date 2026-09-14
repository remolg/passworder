const MAX_IMPORT_BYTES = 10 * 1024 * 1024;
const MAX_IMPORT_ENTRIES = 10000;

const ERROR_TOO_LARGE = "errors.importTooLarge";
const ERROR_UNSUPPORTED = "errors.importFormatUnsupported";
const ERROR_INVALID = "errors.importFileInvalid";

function ensureImportLimits(content, entryCount) {
  if (typeof content === "string" && Buffer.byteLength(content, "utf8") > MAX_IMPORT_BYTES) {
    throw new Error(ERROR_TOO_LARGE);
  }

  if (entryCount != null && Number(entryCount) > MAX_IMPORT_ENTRIES) {
    throw new Error(ERROR_TOO_LARGE);
  }
}

function detectAndParseExternalImport(fileContent, fileName) {
  if (typeof fileContent !== "string") {
    throw new Error(ERROR_INVALID);
  }

  ensureImportLimits(fileContent);

  const withoutBom = stripBom(fileContent);
  const trimmed = withoutBom.trim();
  if (!trimmed) {
    throw new Error(ERROR_INVALID);
  }

  if (trimmed.startsWith("{") || trimmed.startsWith("[")) {
    return parseJsonImport(trimmed);
  }

  return parseCsvImport(withoutBom, fileName);
}

function stripBom(text) {
  return text.charCodeAt(0) === 0xfeff ? text.slice(1) : text;
}

function asTrimmedString(value) {
  return typeof value === "string" ? value.trim() : "";
}

function parseJsonImport(trimmed) {
  let parsed;
  try {
    parsed = JSON.parse(trimmed);
  } catch {
    throw new Error(ERROR_INVALID);
  }

  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new Error(ERROR_INVALID);
  }

  if (isEncryptedBitwardenExport(parsed)) {
    throw new Error(ERROR_UNSUPPORTED);
  }

  if (!Array.isArray(parsed.items)) {
    throw new Error(ERROR_INVALID);
  }

  return parseBitwardenExport(parsed);
}

function isLoginItem(item) {
  if (!item || typeof item !== "object") {
    return false;
  }

  if (item.type === 1) {
    return true;
  }

  const login = item.login;
  return Boolean(
    login &&
      typeof login === "object" &&
      (login.username != null || login.password != null),
  );
}

function isImportableLogin(item) {
  if (!isLoginItem(item)) {
    return false;
  }

  const service = asTrimmedString(item.name);
  const password = asTrimmedString(item.login && item.login.password);
  return Boolean(service && password);
}

function isEncryptedBitwardenExport(parsed) {
  const hasUsableItems = Array.isArray(parsed.items) && parsed.items.some(isImportableLogin);
  if (hasUsableItems) {
    return false;
  }

  if (parsed.encrypted === true) {
    return true;
  }

  return parsed.salt != null && parsed.kdfType != null;
}

function parseBitwardenExport(parsed) {
  const folders = parseBitwardenFolders(parsed.folders);
  const folderIds = new Set(folders.map((folder) => folder.id));
  const entries = [];

  for (const item of parsed.items) {
    const entry = parseBitwardenItem(item, folderIds);
    if (!entry) {
      continue;
    }

    pushImportedEntry(entries, entry);
  }

  return {
    format: "bitwarden-json",
    folders,
    entries,
  };
}

function parseBitwardenFolders(rawFolders) {
  if (!Array.isArray(rawFolders)) {
    return [];
  }

  const folders = [];
  const seen = new Set();

  for (const folder of rawFolders) {
    if (!folder || typeof folder !== "object") {
      continue;
    }

    const id = asTrimmedString(folder.id);
    const name = asTrimmedString(folder.name);
    if (!id || !name || seen.has(id)) {
      continue;
    }

    seen.add(id);
    folders.push({ id, name });
  }

  return folders;
}

function parseBitwardenItem(item, folderIds) {
  if (!isLoginItem(item)) {
    return null;
  }

  const login = item.login && typeof item.login === "object" ? item.login : {};
  const service = asTrimmedString(item.name);
  const password = asTrimmedString(login.password);
  if (!service || !password) {
    return null;
  }

  const entry = makeEntry({
    service,
    username: asTrimmedString(login.username),
    password,
    url: firstLoginUri(login),
    notes: asTrimmedString(item.notes),
    totpSecret: asTrimmedString(login.totp),
  });

  const folderId = asTrimmedString(item.folderId);
  if (folderId && folderIds.has(folderId)) {
    entry.folderId = folderId;
  }

  return entry;
}

function firstLoginUri(login) {
  if (!Array.isArray(login.uris) || login.uris.length === 0) {
    return "";
  }

  const first = login.uris[0];
  if (typeof first === "string") {
    return first.trim();
  }

  if (first && typeof first === "object") {
    return asTrimmedString(first.uri);
  }

  return "";
}

function parseCsvImport(content, fileName) {
  const rows = parseRfcCsv(content);
  if (rows.length === 0) {
    throw new Error(ERROR_INVALID);
  }

  const headerRow = rows[0];
  const headerMap = buildHeaderMap(headerRow);
  const format = detectCsvFormat(headerMap, fileName);
  if (!format) {
    throw new Error(ERROR_INVALID);
  }

  const mapping = csvColumnMapping(format, headerMap);
  const entries = [];

  for (let index = 1; index < rows.length; index += 1) {
    const entry = parseCsvRow(rows[index], mapping);
    if (!entry) {
      continue;
    }

    pushImportedEntry(entries, entry);
  }

  return {
    format,
    folders: [],
    entries,
  };
}

function buildHeaderMap(headerRow) {
  const map = new Map();

  headerRow.forEach((cell, index) => {
    const key = asTrimmedString(cell).toLowerCase();
    if (key && !map.has(key)) {
      map.set(key, index);
    }
  });

  return map;
}

function hasHeaders(headerMap, keys) {
  return keys.every((key) => headerMap.has(key));
}

function detectCsvFormat(headerMap, fileName) {
  const chrome = hasHeaders(headerMap, ["name", "url", "username", "password"]);
  const keepass = isKeepassHeaderMap(headerMap);

  if (chrome && keepass) {
    return isKeepassFileName(fileName) ? "keepass-csv" : "chrome-csv";
  }

  if (chrome) {
    return "chrome-csv";
  }

  if (keepass) {
    return "keepass-csv";
  }

  return null;
}

function isKeepassHeaderMap(headerMap) {
  return (
    hasHeaders(headerMap, ["title", "username", "password"]) ||
    hasHeaders(headerMap, ["account", "login name", "password"])
  );
}

function isKeepassFileName(fileName) {
  return asTrimmedString(fileName).toLowerCase().includes("keepass");
}

function csvColumnMapping(format, headerMap) {
  if (format === "chrome-csv") {
    return {
      service: headerMap.get("name"),
      username: headerMap.get("username"),
      password: headerMap.get("password"),
      url: headerMap.get("url"),
      notes: headerMap.has("notes") ? headerMap.get("notes") : headerMap.get("note"),
    };
  }

  if (headerMap.has("account")) {
    return {
      service: headerMap.get("account"),
      username: headerMap.get("login name"),
      password: headerMap.get("password"),
      url: headerMap.get("web site"),
      notes: headerMap.get("comments"),
    };
  }

  return {
    service: headerMap.get("title"),
    username: headerMap.get("username"),
    password: headerMap.get("password"),
    url: headerMap.get("url"),
    notes: headerMap.get("notes"),
  };
}

function parseCsvRow(row, mapping) {
  if (!Array.isArray(row) || row.every((cell) => asTrimmedString(cell) === "")) {
    return null;
  }

  const service = cellAt(row, mapping.service);
  const password = cellAt(row, mapping.password);
  if (!service || !password) {
    return null;
  }

  return makeEntry({
    service,
    username: cellAt(row, mapping.username),
    password,
    url: cellAt(row, mapping.url),
    notes: cellAt(row, mapping.notes),
    totpSecret: "",
  });
}

function cellAt(row, index) {
  if (index == null || index < 0 || index >= row.length) {
    return "";
  }

  return asTrimmedString(row[index]);
}

function parseRfcCsv(content) {
  const rows = [];
  let row = [];
  let field = "";
  let inQuotes = false;

  for (let index = 0; index < content.length; index += 1) {
    const char = content[index];

    if (inQuotes) {
      if (char === '"') {
        if (content[index + 1] === '"') {
          field += '"';
          index += 1;
          continue;
        }

        inQuotes = false;
        continue;
      }

      field += char;
      continue;
    }

    if (char === '"') {
      inQuotes = true;
      continue;
    }

    if (char === ",") {
      row.push(field);
      field = "";
      continue;
    }

    if (char === "\n") {
      row.push(field);
      rows.push(row);
      row = [];
      field = "";
      continue;
    }

    if (char === "\r") {
      if (content[index + 1] === "\n") {
        index += 1;
      }

      row.push(field);
      rows.push(row);
      row = [];
      field = "";
      continue;
    }

    field += char;
  }

  if (inQuotes) {
    throw new Error(ERROR_INVALID);
  }

  if (field.length > 0 || row.length > 0) {
    row.push(field);
    rows.push(row);
  }

  return rows;
}

function makeEntry({ service, username, password, url, notes, totpSecret }) {
  return {
    service,
    username,
    password,
    url,
    notes,
    tags: [],
    totpSecret,
  };
}

function pushImportedEntry(entries, entry) {
  entries.push(entry);
  if (entries.length > MAX_IMPORT_ENTRIES) {
    throw new Error(ERROR_TOO_LARGE);
  }
}

module.exports = {
  MAX_IMPORT_BYTES,
  MAX_IMPORT_ENTRIES,
  ensureImportLimits,
  detectAndParseExternalImport,
};
