const { test } = require("node:test");
const assert = require("node:assert/strict");

const { buildAutotypeSequence } = require("../electron/autotype.cjs");

test("autotype types username, tab, then password", () => {
  assert.deepEqual(
    buildAutotypeSequence({ username: "ada", password: "s3cret" }, false),
    [
      { type: "text", value: "ada" },
      { type: "key", value: "TAB" },
      { type: "text", value: "s3cret" },
    ],
  );
});

test("autotype skips tab when username is empty", () => {
  assert.deepEqual(buildAutotypeSequence({ username: "", password: "s3cret" }, false), [
    { type: "text", value: "s3cret" },
  ]);
});

test("autotype can press enter", () => {
  const steps = buildAutotypeSequence({ username: "a", password: "b" }, true);
  assert.deepEqual(steps[steps.length - 1], { type: "key", value: "ENTER" });
});
