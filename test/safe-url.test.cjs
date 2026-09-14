const { test } = require("node:test");
const assert = require("node:assert/strict");

const { isSafeExternalUrl } = require("../electron/safe-url.cjs");

test("isSafeExternalUrl allows http and https only", () => {
  assert.equal(isSafeExternalUrl("https://github.com/login"), true);
  assert.equal(isSafeExternalUrl("http://example.com"), true);
  assert.equal(isSafeExternalUrl("file:///C:/Windows/System32/calc.exe"), false);
  assert.equal(isSafeExternalUrl("javascript:alert(1)"), false);
  assert.equal(isSafeExternalUrl("ms-msdt:something"), false);
  assert.equal(isSafeExternalUrl("data:text/html,hi"), false);
  assert.equal(isSafeExternalUrl("https://user:secret@evil.example"), false);
  assert.equal(isSafeExternalUrl("https://example.com\nhttps://evil.example"), false);
  assert.equal(isSafeExternalUrl(""), false);
  assert.equal(isSafeExternalUrl(null), false);
});
