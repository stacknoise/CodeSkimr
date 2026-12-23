import { describe, expect, it } from "vitest";
import { MARK } from "../../shared/live/consts";
import { compareMarks, figureKey, lineKey, lineTotal, SIDE } from "./liveCompare";
import type { CompareAnswer, CompareSide } from "./types";

const side = (lines: string[], loc: number, path = "a.cs"): CompareSide => ({
  symbol: 1,
  name: "N.A",
  kind: "method",
  path,
  language: "csharp",
  first_line: 1,
  last_line: lines.length,
  lines,
  tokens: [],
  metrics: [{ kind: "loc", value: loc, rating: null }],
});

const answer = (left: CompareSide, right: CompareSide): CompareAnswer => ({
  left,
  right,
  similarity_percent: null,
  rows: [],
  rows_skipped: false,
  removed: 0,
  added: 0,
  changed: 0,
});

describe("compareMarks", () => {
  it("marks the changed lines and figures of a side and nothing else", () => {
    const right = side(["x", "y"], 2, "b.cs");
    const before = answer(side(["a", "b"], 2), right);
    const after = answer(side(["a", "B", "c"], 3), right);
    const marks = compareMarks(before, after);
    expect(marks.get(lineKey(SIDE.left, 1))).toBe(MARK.changed);
    expect(marks.get(lineKey(SIDE.left, 2))).toBe(MARK.new);
    expect(marks.has(lineKey(SIDE.left, 0))).toBe(false);
    expect(marks.get(figureKey("loc", SIDE.left))).toBe(MARK.changed);
    expect([...marks.keys()].some((key) => key.includes(SIDE.right))).toBe(false);
  });

  it("marks no lines of a side that moved to another file", () => {
    const before = answer(side(["a"], 1, "a.cs"), side(["x"], 1, "b.cs"));
    const after = answer(side(["z"], 1, "c.cs"), side(["x"], 1, "b.cs"));
    expect(compareMarks(before, after).size).toBe(0);
  });

  it("counts the lines of both sides", () => {
    expect(lineTotal(answer(side(["a", "b"], 1), side(["c"], 1)))).toBe(3);
  });
});
