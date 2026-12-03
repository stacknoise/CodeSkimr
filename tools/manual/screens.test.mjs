import assert from "node:assert/strict";
import { test } from "node:test";
import { problemsOf, screenOf, writersOf } from "./screens.mjs";

const specs = [
  { file: "web/e2e/ui-rules.spec.ts", text: 'const SHOTS = path.resolve(dir, "../../docs/screenshots/rules");' },
  { file: "web/e2e/ui-stats.spec.ts", text: 'const SHOTS = path.resolve(dir, "../../docs/screenshots"); shot(page, SHOTS, `stats-${theme}`, info);' },
  { file: "web/e2e/ui-other.spec.ts", text: 'const SHOTS = path.resolve(dir, "../../docs/screenshots/rules-editor");' },
];

test("a screen is named by its folder and its file", () => {
  assert.deepEqual(screenOf("../../screenshots/rules/rules-petrol.png"), { dir: "rules", stem: "rules" });
  assert.deepEqual(screenOf("../../screenshots/stats-petrol.png"), { dir: "", stem: "stats" });
  assert.equal(screenOf("../../screenshots/stats-hell.png"), null);
});

test("the writer of a screen is the test of its folder, not of a folder with the same start", () => {
  assert.deepEqual(writersOf({ dir: "rules", stem: "rules" }, specs).map((s) => s.file), ["web/e2e/ui-rules.spec.ts"]);
  assert.deepEqual(writersOf({ dir: "", stem: "stats" }, specs).map((s) => s.file), ["web/e2e/ui-stats.spec.ts"]);
  assert.deepEqual(writersOf({ dir: "", stem: "explorer" }, specs), []);
});

const present = (...names) => new Set(names);
const environment = (files, times) => ({
  shots: "shots",
  exists: (path) => files.has(path),
  time: (path) => times[path] ?? 0,
});
const all = (name) => ["hell", "petrol", "dunkel"].map((theme) => `shots/${name}-${theme}.png`);

test("a complete and current screen has no problem", () => {
  const files = present(...all("rules/rules"));
  const times = { "web/e2e/ui-rules.spec.ts": 100, ...Object.fromEntries(all("rules/rules").map((f) => [f, 200])) };
  assert.deepEqual(problemsOf({ dir: "rules", stem: "rules" }, specs, environment(files, times)), []);
});

test("a missing theme, a missing writer and an older screen are named", () => {
  const files = present("shots/rules/rules-petrol.png", "shots/rules/rules-hell.png");
  const times = { "web/e2e/ui-rules.spec.ts": 300, "shots/rules/rules-petrol.png": 200, "shots/rules/rules-hell.png": 400 };
  const problems = problemsOf({ dir: "rules", stem: "rules" }, specs, environment(files, times));
  assert.deepEqual(problems, [
    "rules/rules-dunkel.png is missing",
    "rules/rules-petrol.png is older than web/e2e/ui-rules.spec.ts: run it again with UPDATE_SCREENSHOTS=1",
  ]);
  const orphan = problemsOf({ dir: "x", stem: "y" }, specs, environment(present(...all("x/y")), {}));
  assert.match(orphan[0], /no e2e test writes this screen/);
});

test("without the age check an old screen is no problem, a missing one still is", () => {
  const files = present("shots/rules/rules-petrol.png", "shots/rules/rules-hell.png");
  const times = { "web/e2e/ui-rules.spec.ts": 300, "shots/rules/rules-petrol.png": 200, "shots/rules/rules-hell.png": 200 };
  const problems = problemsOf({ dir: "rules", stem: "rules" }, specs, { ...environment(files, times), age: false });
  assert.deepEqual(problems, ["rules/rules-dunkel.png is missing"]);
});
