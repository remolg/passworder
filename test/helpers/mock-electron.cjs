const Module = require("node:module");

const clipboardState = {
  text: "",
};

const clipboard = {
  writeText(value) {
    clipboardState.text = String(value ?? "");
  },
  readText() {
    return clipboardState.text;
  },
  clear() {
    clipboardState.text = "";
  },
};

const electronStub = {
  clipboard,
  screen: {
    getPrimaryDisplay() {
      return {
        workArea: { x: 0, y: 0, width: 1920, height: 1080 },
        bounds: { x: 0, y: 0, width: 1920, height: 1080 },
      };
    },
    getAllDisplays() {
      return [this.getPrimaryDisplay()];
    },
  },
};

const originalLoad = Module._load;

if (!Module.__passworderElectronMocked) {
  Module._load = function loadWithElectronStub(request, parent, isMain) {
    if (request === "electron") {
      return electronStub;
    }

    return originalLoad(request, parent, isMain);
  };
  Module.__passworderElectronMocked = true;
}

function resetClipboard() {
  clipboardState.text = "";
}

module.exports = {
  clipboard,
  clipboardState,
  resetClipboard,
};
