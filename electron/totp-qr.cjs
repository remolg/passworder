const jsQR = require("jsqr");
const totp = require("./totp.cjs");

const MAX_QR_PIXELS = 12_000_000;
const MAX_QR_BYTES = 8 * 1024 * 1024;
const MAX_QR_TEXT = 4096;

function parseQrPayload(text) {
  const trimmed = String(text ?? "").trim();
  if (!trimmed) {
    throw new Error("errors.totpQrNotFound");
  }

  if (trimmed.length > MAX_QR_TEXT) {
    throw new Error("errors.totpQrInvalid");
  }

  const lower = trimmed.toLowerCase();
  if (lower.startsWith("otpauth-migration:")) {
    throw new Error("errors.totpQrUnsupported");
  }

  if (
    lower.startsWith("http:") ||
    lower.startsWith("https:") ||
    lower.startsWith("javascript:") ||
    lower.startsWith("data:") ||
    lower.startsWith("file:")
  ) {
    throw new Error("errors.totpQrInvalid");
  }

  return totp.parseTotpInput(trimmed).secret;
}

function decodeBitmap(bitmap, width, height) {
  if (!width || !height || width * height > MAX_QR_PIXELS) {
    throw new Error("errors.totpQrTooLarge");
  }

  const rgba = bgraToRgba(bitmap, width, height);
  const result = jsQR(rgba, width, height, { inversionAttempts: "attemptBoth" });
  if (!result?.data) {
    throw new Error("errors.totpQrNotFound");
  }

  return parseQrPayload(result.data);
}

function decodeNativeImage(image) {
  if (!image || image.isEmpty()) {
    throw new Error("errors.totpQrEmpty");
  }

  const png = image.toPNG();
  if (png.length > MAX_QR_BYTES) {
    throw new Error("errors.totpQrTooLarge");
  }

  const { width, height } = image.getSize();
  return decodeBitmap(image.getBitmap(), width, height);
}

function bgraToRgba(bitmap, width, height) {
  const pixelCount = width * height;
  const rgba = new Uint8ClampedArray(pixelCount * 4);
  const source = Buffer.isBuffer(bitmap) ? bitmap : Buffer.from(bitmap);

  for (let index = 0; index < pixelCount; index += 1) {
    const offset = index * 4;
    rgba[offset] = source[offset + 2];
    rgba[offset + 1] = source[offset + 1];
    rgba[offset + 2] = source[offset];
    rgba[offset + 3] = source[offset + 3];
  }

  return rgba;
}

module.exports = {
  MAX_QR_BYTES,
  MAX_QR_PIXELS,
  parseQrPayload,
  decodeNativeImage,
};
