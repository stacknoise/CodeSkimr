import { describe, expect, it } from "vitest";
import { arrange, subCount } from "./groupList";
import type { GroupInfo } from "./groupConsts";
import type { ProjectRow } from "./types";

function row(id: number, name: string): ProjectRow {
  return {
    id,
    name,
    kind: "folder",
    location: `/work/${name}`,
    branch: null,
    commit: null,
    scan: null,
    types: 0,
    loc: 0,
    languages: [],
    running: false,
  };
}

const ROWS = [row(1, "shop"), row(2, "backend"), row(3, "web"), row(4, "tools")];
const GROUPS: GroupInfo[] = [
  {
    main: 1,
    subs: [
      { project: 2, path: "src/backend" },
      { project: 3, path: "src/web" },
    ],
  },
];

function names(entries: ReturnType<typeof arrange>): string[] {
  return entries.map((entry) => `${"-".repeat(entry.depth)}${entry.row.name}`);
}

describe("arrange", () => {
  it("puts the sub projects below their main project, one level in", () => {
    const entries = arrange(ROWS, GROUPS, { filter: "", closed: new Set() });
    expect(names(entries)).toEqual(["shop", "-backend", "-web", "tools"]);
    expect(entries[0]?.subs).toBe(2);
    expect(entries[3]?.subs).toBeNull();
  });

  it("hides the sub projects of a closed main project", () => {
    const entries = arrange(ROWS, GROUPS, { filter: "", closed: new Set([1]) });
    expect(names(entries)).toEqual(["shop", "tools"]);
  });

  it("shows a hit in a sub project below its main project, open", () => {
    const entries = arrange(ROWS, GROUPS, { filter: "WEB", closed: new Set([1]) });
    expect(names(entries)).toEqual(["shop", "-web"]);
  });

  it("lists every project plainly while there are no groups", () => {
    expect(names(arrange(ROWS, [], { filter: "", closed: new Set() }))).toEqual([
      "shop",
      "backend",
      "web",
      "tools",
    ]);
  });

  it("counts the sub projects", () => {
    expect(subCount(GROUPS)).toBe(2);
  });
});
