import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { SRC } from "../../tests/sourceFiles";

/** The only style files that may align text to the right: line numbers of code, a hint, action columns. */
const RIGHT_ALLOWED = [
  "features/explorer/SourcePane.module.css",
  "features/search/QuickSearch.module.css",
  "features/settings/EffectivePanel.module.css",
  "features/scan/History.module.css",
];
const RIGHT = /text-align:\s*right/g;

function styleFiles(folder: string): string[] {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) return styleFiles(path);
    return path.endsWith(".css") ? [path] : [];
  });
}

describe("table alignment", () => {
  it("keeps heads and values left aligned, numbers included", () => {
    const right = styleFiles(SRC)
      .filter((file) => RIGHT.test(readFileSync(file, "utf8")))
      .map((file) => file.slice(SRC.length + 1).replaceAll("\\", "/"))
      .filter((file) => !RIGHT_ALLOWED.includes(file));
    expect(right).toEqual([]);
  });
});
