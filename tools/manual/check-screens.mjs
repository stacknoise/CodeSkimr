// Checks the screens of the manual against the e2e tests that write them (issue #916).
// Usage: node tools/manual/check-screens.mjs   (from `npm run manual:screens` in web/)
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { checkScreens } from "./screens.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const MANUAL = join(ROOT, "docs/manual");
const IMAGE = /!\[[^\]]*\]\(([^)\s]+)\)/g;

/** The paths of all images that the chapters of both languages name. */
export function imageSources(folder) {
  const sources = [];
  for (const lang of readdirSync(folder, { withFileTypes: true }).filter((entry) => entry.isDirectory())) {
    for (const file of readdirSync(join(folder, lang.name)).filter((name) => name.endsWith(".md"))) {
      for (const match of readFileSync(join(folder, lang.name, file), "utf8").matchAll(IMAGE)) {
        sources.push(match[1]);
      }
    }
  }
  return sources;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const result = checkScreens(ROOT, imageSources(MANUAL));
  const age = result.compared ? "present, written by a test and not older than it" : "present and written by a test (age not compared: no full history)";
  console.log(`manual screens: ${result.screens} screens, ${age}`);
}
