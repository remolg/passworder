function buildAutotypeSequence(entry, pressEnter) {
  const steps = [];
  const username = typeof entry?.username === "string" ? entry.username : "";
  const password = typeof entry?.password === "string" ? entry.password : "";

  if (username) {
    steps.push({ type: "text", value: username });
    steps.push({ type: "key", value: "TAB" });
  }

  if (password) {
    steps.push({ type: "text", value: password });
  }

  if (pressEnter) {
    steps.push({ type: "key", value: "ENTER" });
  }

  return steps;
}

function isAutotypeSupported() {
  return process.platform === "win32";
}

module.exports = {
  buildAutotypeSequence,
  isAutotypeSupported,
};
