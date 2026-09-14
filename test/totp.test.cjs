const { test } = require("node:test");
const assert = require("node:assert/strict");

const {
  normalizeTotpSecret,
  parseTotpInput,
  generateTotpCode,
  getTotpRemainingSeconds,
} = require("../electron/totp.cjs");

const RFC_SECRET = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
const RFC_SHA1_6_DIGIT = [
  [59, "287082"],
  [1111111109, "081804"],
  [1111111111, "050471"],
  [1234567890, "005924"],
  [2000000000, "279037"],
  [20000000000, "353130"],
];

test("RFC 6238 SHA1 vectors produce 6-digit codes", () => {
  for (const [unixSeconds, expected] of RFC_SHA1_6_DIGIT) {
    const result = generateTotpCode(RFC_SECRET, unixSeconds * 1000);
    assert.equal(result.code, expected);
  }
});

test("normalizeTotpSecret returns empty for blank input", () => {
  assert.equal(normalizeTotpSecret(""), "");
  assert.equal(normalizeTotpSecret("   "), "");
});

test("normalizeTotpSecret strips spaces and dashes", () => {
  assert.equal(
    normalizeTotpSecret(" jbsw-y3dp ehpk 3pxp "),
    "JBSWY3DPEHPK3PXP",
  );
  assert.equal(
    normalizeTotpSecret("gez-dgnbv gy3tqojq-gezdgnbvgy3tqojq"),
    RFC_SECRET,
  );
});

test("normalizeTotpSecret rejects invalid characters", () => {
  assert.throws(
    () => normalizeTotpSecret("JBSWY3DP0189"),
    { message: "errors.totpSecretInvalid" },
  );
  assert.throws(
    () => normalizeTotpSecret("JBSWY3DP!EHPK3PXP"),
    { message: "errors.totpSecretInvalid" },
  );
});

test("parseTotpInput returns empty secret for whitespace", () => {
  assert.deepEqual(parseTotpInput(""), { secret: "" });
  assert.deepEqual(parseTotpInput("  \n\t  "), { secret: "" });
});

test("parseTotpInput reads otpauth totp secrets", () => {
  assert.deepEqual(
    parseTotpInput(
      "otpauth://totp/Example:alice@google.com?secret=JBSWY3DPEHPK3PXP&issuer=Example",
    ),
    { secret: "JBSWY3DPEHPK3PXP" },
  );
  assert.deepEqual(
    parseTotpInput("OTPAUTH://TOTP/Example?secret=jbsw y3dp-ehpk3pxp"),
    { secret: "JBSWY3DPEHPK3PXP" },
  );
  assert.deepEqual(parseTotpInput(" jbsw-y3dp ehpk 3pxp "), {
    secret: "JBSWY3DPEHPK3PXP",
  });
});

test("parseTotpInput rejects authenticator migration URIs", () => {
  assert.throws(
    () => parseTotpInput("otpauth-migration://offline?data=CkAKCk"),
    { message: "errors.totpQrUnsupported" },
  );
});

test("parseTotpInput rejects hotp otpauth URIs", () => {
  assert.throws(
    () =>
      parseTotpInput(
        "otpauth://hotp/Example:alice@google.com?secret=JBSWY3DPEHPK3PXP&counter=1",
      ),
    { message: "errors.totpSecretInvalid" },
  );
});

test("remainingSeconds stays in 1..30", () => {
  for (let ms = 0; ms < 90_000; ms += 250) {
    const remaining = getTotpRemainingSeconds(ms);
    assert.ok(remaining >= 1 && remaining <= 30);
  }

  const generated = generateTotpCode(RFC_SECRET, 59_000);
  assert.ok(generated.remainingSeconds >= 1 && generated.remainingSeconds <= 30);
  assert.equal(generated.remainingSeconds, 1);
  assert.equal(getTotpRemainingSeconds(30_000), 30);
});

test("generateTotpCode rejects empty secrets", () => {
  assert.throws(() => generateTotpCode(""), { message: "errors.totpSecretInvalid" });
  assert.throws(() => generateTotpCode("   "), { message: "errors.totpSecretInvalid" });
});
