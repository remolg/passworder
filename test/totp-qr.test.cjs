const { test } = require("node:test");
const assert = require("node:assert/strict");

const { parseQrPayload } = require("../electron/totp-qr.cjs");

test("parseQrPayload reads otpauth totp secrets", () => {
  assert.equal(
    parseQrPayload(
      "otpauth://totp/Example:alice@google.com?secret=JBSWY3DPEHPK3PXP&issuer=Example",
    ),
    "JBSWY3DPEHPK3PXP",
  );
});

test("parseQrPayload reads a raw base32 secret", () => {
  assert.equal(parseQrPayload("jbsw y3dp-ehpk3pxp"), "JBSWY3DPEHPK3PXP");
});

test("parseQrPayload rejects empty and http urls", () => {
  assert.throws(() => parseQrPayload("   "), { message: "errors.totpQrNotFound" });
  assert.throws(() => parseQrPayload("https://evil.example/qr"), {
    message: "errors.totpQrInvalid",
  });
  assert.throws(() => parseQrPayload("javascript:alert(1)"), {
    message: "errors.totpQrInvalid",
  });
});

test("parseQrPayload rejects Google Authenticator migration QRs", () => {
  assert.throws(
    () => parseQrPayload("otpauth-migration://offline?data=CkAKCk"),
    { message: "errors.totpQrUnsupported" },
  );
});
