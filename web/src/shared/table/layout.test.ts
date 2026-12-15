import { describe, expect, it } from "vitest";
import {
  defaultLayout,
  isChanged,
  moveColumn,
  normalizeLayout,
  parseLayout,
  placeColumn,
  shownIds,
  toggleColumn,
} from "./layout";

const IDS = ["name", "path", "kind", "size"] as const;

describe("column layout", () => {
  it("starts as the screen built it", () => {
    const layout = defaultLayout(IDS);
    expect(layout.order).toEqual(IDS);
    expect(isChanged(IDS, layout)).toBe(false);
  });

  it("hides and shows a column, but never the first one", () => {
    const hidden = toggleColumn(IDS, defaultLayout(IDS), "kind");
    expect(shownIds(hidden)).toEqual(["name", "path", "size"]);
    expect(shownIds(toggleColumn(IDS, hidden, "kind"))).toEqual(IDS);
    expect(toggleColumn(IDS, defaultLayout(IDS), "name").hidden).toEqual([]);
  });

  it("moves a column and keeps the first one first", () => {
    const moved = moveColumn(IDS, defaultLayout(IDS), "size", -2);
    expect(moved.order).toEqual(["name", "size", "path", "kind"]);
    expect(moveColumn(IDS, moved, "size", -5).order).toEqual(["name", "size", "path", "kind"]);
    expect(moveColumn(IDS, defaultLayout(IDS), "name", 1).order).toEqual(IDS);
    expect(isChanged(IDS, moved)).toBe(true);
  });

  it("places a column before another one or at the end", () => {
    expect(placeColumn(IDS, defaultLayout(IDS), "size", "path").order).toEqual([
      "name",
      "size",
      "path",
      "kind",
    ]);
    expect(placeColumn(IDS, defaultLayout(IDS), "path", null).order).toEqual([
      "name",
      "kind",
      "size",
      "path",
    ]);
    expect(placeColumn(IDS, defaultLayout(IDS), "path", "name").order).toEqual(IDS);
  });

  it("repairs a stored layout that no longer fits the table", () => {
    const layout = normalizeLayout(IDS, {
      order: ["size", "gone", "size", "path"],
      hidden: ["gone", "name", "path"],
    });
    expect(layout.order).toEqual(["name", "size", "path", "kind"]);
    expect(layout.hidden).toEqual(["path"]);
  });

  it("reads only what is a layout", () => {
    expect(parseLayout("not json", IDS)).toEqual(defaultLayout(IDS));
    expect(parseLayout('{"order":3,"hidden":["kind",5]}', IDS).hidden).toEqual(["kind"]);
    expect(parseLayout(null, IDS)).toEqual(defaultLayout(IDS));
  });
});
