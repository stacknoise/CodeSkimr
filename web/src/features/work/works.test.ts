import { describe, expect, it } from "vitest";
import { FILTER } from "./consts";
import { countsOf, isWaiting, sourcesOf, visibleWorks, type WorkRow } from "./works";

function work(name: string, phase: string, review: WorkRow["review"] = null): WorkRow {
  return {
    id: 1,
    kind: "branch",
    name,
    phase,
    created: 1,
    updated: 2,
    ended: null,
    review,
    notable: null,
    fork_approximate: false,
  };
}

const ROWS = [
  work("claude/search-fix", "work"),
  work("claude/export", "review", { total: 4, checked: 1 }),
  work("claude/finished-review", "review", { total: 2, checked: 2 }),
  work("claude/old", "done"),
  work("claude/dropped", "dropped"),
];

describe("works", () => {
  it("counts the running and the ended works", () => {
    expect(countsOf(ROWS)).toEqual({ all: 5, waiting: 1, running: 3, ended: 2 });
  });

  it("lets a tab through by the end of the work", () => {
    expect(visibleWorks(ROWS, FILTER.running, "").map((row) => row.name)).toEqual([
      "claude/search-fix",
      "claude/export",
      "claude/finished-review",
    ]);
    expect(visibleWorks(ROWS, FILTER.ended, "").length).toBe(2);
  });

  it("lets a work through the waiting tab until every item of its review is checked", () => {
    expect(visibleWorks(ROWS, FILTER.waiting, "").map((row) => row.name)).toEqual([
      "claude/export",
    ]);
    expect(isWaiting(work("claude/new", "review"))).toBe(true);
    expect(isWaiting(work("claude/busy", "work"))).toBe(false);
  });

  it("narrows by the source", () => {
    const folder = { ...work("C:/work/agent", "work"), kind: "folder" };
    const rows = [...ROWS, folder];
    expect(visibleWorks(rows, FILTER.all, "", "folder")).toEqual([folder]);
    expect(sourcesOf(rows)).toEqual(["branch", "folder"]);
  });

  it("narrows by the name without regard to case", () => {
    expect(visibleWorks(ROWS, FILTER.all, " EXPORT ").map((row) => row.name)).toEqual([
      "claude/export",
    ]);
  });
});
