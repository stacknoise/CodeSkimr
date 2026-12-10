"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { index, varint, ROLE_DEFINITION, readProjectFile } = require("./abaplint-scip.cjs");

test("a varint uses seven bits per byte", () => {
  assert.deepStrictEqual([...varint(1)], [1]);
  assert.deepStrictEqual([...varint(300)], [0xac, 0x02]);
});

test("an index holds the metadata and one document with its occurrences", () => {
  const bytes = index("file:///p", "abaplint-scip", "1", [
    { path: "a.abap", occurrences: [{ range: [1, 2, 3], symbol: "s", role: ROLE_DEFINITION }] },
  ]);
  const hex = bytes.toString("hex");
  assert.ok(hex.startsWith("0a"), "metadata is field 1");
  assert.ok(bytes.includes(Buffer.from("a.abap")));
  assert.ok(bytes.includes(Buffer.from([0x0a, 0x03, 1, 2, 3])), "the range is packed in field 1");
});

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

test("the script uses no network, no process, no eval and no dynamic code", () => {
  const source = fs.readFileSync(path.join(__dirname, "abaplint-scip.cjs"), "utf8");
  const forbidden = [
    "child_process", "node:net", "node:http", "node:https", "node:dgram", "node:dns", "node:tls",
    "worker_threads", "node:vm", "eval(", "new Function", "fetch(", "WebSocket", "process.binding",
  ];
  for (const word of forbidden) assert.ok(!source.includes(word), word);
  const requires = [...source.matchAll(/require\("([^"]+)"\)/g)].map((m) => m[1]).sort();
  assert.deepStrictEqual(requires, ["@abaplint/core", "node:fs", "node:path"]);
});
