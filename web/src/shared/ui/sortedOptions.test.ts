import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { componentFiles } from "../../tests/sourceFiles";
import { sortedOptions } from "./sortedOptions";

/** Marks a dropdown whose order is not alphabetical, with the reason on the same line. */
const EXEMPT = "dropdown-order:";

describe("sortedOptions", () => {
  it("sorts by text without regard to case and counts digits as numbers", () => {
    expect(sortedOptions(["b", "A", "a10", "a2", "Ä"], (item) => item)).toEqual([
      "A",
      "Ä",
      "a2",
      "a10",
      "b",
    ]);
  });

  it("leaves the given list untouched", () => {
    const items = ["b", "a"];
    sortedOptions(items, (item) => item);
    expect(items).toEqual(["b", "a"]);
  });
});

/** A dropdown in a source: the raw element or the component `Select` that replaces it. */
const DROPDOWN = /<[sS]elect\b/g;

/** The component itself is no dropdown of a screen. */
const SELECT_COMPONENT = "Select.tsx";

/** How often a text occurs in a source. */
function count(code: string, text: string): number {
  return code.split(text).length - 1;
}

describe("every dropdown", () => {
  it("sorts its options or names the reason for another order, one by one", () => {
    const unsorted = componentFiles().filter((file) => {
      if (file.endsWith(SELECT_COMPONENT)) {
        return false;
      }
      const code = readFileSync(file, "utf8");
      const handled = count(code, "sortedOptions(") + count(code, EXEMPT);
      return (code.match(DROPDOWN) ?? []).length > handled;
    });
    expect(unsorted).toEqual([]);
  });
});
