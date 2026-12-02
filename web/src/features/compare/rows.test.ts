import { describe, expect, it } from "vitest";
import { difference, differenceText, figureRows, figureText, sortFigures } from "./figures";
import { groupsOf, linePieces, stepGroup, viewRows } from "./rows";
import type { CompareAnswer, CompareRow, CompareSide } from "./types";

function side(lines: string[], extra: Partial<CompareSide> = {}): CompareSide {
  return {
    symbol: 1,
    name: "Shop.Order.Total",
    kind: "method",
    path: "src/Order.cs",
    language: "csharp",
    first_line: 24,
    last_line: 24 + lines.length - 1,
    lines,
    tokens: [],
    metrics: [],
    ...extra,
  };
}

function answer(rows: CompareRow[], skipped = false): CompareAnswer {
  return {
    left: side(["a", "b", "c"]),
    right: side(["a", "x"]),
    similarity_percent: null,
    rows,
    rows_skipped: skipped,
    removed: 0,
    added: 0,
    changed: 0,
  };
}

const EQUAL: CompareRow = { kind: "equal", left: 0, right: 0 };
const REMOVED: CompareRow = { kind: "removed", left: 1, right: null };
const CHANGED: CompareRow = { kind: "changed", left: 2, right: 1 };

describe("the rows of a comparison", () => {
  it("groups the rows that differ and leaves the equal ones out", () => {
    const rows = [EQUAL, REMOVED, CHANGED, EQUAL, REMOVED];
    expect(groupsOf(rows)).toEqual([
      { start: 1, length: 2, kind: "removed" },
      { start: 4, length: 1, kind: "removed" },
    ]);
    expect(groupsOf([EQUAL])).toEqual([]);
  });

  it("steps through the groups and wraps around", () => {
    expect(stepGroup(0, null, false)).toBeNull();
    expect(stepGroup(3, null, false)).toBe(0);
    expect(stepGroup(3, null, true)).toBe(2);
    expect(stepGroup(3, 2, false)).toBe(0);
    expect(stepGroup(3, 0, true)).toBe(2);
    expect(stepGroup(3, 1, true)).toBe(0);
  });

  it("lays out a side that was too long as lines one below the other", () => {
    const shown = viewRows(answer([], true));
    expect(shown).toHaveLength(3);
    expect(shown[2]).toEqual({ kind: "equal", left: 2, right: null });
    expect(viewRows(answer([EQUAL]))).toEqual([EQUAL]);
  });

  it("cuts a line at the runs the highlighter found", () => {
    const coloured = side(["int x"], {
      tokens: [{ line: 0, start: 0, end: 3, class: "keyword" }],
    });
    const pieces = linePieces(coloured)[0];
    expect(pieces?.map((piece) => piece.text)).toEqual(["int", " x"]);
    expect(pieces?.[0]?.tokenClass).toBe("keyword");
  });
});

describe("the key figures", () => {
  const withMetrics: CompareAnswer = {
    ...answer([]),
    left: side([], {
      metrics: [
        { kind: "mi", value: 84.2, rating: null },
        { kind: "loc", value: 13, rating: null },
        { kind: "zzz", value: 5, rating: null },
      ],
    }),
    right: side([], {
      metrics: [
        { kind: "loc", value: 10, rating: null },
        { kind: "mi", value: 91, rating: null },
        { kind: "aaa", value: 1, rating: null },
      ],
    }),
  };

  it("lists the known metrics first and the others by id", () => {
    expect(figureRows(withMetrics).map((row) => row.id)).toEqual(["loc", "mi", "aaa", "zzz"]);
  });

  it("gives the difference right minus left, with its sign, and none for equal values", () => {
    const [loc, mi, aaa] = figureRows(withMetrics);
    expect(differenceText(difference(loc!))).toBe("−3");
    expect(differenceText(difference(mi!))).toBe("+6.8");
    expect(difference(aaa!)).toBeNull();
    expect(differenceText(0)).toBeNull();
    expect(figureText(84.2)).toBe("84.2");
    expect(figureText(13)).toBe("13");
  });

  it("sorts by a column and keeps the order without a sort", () => {
    const rows = figureRows(withMetrics);
    const label = (id: string) => id;
    expect(sortFigures(rows, null, "en", label).map((row) => row.id)).toEqual(
      rows.map((row) => row.id),
    );
    const byLeft = sortFigures(rows, { column: "left", direction: "descending" }, "en", label);
    expect(byLeft[0]?.id).toBe("mi");
  });
});
