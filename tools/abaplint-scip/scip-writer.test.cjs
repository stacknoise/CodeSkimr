"use strict";
const test = require("node:test");
const assert = require("node:assert");
const { index, varint, ROLE_DEFINITION } = require("./scip-writer.cjs");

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
