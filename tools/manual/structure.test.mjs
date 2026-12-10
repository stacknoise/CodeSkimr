import assert from "node:assert/strict";
import { test } from "node:test";
import { findStructure } from "./structure.mjs";

const VIEW_DE = [
  "# T", "", "## Ansicht", "", "Wozu.", "", "### So öffnen", "", "Hier.", "", "### Bedienung", "", "- a", "",
  "### Was Sie ablesen können", "", "| Frage | Antwort |", "| --- | --- |", "| a | b |", "", "### Beispiel", "", "Text.",
].join("\n");

test("a view section in the template passes", () => {
  assert.equal(findStructure(VIEW_DE, "de").length, 0);
});

test("a reading aid that is a list fails", () => {
  const bad = VIEW_DE.replace("| Frage | Antwort |\n| --- | --- |\n| a | b |", "- _Frage?_ Antwort");
  assert.equal(findStructure(bad, "de").length, 1);
});

test("a missing or misplaced part fails", () => {
  assert.equal(findStructure(VIEW_DE.replace("### So öffnen\n\nHier.\n\n", ""), "de").length, 1);
  assert.equal(findStructure(VIEW_DE.replace("### Bedienung", "### Sonstiges"), "de").length >= 1, true);
  assert.equal(findStructure(VIEW_DE.replace("Wozu.\n\n", ""), "de").length, 1);
});

test("italic examples and bold reading aids fail, everywhere", () => {
  assert.equal(findStructure("# T\n\n_Beispiel:_ ein Satz", "de").length, 1);
  assert.equal(findStructure("# T\n\n_Example:_ a sentence", "en").length, 1);
  assert.equal(findStructure("# T\n\n**Was Sie lesen können.**", "de").length, 1);
});

test("sections without a reading aid are free", () => {
  assert.equal(findStructure("# T\n\n## A\n\ntext\n\n### Irgendwas\n\n- x", "de").length, 0);
});
