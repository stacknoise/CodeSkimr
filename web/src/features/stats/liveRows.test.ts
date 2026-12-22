import { describe, expect, it } from "vitest";
import { MARK } from "../../shared/live/consts";
import { rowMarks } from "./liveRows";
import type { Row } from "./types";

const row = (name: string, loc: number): Row =>
  ({
    id: 1,
    name,
    qualified_name: `N.${name}`,
    certain: 1,
    total: 1,
    complexity: 1,
    loc,
    efferent: 0,
    afferent: 0,
    assessment: null,
  }) as Row;

describe("rowMarks", () => {
  it("marks new rows and rows whose figures changed, by qualified name, and not rows that left", () => {
    const marks = rowMarks(
      [row("A", 3), row("B", 4), row("C", 5)],
      [row("A", 3), row("B", 9), row("D", 1)],
    );
    expect(Object.fromEntries(marks)).toEqual({ "N.B": MARK.changed, "N.D": MARK.new });
  });
});
