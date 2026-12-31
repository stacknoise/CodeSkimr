import { describe, expect, it } from "vitest";
import { FILTER } from "./consts";
import { countsOf, visibleWorks, type WorkRow } from "./works";

function work(name: string, phase: string): WorkRow {
  return { id: 1, kind: "branch", name, phase, created: 1, updated: 2, ended: null };
}

const ROWS = [
  work("claude/search-fix", "work"),
  work("claude/export", "review"),
  work("claude/old", "done"),
  work("claude/dropped", "dropped"),
];

describe("works", () => {
  it("counts the running and the ended works", () => {
    expect(countsOf(ROWS)).toEqual({ all: 4, running: 2, ended: 2 });
  });

  it("lets a tab through by the end of the work", () => {
    expect(visibleWorks(ROWS, FILTER.running, "").map((row) => row.name)).toEqual([
      "claude/search-fix",
      "claude/export",
    ]);
    expect(visibleWorks(ROWS, FILTER.ended, "").length).toBe(2);
  });

  it("narrows by the name without regard to case", () => {
    expect(visibleWorks(ROWS, FILTER.all, " EXPORT ").map((row) => row.name)).toEqual([
      "claude/export",
    ]);
  });
});
