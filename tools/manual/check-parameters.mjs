// Fails when the chapter "Parameters" is not what the program generates (see parameters.mjs).
// Usage: node tools/manual/check-parameters.mjs   (from `npm run manual:parameters` in web/)
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { FILES, render } from "./parameters.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");

/** The files that differ from what the program generates, as lines `<file>: <what>`. */
export function parameterFindings() {
  const lines = [];
  for (const lang of Object.keys(FILES)) {
    const path = join(ROOT, FILES[lang]);
    if (!existsSync(path)) lines.push(`${FILES[lang]}: missing`);
    else if (readFileSync(path, "utf8").replace(/\r\n/g, "\n") !== render(lang)) lines.push(`${FILES[lang]}: out of date`);
  }
  return lines;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const lines = parameterFindings();
  if (lines.length) {
    console.error(lines.join("\n"));
    console.error("manual parameters: run `node tools/manual/parameters.mjs --write` and commit the result.");
    process.exit(1);
  }
  console.log("manual parameters: the chapters match config/default.toml and the texts");
}
