import { describe, expect, it } from "vitest";
import {
  donePercent,
  isLeft,
  itemKey,
  levelIndex,
  levelProgress,
  standOf,
  stateInput,
  visibleItems,
} from "./reviewRows";
import type { ReviewItem } from "./reviewTypes";

function item(name: string, state: string, freshness = "current"): ReviewItem {
  return {
    item: "symbol",
    kind: "method",
    name,
    parameters: ["int count"],
    state,
    freshness,
    checked_at: null,
    note: null,
  };
}

const ITEMS = [
  item("Shop.Cart.Pay", "open"),
  item("Shop.Cart.Total", "later"),
  item("Shop.Cart.Clear", "checked"),
  item("Shop.Cart.Add", "checked", "content"),
];

describe("the rows of a review", () => {
  it("counts a checked item that changed again as still to look at", () => {
    expect(ITEMS.map(isLeft)).toEqual([true, true, false, true]);
  });

  it("lets through what the filter names, in the order of the review", () => {
    const names = (filter: string, text = "") =>
      visibleItems(ITEMS, filter, text).map((each) => each.name);
    expect(names("left")).toEqual(["Shop.Cart.Pay", "Shop.Cart.Total", "Shop.Cart.Add"]);
    expect(names("checked")).toEqual(["Shop.Cart.Clear", "Shop.Cart.Add"]);
    expect(names("later")).toEqual(["Shop.Cart.Total"]);
    expect(names("all", " TOTAL ")).toEqual(["Shop.Cart.Total"]);
  });

  it("names a symbol by kind, name and parameters and a file by its path", () => {
    expect(stateInput(1, 2, ITEMS[0] as ReviewItem, "checked")).toEqual({
      project: 1,
      review: 2,
      state: "checked",
      kind: "method",
      name: "Shop.Cart.Pay",
      parameters: ["int count"],
    });
    const file = { ...item("ci/build.yml", "open"), item: "file", kind: null, parameters: [] };
    expect(stateInput(1, 2, file, "later")).toEqual({
      project: 1,
      review: 2,
      state: "later",
      path: "ci/build.yml",
    });
    expect(itemKey(file)).not.toEqual(itemKey(ITEMS[0] as ReviewItem));
  });

  it("rounds the share down and holds on an empty review", () => {
    expect(donePercent({ total: 3, checked: 2, later: 0, changed_again: 1 })).toBe(33);
    expect(donePercent({ total: 0, checked: 0, later: 0, changed_again: 0 })).toBe(0);
  });

  it("names how far a review is: changed again beats finished, an empty review is open", () => {
    expect(standOf({ total: 2, checked: 2, later: 0, changed_again: 1 })).toBe("again");
    expect(standOf({ total: 2, checked: 2, later: 0, changed_again: 0 })).toBe("done");
    expect(standOf({ total: 2, checked: 1, later: 0, changed_again: 0 })).toBe("open");
    expect(standOf({ total: 0, checked: 0, later: 0, changed_again: 0 })).toBe("open");
  });

  it("counts the progress on each level for the levels that have items", () => {
    const levels = levelIndex(
      ["high", "routine", "high", "routine"].map((level, index) => ({
        kind: "method",
        name: ITEMS[index]?.name ?? "",
        parameters: ["int count"],
        level,
        usages_read: true,
        reasons: [],
      })),
    );
    expect(levelProgress(ITEMS, levels)).toEqual([
      { level: "high", total: 2, checked: 1 },
      { level: "routine", total: 2, checked: 0 },
    ]);
    expect(levelProgress(ITEMS, new Map())).toEqual([]);
  });
});
