import { describe, expect, it } from "vitest";
import { CONFIDENCE, STATUS } from "./consts";
import { groupUsages } from "./rows";
import type { UsageOut } from "./types";

function usage(line: number, column: number, status: string = STATUS.notTouched): UsageOut {
  return {
    from: { id: 7, kind: "function", qualified_name: "chartPoints" },
    path: "model.ts",
    line,
    column,
    kind: "reference",
    confidence: CONFIDENCE.probable,
    status,
  };
}

describe("groupUsages", () => {
  it("shows the usages of one line as one row and counts the places", () => {
    const [group] = groupUsages([usage(40, 3), usage(40, 9), usage(44, 1), usage(45, 2)], true);
    expect(group?.lines.map((row) => [row.usage.line, row.count])).toEqual([
      [40, 2],
      [44, 1],
      [45, 1],
    ]);
    expect(group?.lines[0]?.columns).toEqual([3, 9]);
    expect(group?.open).toBe(4);
  });

  it("keeps an adapted usage apart from an open one on the same line", () => {
    const [group] = groupUsages([usage(40, 3), usage(40, 9, STATUS.adapted)], false);
    expect(group?.lines).toHaveLength(2);
    expect(group?.open).toBe(1);
  });
});
