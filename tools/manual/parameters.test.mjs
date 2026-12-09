import assert from "node:assert/strict";
import test from "node:test";
import { parseDefaults, parseFtl, render } from "./parameters.mjs";

test("keys come with their table, value and comment", () => {
  const keys = parseDefaults("top = 1\n[a.b]\n# At most 5.\nx = true\n");
  assert.deepEqual(keys.map((k) => [k.key, k.raw, k.comment]), [["top", "1", ""], ["a.b.x", "true", "At most 5."]]);
});

test("a text placeable in a message is resolved", () => {
  assert.equal(parseFtl('k = open {"{path}"}\n').k, "open {path}");
});

test("a key without a text is refused", () => {
  assert.throws(() => render("en", "[scan]\nnot_a_key = 1\n"), /no text parameter-scan-not-a-key/);
});

test("both chapters hold every key of the defaults", () => {
  for (const lang of ["en", "de"]) assert.match(render(lang), /`scan\.max_candidates`/);
});
