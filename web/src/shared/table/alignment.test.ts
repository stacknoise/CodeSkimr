import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { SRC } from "../../tests/sourceFiles";

/**
 * The only style files that may align text to the right: line numbers of code (SourcePane), the key
 * hint of the quick search, and the action columns of the parameters (EffectivePanel) and of the
 * lists of the tab Scan (Lists, their column with the buttons).
 */
const RIGHT_ALLOWED = [
  "features/explorer/SourcePane.module.css",
  "features/search/QuickSearch.module.css",
  "features/settings/EffectivePanel.module.css",
  "features/scan/Lists.module.css",
];
const RIGHT = /text-align:\s*right/;

/** Whether a style text aligns something to the right. */
export function alignsRight(css: string): boolean {
  return RIGHT.test(css);
}

function styleFiles(folder: string): string[] {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) return styleFiles(path);
    return path.endsWith(".css") ? [path] : [];
  });
}

describe("table alignment", () => {
  it("finds a right alignment in every text, one after the other", () => {
    const css = ".a {\n  text-align: right;\n}";
    expect([alignsRight(css), alignsRight(css), alignsRight(".b { text-align: left; }")]).toEqual([
      true,
      true,
      false,
    ]);
  });

  it("keeps heads and values left aligned, numbers included", () => {
    const right = styleFiles(SRC)
      .filter((file) => alignsRight(readFileSync(file, "utf8")))
      .map((file) => file.slice(SRC.length + 1).replaceAll("\\", "/"))
      .filter((file) => !RIGHT_ALLOWED.includes(file));
    expect(right).toEqual([]);
  });
});
