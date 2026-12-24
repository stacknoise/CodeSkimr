import { describe, expect, it } from "vitest";
import { CONFIDENCE, IN_BETWEEN_PILL, STATUS } from "./consts";
import { compareRows, groupUsages } from "./rows";
import { reasonsText, riskCounts, unreadCount } from "./risk";
import { compareValue } from "./order";
import type { ChangeAnswer, RiskOut, SymbolOut, UsageOut } from "./types";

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

describe("levels of attention in the comparison (ADR 0291)", () => {
  const list = (items: SymbolOut[]) => ({ total: items.length, is_cut: false, items });
  const risk = (id: number, cause: string, level: string, usagesRead = true): RiskOut => ({
    id,
    cause,
    level,
    usages_read: usagesRead,
    reasons: [{ reason: "open_usages", hard: true, count: 2 }],
  });
  const answer = {
    added: list([symbol(1, "App.Fresh")]),
    removed: list([symbol(3, "App.Gone")]),
    changed: list([]),
    moved: list([]),
    risk: [risk(1, "added", "routine"), risk(3, "removed", "high", false)],
    target: { snapshot: 9 },
  } as unknown as ChangeAnswer;

  it("gives every row the level of its symbol, found by list and id", () => {
    const [gone, fresh] = compareRows(answer);
    expect(gone?.risk?.level).toBe("high");
    expect(gone?.facts.risk).toBe("high");
    expect(fresh?.risk?.level).toBe("routine");
  });

  it("has no level for a server that sends none", () => {
    const old = { ...answer, risk: undefined } as unknown as ChangeAnswer;
    expect(compareRows(old)[0]?.risk).toBeNull();
    expect(riskCounts(old)).toEqual({ high: 0, medium: 0, routine: 0 });
  });

  it("counts the levels and the symbols whose usages were not read", () => {
    expect(riskCounts(answer)).toEqual({ high: 1, medium: 0, routine: 1 });
    expect(unreadCount(answer)).toBe(1);
  });

  it("sorts high above routine and names the reasons with their numbers", () => {
    const [gone, fresh] = compareRows(answer);
    expect(compareValue(gone!, "risk")).toBeGreaterThan(compareValue(fresh!, "risk") as number);
    expect(reasonsText(gone!.risk!)).toContain("2");
  });
});
