import { describe, expect, it } from "vitest";
import { diffMarks, tooMany } from "./changes";
import { createMarks } from "./marks";
import { TOO_MANY } from "./consts";

interface Item {
  name: string;
  members: number;
}
const key = (item: Item) => item.name;
const same = (a: Item, b: Item) => a.members === b.members;

describe("diffMarks", () => {
  it("marks new, changed and removed items and leaves equal ones", () => {
    const before = [
      { name: "a", members: 1 },
      { name: "b", members: 2 },
      { name: "c", members: 3 },
    ];
    const after = [
      { name: "a", members: 1 },
      { name: "b", members: 5 },
      { name: "d", members: 1 },
    ];
    expect([...diffMarks(before, after, key, same)]).toEqual([
      ["b", "changed"],
      ["d", "new"],
      ["c", "removed"],
    ]);
  });

  it("gives no mark for equal readings", () => {
    const items = [{ name: "a", members: 1 }];
    expect(diffMarks(items, items, key, same).size).toBe(0);
  });
});

describe("tooMany", () => {
  it("is true above the number or the share of the list", () => {
    const many = new Map(
      Array.from({ length: TOO_MANY.rows + 1 }, (_, i) => [`k${i}`, "new"] as const),
    );
    expect(tooMany(many, 10_000, TOO_MANY)).toBe(true);
    const third = new Map([["a", "new"] as const, ["b", "new"] as const]);
    expect(tooMany(third, 3, TOO_MANY)).toBe(true);
    expect(tooMany(third, 100, TOO_MANY)).toBe(false);
  });
});

describe("createMarks", () => {
  it("replaces, forgets one and clears", () => {
    const marks = createMarks();
    marks.replace(new Map([["a", "new"] as const, ["b", "changed"] as const]));
    expect(marks.of("a")).toBe("new");
    marks.replace(new Map([["b", "removed"] as const]));
    expect(marks.of("a")).toBeUndefined();
    expect(marks.of("b")).toBe("removed");
    marks.seen("b");
    expect(marks.any()).toBe(false);
    marks.replace(new Map([["c", "new"] as const]));
    marks.clear();
    expect(marks.any()).toBe(false);
  });
});
