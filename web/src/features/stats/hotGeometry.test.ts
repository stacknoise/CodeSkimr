import { describe, expect, it } from "vitest";
import { bubbles, hotScale } from "./hotGeometry";
import type { HotFile } from "./types";

const file = (path: string, changes: number, complexity: number): HotFile =>
  ({ path, changes, complexity, loc: 1000, rank: 1, hot: false }) as unknown as HotFile;

describe("bubbles", () => {
  it("moves bubbles of one column apart so that none covers another", () => {
    const files = [file("a", 5, 10), file("b", 5, 11), file("c", 5, 12), file("d", 6, 11)];
    const scale = hotScale(files, [8, 20]);
    const placed = bubbles(files, scale);
    expect(placed.map((one) => one.file.path)).toEqual(["a", "b", "c", "d"]);
    for (const [index, one] of placed.entries()) {
      for (const other of placed.slice(index + 1)) {
        expect(Math.hypot(one.x - other.x, one.y - other.y)).toBeGreaterThan(
          one.radius + other.radius,
        );
      }
    }
  });

  it("keeps a lone bubble at the place of its numbers", () => {
    const files = [file("a", 3, 7)];
    const scale = hotScale(files, [8, 20]);
    expect(bubbles(files, scale)[0]?.x).toBe(scale.x(3));
  });
});
