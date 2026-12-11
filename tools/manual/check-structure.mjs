// Fails when a chapter of the manual does not follow the structure rule (see structure.mjs).
// Usage: node tools/manual/check-structure.mjs   (from `npm run manual:structure` in web/)
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { countViews, findStructure } from "./structure.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const MANUAL = join(ROOT, "docs/manual");

/** All findings of the manual, as lines `docs/manual/<lang>/<file>:<line>: <rule>: <text>`. */
export function structureFindings() {
  const lines = [];
  for (const lang of ["de", "en"]) {
    for (const file of readdirSync(join(MANUAL, lang)).filter((name) => name.endsWith(".md"))) {
      for (const hit of findStructure(readFileSync(join(MANUAL, lang, file), "utf8"), lang)) {
        lines.push(`docs/manual/${lang}/${file}:${hit.line}: ${hit.rule}: ${hit.text}`);
      }
    }
  }
  const readme = readFileSync(join(MANUAL, "README.md"), "utf8");
  for (const row of readme.matchAll(/\]\((en\/[a-z-]+\.md)\)\s*\|\s*\[[^\]]+\]\((de\/[a-z-]+\.md)\)/g)) {
    const [en, de] = [countViews(readFileSync(join(MANUAL, row[1]), "utf8"), "en"), countViews(readFileSync(join(MANUAL, row[2]), "utf8"), "de")];
    if (en !== de) lines.push(`docs/manual/${row[2]}:1: parity: ${de} view sections, but ${row[1]} has ${en}`);
  }
  return lines;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const lines = structureFindings();
  if (lines.length) {
    console.error(lines.join("\n"));
    console.error(`manual structure: ${lines.length} finding(s). Every function is described in the same shape (docs/manual/README.md).`);
    process.exit(1);
  }
  console.log("manual structure: every view follows the template");
}
