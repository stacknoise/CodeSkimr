"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { readProjectFile } = require("./safe-files.cjs");

function project() {
  const base = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), "abaplint-scip-")));
  const root = path.join(base, "project");
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  fs.writeFileSync(path.join(root, "src", "a.abap"), "REPORT a.");
  fs.writeFileSync(path.join(base, "outside.json"), "{}");
  return { base, root };
}

test("a normal file below the project is read", () => {
  const { root } = project();
  assert.strictEqual(readProjectFile(root, "src/a.abap", 100), "REPORT a.");
});

test("a link that leads out of the project is refused", () => {
  const { base, root } = project();
  fs.symlinkSync(path.join(base, "outside.json"), path.join(root, "abaplint.json"));
  assert.throws(() => readProjectFile(root, "abaplint.json", 100), /outside the project/);
});

test("a folder, a file that is too large and odd names are refused", () => {
  const { root } = project();
  assert.throws(() => readProjectFile(root, "src", 100), /not a file/);
  assert.throws(() => readProjectFile(root, "src/a.abap", 3), /too large/);
  for (const name of ["../x", "/etc/passwd", "C:foo", "a\\b"]) {
    assert.throws(() => readProjectFile(root, name, 100), /outside the project/);
  }
});
