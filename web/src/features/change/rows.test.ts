import { describe, expect, it } from "vitest";
import { CONFIDENCE, IN_BETWEEN_PILL, STATUS } from "./consts";
import { compareRows, groupUsages } from "./rows";
import type { ChangeAnswer, SymbolOut, UsageOut } from "./types";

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

function symbol(id: number, name: string): SymbolOut {
  return {
    id,
    kind: "method",
    qualified_name: name,
    signature: null,
    visibility: null,
    path: "a.rs",
  };
}

describe("compareRows", () => {
  it("marks a symbol that only an older target snapshot has as in between", () => {
    const list = (items: SymbolOut[]) => ({ total: items.length, is_cut: false, items });
    const answer = {
      added: list([symbol(1, "App.Fresh"), symbol(2, "App.Queue")]),
      removed: list([]),
      changed: list([]),
      moved: list([]),
      in_between: ["App.Queue"],
      in_between_from: { "App.Queue": 8 },
      target: { snapshot: 9 },
    } as unknown as ChangeAnswer;
    const [fresh, queue] = compareRows(answer);
    expect(fresh?.from).toBe(9);
    expect(queue?.from).toBe(8);
    expect(fresh?.pills.map((pill) => pill.label)).not.toContain(IN_BETWEEN_PILL.label);
    expect(queue?.pills.map((pill) => pill.label)).toContain(IN_BETWEEN_PILL.label);
  });

  it("has no origin for a removed symbol", () => {
    const list = (items: SymbolOut[]) => ({ total: items.length, is_cut: false, items });
    const answer = {
      added: list([]),
      removed: list([symbol(3, "App.Gone")]),
      changed: list([]),
      moved: list([]),
      target: { snapshot: 9 },
    } as unknown as ChangeAnswer;
    expect(compareRows(answer)[0]?.from).toBeNull();
  });
});
