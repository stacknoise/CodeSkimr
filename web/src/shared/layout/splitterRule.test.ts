// The rule "areas can always be resized" (docs/design.md, section 2, ADR 0169). The check works
// file by file: a side area (`<aside>`) must be resized by a `Splitter` or `panelStyle`, or name why
// not. It catches a new side area with a fixed width; it cannot see a pane that is no `<aside>`.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { componentFiles, SRC } from "../../tests/sourceFiles";

/** What makes a side area resizable. */
const RESIZERS = ["Splitter", "panelStyle", "PANEL_WIDTH_VAR"];
/** Marks a file whose side area is not resized, with the reason on the same line. */
const FIXED = "splitter-fixed:";
/** Files with a side area that has no handle yet (issue #1228). The list may only shrink. */
const KNOWN_GAPS = [
  "features/patterns/PlacesTab.tsx",
  "features/instructions/ReviewDetail.tsx",
  "features/mcplog/Detail.tsx",
  "features/stats/SidePanel.tsx",
];

const relative = (file: string) => file.slice(SRC.length + 1).replaceAll("\\", "/");
const hasAside = (code: string) => code.includes("<aside");
const resizes = (code: string) => RESIZERS.some((r) => code.includes(r)) || code.includes(FIXED);

describe("every side area", () => {
  it("has a handle for its size, or names the reason why not, file by file", () => {
    const missing = componentFiles()
      .filter((file) => {
        const code = readFileSync(file, "utf8");
        return hasAside(code) && !resizes(code);
      })
      .map(relative)
      .filter((file) => !KNOWN_GAPS.includes(file));
    expect(missing).toEqual([]);
  });

  it("keeps the list of known gaps honest: a file that is resized now leaves it", () => {
    const fixed = KNOWN_GAPS.filter((file) => resizes(readFileSync(join(SRC, file), "utf8")));
    expect(fixed).toEqual([]);
  });
});
