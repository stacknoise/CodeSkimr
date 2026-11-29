import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { componentFiles, SRC } from "../../tests/sourceFiles";

/** Marks a table that is no list to sort or to widen, with the reason on the same line. */
const EXEMPT = "table-plain:";
/** What makes the heads of a table sort, and what gives its columns a handle for the width. */
const SORTS = ["SortedHead", "SortHeads", "SortHead", "SortableTh"];
const WIDENS = ["SortedHead", "SortHeads", "SortHead", "SortableTh", "ResizableTh", "HeadRow"];

function uses(code: string, parts: string[]): boolean {
  return parts.some((part) => code.includes(`<${part}`));
}

describe("every table", () => {
  it("sorts by a press on a column head and has a handle on every column, file by file", () => {
    const plain = componentFiles()
      .filter((file) => {
        const code = readFileSync(file, "utf8");
        const table = code.includes("<table");
        return table && !code.includes(EXEMPT) && !(uses(code, SORTS) && uses(code, WIDENS));
      })
      .map((file) => file.slice(SRC.length + 1).replaceAll("\\", "/"));
    expect(plain).toEqual([]);
  });
});
