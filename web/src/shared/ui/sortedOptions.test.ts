import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { sortedOptions } from "./sortedOptions";

const FEATURES = join(__dirname, "..", "..", "features");
/** Marks a dropdown whose order is not alphabetical, with the reason on the same line. */
const EXEMPT = "dropdown-order:";

function sources(folder: string): string[] {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) return sources(path);
    return path.endsWith(".tsx") && !path.endsWith(".test.tsx") ? [path] : [];
  });
}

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

describe("every dropdown", () => {
  it("sorts its options or names the reason for another order", () => {
    const unsorted = sources(FEATURES).filter((file) => {
      const code = readFileSync(file, "utf8");
      return code.includes("<select") && !code.includes("sortedOptions(") && !code.includes(EXEMPT);
    });
    expect(unsorted).toEqual([]);
  });
});
