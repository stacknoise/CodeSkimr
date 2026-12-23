import { describe, expect, it } from "vitest";
import { diffLines } from "./lineDiff";

describe("diffLines", () => {
  it("marks a replaced line as changed and an inserted line as new", () => {
    const changes = diffLines(["a", "b", "c"], ["a", "B", "c", "d"]);
    expect([...(changes?.lines ?? [])]).toEqual([
      [1, "changed"],
      [3, "new"],
    ]);
    expect(changes?.removedBefore).toEqual([]);
  });

  it("tells where lines were removed", () => {
    const changes = diffLines(["a", "b", "c"], ["a", "c"]);
    expect(changes?.lines.size).toBe(0);
    expect(changes?.removedBefore).toEqual([1]);
  });

  it("finds nothing in equal texts and gives up on very large ones", () => {
    expect(diffLines(["a"], ["a"])?.lines.size).toBe(0);
    const big = Array.from({ length: 600 }, (_, i) => String(i));
    expect(diffLines(big, big)).toBeNull();
  });
});
