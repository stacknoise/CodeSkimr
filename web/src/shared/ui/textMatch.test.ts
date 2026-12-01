import { describe, expect, it } from "vitest";
import { highlightParts, matchesAll, searchTerms } from "./textMatch";

describe("searchTerms", () => {
  it("splits at blanks and drops empty words and case", () => {
    expect(searchTerms("  Max   WORKERS ")).toEqual(["max", "workers"]);
    expect(searchTerms("   ")).toEqual([]);
  });
});

describe("matchesAll", () => {
  it("needs every term, in any order, and ignores case", () => {
    expect(matchesAll("Most Threads that analyse", ["threads", "most"])).toBe(true);
    expect(matchesAll("Most threads", ["threads", "cores"])).toBe(false);
    expect(matchesAll("anything", [])).toBe(true);
  });
});

describe("highlightParts", () => {
  it("marks every hit and keeps the original case", () => {
    expect(highlightParts("Scan max_workers", ["max", "scan"])).toEqual([
      { text: "Scan", hit: true },
      { text: " ", hit: false },
      { text: "max", hit: true },
      { text: "_workers", hit: false },
    ]);
  });

  it("returns the text alone without a hit", () => {
    expect(highlightParts("abc", ["x"])).toEqual([{ text: "abc", hit: false }]);
    expect(highlightParts("abc", [])).toEqual([{ text: "abc", hit: false }]);
  });

  it("prefers the longer term at the same place", () => {
    expect(highlightParts("workers", ["work", "workers"])).toEqual([
      { text: "workers", hit: true },
    ]);
  });
});
