import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = join(__dirname, "..", "..");
const CELL_RULE = /(^|[\s,.>])(th|td)\b[^{}]*\{([^{}]*)\}/g;
const OWN_LOOK = /(^|;|\s)(padding|border-bottom|border-top|border-collapse|text-align)\s*:/;
/** Style files that keep a look of their own for a reason (a matrix, a table inside a row, a detail row). */
const PLAIN_FILES = [
  "Matrix.module.css",
  "RuleDialog.module.css",
  "Lists.module.css",
  "LeftOut.module.css",
];

function styleFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return styleFiles(path);
    return name.endsWith(".module.css") ? [path] : [];
  });
}

describe("one table style", () => {
  it("is loaded by the global style", () => {
    expect(readFileSync(join(SRC, "app", "global.css"), "utf8")).toContain("tableStyle.css");
  });

  it("is not redrawn by a screen (no cell padding, line or alignment of its own)", () => {
    const found: string[] = [];
    for (const file of styleFiles(join(SRC, "features"))) {
      if (PLAIN_FILES.some((plain) => file.endsWith(plain))) continue;
      const css = readFileSync(file, "utf8");
      for (const rule of css.matchAll(CELL_RULE)) {
        const selector = rule[0].split("{")[0] ?? "";
        const edge = /:(first|last)-child/.test(selector);
        if (!edge && OWN_LOOK.test(rule[3] ?? "")) found.push(`${file}: ${selector.trim()}`);
      }
    }
    expect(found).toEqual([]);
  });
});
