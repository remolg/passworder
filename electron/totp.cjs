const crypto = require("node:crypto");

const TOTP_DIGITS = 6;
const TOTP_PERIOD_SECONDS = 30;
const TOTP_HMAC_ALGORITHM = "sha1";
const BASE32_ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const INVALID_SECRET = "errors.totpSecretInvalid";
const MODULUS = 10 ** TOTP_DIGITS;

function normalizeTotpSecret(input) {
  const trimmed = String(input ?? "").trim();
  if (!trimmed) {
    return "";
  }

  const compact = trimmed.replace(/[\s-]+/g, "").toUpperCase();
  if (!/^[A-Z2-7]+=*$/.test(compact)) {
    throw new Error(INVALID_SECRET);
  }

  return compact;
}

function parseTotpInput(input) {
  const trimmed = String(input ?? "").trim();
  if (!trimmed) {
    return { secret: "" };
  }

  const lower = trimmed.toLowerCase();
  if (lower.startsWith("otpauth-migration:")) {
    throw new Error("errors.totpQrUnsupported");
  }

  if (lower.startsWith("otpauth://")) {
    return { secret: parseOtpauthSecret(trimmed) };
  }

  return { secret: normalizeTotpSecret(trimmed) };
}

function generateTotpCode(secret, timestampMs = Date.now()) {
  const normalized = normalizeTotpSecret(secret);
  if (!normalized) {
    throw new Error(INVALID_SECRET);
  }

  const key = decodeBase32(normalized);
  const counter = Math.floor(timestampMs / 1000 / TOTP_PERIOD_SECONDS);
  const counterBuffer = Buffer.alloc(8);
  counterBuffer.writeBigUInt64BE(BigInt(counter));

  const hmac = crypto.createHmac(TOTP_HMAC_ALGORITHM, key).update(counterBuffer).digest();
  const offset = hmac[hmac.length - 1] & 0x0f;
  const truncated =
    ((hmac[offset] & 0x7f) << 24) |
    ((hmac[offset + 1] & 0xff) << 16) |
    ((hmac[offset + 2] & 0xff) << 8) |
    (hmac[offset + 3] & 0xff);
  const code = String((truncated >>> 0) % MODULUS).padStart(TOTP_DIGITS, "0");

  return {
    code,
    remainingSeconds: getTotpRemainingSeconds(timestampMs),
  };
}

function getTotpRemainingSeconds(timestampMs = Date.now()) {
  const elapsed = Math.floor(timestampMs / 1000) % TOTP_PERIOD_SECONDS;
  return elapsed === 0 ? TOTP_PERIOD_SECONDS : TOTP_PERIOD_SECONDS - elapsed;
}

function parseOtpauthSecret(uri) {
  const withoutScheme = uri.slice(uri.indexOf("://") + 3);
  const queryIndex = withoutScheme.indexOf("?");
  const pathPart = queryIndex === -1 ? withoutScheme : withoutScheme.slice(0, queryIndex);
  const queryPart = queryIndex === -1 ? "" : withoutScheme.slice(queryIndex + 1);
  const slashIndex = pathPart.indexOf("/");
  const type = (slashIndex === -1 ? pathPart : pathPart.slice(0, slashIndex)).toLowerCase();

  if (type !== "totp") {
    throw new Error(INVALID_SECRET);
  }

  const secret = new URLSearchParams(queryPart).get("secret");
  if (!secret) {
    throw new Error(INVALID_SECRET);
  }

  const normalized = normalizeTotpSecret(secret);
  if (!normalized) {
    throw new Error(INVALID_SECRET);
  }

  return normalized;
}

function decodeBase32(secret) {
  const compact = secret.replace(/=+$/, "");
  let bits = 0;
  let buffer = 0;
  const bytes = [];

  for (const char of compact) {
    const value = BASE32_ALPHABET.indexOf(char);
    if (value === -1) {
      throw new Error(INVALID_SECRET);
    }

    buffer = (buffer << 5) | value;
    bits += 5;

    if (bits >= 8) {
      bytes.push((buffer >>> (bits - 8)) & 0xff);
      bits -= 8;
    }
  }

  return Buffer.from(bytes);
}

module.exports = {
  normalizeTotpSecret,
  parseTotpInput,
  generateTotpCode,
  getTotpRemainingSeconds,
};
