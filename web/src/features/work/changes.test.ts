import { describe, expect, it } from "vitest";
import type { ChangeAnswer } from "../change/types";
import { CAUSE, changeRows, isCut, layerBreaks } from "./changes";

const symbol = (id: number, name: string) => ({
  id,
  kind: "method",
  qualified_name: name,
  signature: null,
  visibility: null,
  path: `src/${name}.cs`,
});
const listed = <T>(items: T[], is_cut = false) => ({ total: items.length, is_cut, items });
const pair = (id: number, name: string) => ({
  base: symbol(id, name),
  target: symbol(id, name),
  reasons: [],
  narrowed: false,
});

function answer(over: Partial<ChangeAnswer> = {}): ChangeAnswer {
  return {
    added: listed([symbol(1, "Sample.Fresh")]),
    changed: listed([pair(2, "Sample.Edited")]),
    removed: listed([symbol(3, "Sample.Gone")]),
    moved: listed([pair(4, "Sample.Shifted")]),
    layers: { new_violations: [], new_cycles: [] },
    ...over,
  } as unknown as ChangeAnswer;
}

describe("the changes of a work", () => {
  it("lists new, changed, removed and moved symbols in this order", () => {
    const rows = changeRows(answer());
    expect(rows.map((row) => [row.cause, row.name])).toEqual([
      [CAUSE.added, "Sample.Fresh"],
      [CAUSE.changed, "Sample.Edited"],
      [CAUSE.removed, "Sample.Gone"],
      [CAUSE.moved, "Sample.Shifted"],
    ]);
    expect(new Set(rows.map((row) => row.key)).size).toBe(4);
  });

  it("tells when a list was cut", () => {
    expect(isCut(answer())).toBe(false);
    expect(isCut(answer({ removed: listed([symbol(3, "Sample.Gone")], true) }))).toBe(true);
  });

  it("counts the layer rules that are new", () => {
    const edge = { from: "Ui", to: "Domain", count: 1 };
    const layers = { new_violations: [edge], new_cycles: [edge, edge] };
    expect(layerBreaks(answer({ layers }))).toBe(3);
  });
});
