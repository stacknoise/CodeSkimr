// Fails when a chapter of the manual holds a test, acceptance or release-candidate remark (see wording.mjs).
// Usage: node tools/manual/check-wording.mjs   (from `npm run manual:wording` in web/)
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { findForbidden } from "./wording.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const MANUAL = join(ROOT, "docs/manual");

let failed = 0;
for (const lang of ["de", "en"]) {
  for (const file of readdirSync(join(MANUAL, lang)).filter((name) => name.endsWith(".md"))) {
    for (const hit of findForbidden(readFileSync(join(MANUAL, lang, file), "utf8"))) {
      console.error(`docs/manual/${lang}/${file}:${hit.line}: ${hit.rule}: ${hit.text}`);
      failed += 1;
    }
  }
}
if (failed) {
  console.error(`manual wording: ${failed} finding(s). The manual describes the product only; put test notes into docs/acceptance/ or an issue.`);
  process.exit(1);
}
console.log("manual wording: no test or release remarks");
