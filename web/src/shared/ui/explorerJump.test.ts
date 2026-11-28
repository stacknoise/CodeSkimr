// The check works file by file: a jump anywhere in a file counts for every list of symbols in that
// file, so it is no proof that each list jumps. It catches a new screen with no jump at all.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = join(__dirname, "..", "..");
const FOLDERS = ["features", "shared", "app"].map((name) => join(SRC, name));
/** What shows a symbol in the explorer: the functions that do it and the shared button. */
const JUMPS = [
  "showInExplorer",
  "openInExplorer",
  "openPlaceInExplorer",
  "openOriginInExplorer",
  "ChangeName",
  "requestFocus",
];
/** Marks a file whose lists of symbols need no jump of their own, with the reason on the same line
 * (the explorer itself, a list whose screen opens the explorer through `onOpen`). */
const EXEMPT = "explorer-jump:";
/** Files that list symbols and have no jump yet (issue #879). The list may only shrink: a new list of symbols
 * jumps to the explorer (UI principle of 2026-11-28), see `docs/ui.md`. */
const KNOWN_GAPS = [
  "features/rename/RenameDialog.tsx",
  "features/stats/LeftOut.tsx",
  "features/usages/HitList.tsx",
];

function sources(folder: string): string[] {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) return sources(path);
    return path.endsWith(".tsx") && !path.endsWith(".test.tsx") ? [path] : [];
  });
}

describe("every list of symbols", () => {
  it("jumps to the explorer, or names the reason why not, file by file", () => {
    const missing = FOLDERS.flatMap(sources)
      .filter((file) => {
        const code = readFileSync(file, "utf8");
        const lists = code.includes("qualified_name");
        return lists && !JUMPS.some((jump) => code.includes(jump)) && !code.includes(EXEMPT);
      })
      .map((file) => file.slice(SRC.length + 1).replaceAll("\\", "/"))
      .filter((file) => !KNOWN_GAPS.includes(file));
    expect(missing).toEqual([]);
  });

  it("keeps the list of known gaps honest: a file that jumps now leaves it", () => {
    const fixed = KNOWN_GAPS.filter((file) => {
      const code = readFileSync(join(SRC, file), "utf8");
      return JUMPS.some((jump) => code.includes(jump)) || code.includes(EXEMPT);
    });
    expect(fixed).toEqual([]);
  });
});
