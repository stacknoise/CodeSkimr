import { describe, expect, it } from "vitest";
import { SORT_DIRECTION } from "./consts";
import { compareValues, pressSort, sortedBy, sortedWithTies } from "./sort";

describe("pressSort", () => {
  it("starts a text column from A and a number column with the largest", () => {
    expect(pressSort(null, "name", false)).toEqual({
      column: "name",
      direction: SORT_DIRECTION.ascending,
    });
    expect(pressSort(null, "size", true)?.direction).toBe(SORT_DIRECTION.descending);
  });

  it("turns the same column around once and then removes the sort", () => {
    const first = pressSort(null, "name", false);
    const turned = pressSort(first, "name", false);
    expect(turned?.direction).toBe(SORT_DIRECTION.descending);
    expect(pressSort(turned, "name", false)).toBeNull();
  });
});

describe("compareValues", () => {
  it("sorts texts by the language and numbers by size", () => {
    expect(compareValues("Äpfel", "beta", SORT_DIRECTION.ascending, "de")).toBeLessThan(0);
    expect(compareValues(2, 10, SORT_DIRECTION.ascending, "en")).toBeLessThan(0);
    expect(compareValues(2, 10, SORT_DIRECTION.descending, "en")).toBeGreaterThan(0);
  });

  it("puts a missing value last in either direction", () => {
    expect(compareValues(null, 1, SORT_DIRECTION.ascending, "en")).toBeGreaterThan(0);
    expect(compareValues(null, 1, SORT_DIRECTION.descending, "en")).toBeGreaterThan(0);
  });
});

describe("sortedBy", () => {
  const rows = [{ name: "b" }, { name: "a" }, { name: "c" }];
  const valueOf = (row: { name: string }) => row.name;

  it("keeps the order without a sort and does not change the input", () => {
    expect(sortedBy(rows, null, valueOf, "en")).toEqual(rows);
  });

  it("sorts by the column in its direction", () => {
    const sort = { column: "name", direction: SORT_DIRECTION.descending };
    expect(sortedBy(rows, sort, valueOf, "en").map((row) => row.name)).toEqual(["c", "b", "a"]);
    expect(rows[0]?.name).toBe("b");
  });
});

describe("sortedWithTies", () => {
  const rows = [
    { name: "b", size: 2 },
    { name: "a", size: 2 },
    { name: "c", size: 1 },
  ];
  const by = {
    valueOf: (row: (typeof rows)[number]) => row.size,
    tie: (row: (typeof rows)[number]) => row.name,
  };
  const names = (list: typeof rows) => list.map((row) => row.name);

  it("sorts by the column and breaks a tie by the text", () => {
    const sort = { column: "size", direction: SORT_DIRECTION.descending };
    expect(names(sortedWithTies(rows, sort, by, "en"))).toEqual(["a", "b", "c"]);
  });

  it("goes by the text without a sort, or keeps the order when asked to", () => {
    expect(names(sortedWithTies(rows, null, by, "en"))).toEqual(["a", "b", "c"]);
    expect(names(sortedWithTies(rows, null, { ...by, keepOrder: true }, "en"))).toEqual([
      "b",
      "a",
      "c",
    ]);
  });
});
