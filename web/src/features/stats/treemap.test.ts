import { describe, expect, it } from "vitest";
import type { MapFile } from "./types";
import { bandOf, groupsOf, layoutMap, nameFor, squarify } from "./treemap";

function file(path: string, loc: number): MapFile {
  const folders = path.split("/").slice(0, -1);
  return {
    path,
    group: folders.slice(0, 2).join("/") || ".",
    language: "csharp",
    loc,
    complexity: 1,
    first_type: loc,
  };
}

const FILES = [
  file("src/shop/OrderService.cs", 1480),
  file("src/shop/Cart.cs", 620),
  file("src/api/Checkout.cs", 960),
  file("src/api/Auth.cs", 620),
  file("README.md", 40),
];

describe("the layout of the code map", () => {
  it("gives every area its share and keeps all of them inside the picture", () => {
    const placed = squarify(
      [30, 20, 10, 5].map((size) => ({ item: size, size })),
      { x: 0, y: 0, width: 100, height: 65 },
    );
    const total = placed.reduce((sum, entry) => sum + entry.rect.width * entry.rect.height, 0);
    expect(Math.round(total)).toBe(100 * 65);
    for (const entry of placed) {
      expect(entry.rect.x).toBeGreaterThanOrEqual(0);
      expect(entry.rect.x + entry.rect.width).toBeLessThanOrEqual(100.0001);
      expect(entry.rect.y + entry.rect.height).toBeLessThanOrEqual(65.0001);
      expect((entry.rect.width * entry.rect.height) / total).toBeCloseTo(entry.item / 65, 3);
    }
  });

  it("lets no two areas overlap", () => {
    const placed = squarify(
      [9, 7, 6, 5, 3, 2, 1].map((size) => ({ item: size, size })),
      { x: 0, y: 0, width: 80, height: 50 },
    );
    const eps = 0.001;
    placed.forEach((one, index) => {
      placed.slice(index + 1).forEach((two) => {
        const a = one.rect;
        const b = two.rect;
        const apart =
          a.x + a.width <= b.x + eps ||
          b.x + b.width <= a.x + eps ||
          a.y + a.height <= b.y + eps ||
          b.y + b.height <= a.y + eps;
        expect(apart).toBe(true);
      });
    });
  });

  it("leaves out what has no size and an empty picture", () => {
    expect(squarify([{ item: 1, size: 0 }], { x: 0, y: 0, width: 10, height: 10 })).toEqual([]);
    expect(squarify([{ item: 1, size: 5 }], { x: 0, y: 0, width: 0, height: 10 })).toEqual([]);
    expect(squarify([{ item: 1, size: 5 }], { x: 0, y: 0, width: 10, height: 0 })).toEqual([]);
    expect(squarify([], { x: 0, y: 0, width: 10, height: 10 })).toEqual([]);
  });

  it("groups the files by folder and lays the files of a group inside its frame", () => {
    const groups = groupsOf(FILES);
    expect(groups.map((group) => group.name).sort()).toEqual([".", "src/api", "src/shop"]);
    const layout = layoutMap(FILES, 1000, 560);
    expect(layout).toHaveLength(3);
    for (const entry of layout) {
      for (const placed of entry.files) {
        expect(placed.rect.x).toBeGreaterThanOrEqual(entry.frame.x);
        expect(placed.rect.y).toBeGreaterThanOrEqual(entry.frame.y);
        expect(placed.rect.x + placed.rect.width).toBeLessThanOrEqual(
          entry.frame.x + entry.frame.width + 0.0001,
        );
      }
    }
  });

  it("returns nothing for no files", () => {
    expect(layoutMap([], 1000, 560)).toEqual([]);
  });

  it("colours by bands of the limit and names only areas that have room", () => {
    expect(bandOf(2, 10)).toBe(0);
    expect(bandOf(10, 10)).toBe(3);
    expect(bandOf(11, 10)).toBe(4);
    expect(bandOf(40, 10)).toBe(5);
    const big = { x: 0, y: 0, width: 200, height: 60 };
    expect(nameFor(FILES[0]!, big)).toBe("OrderService.cs");
    expect(nameFor(FILES[0]!, { ...big, width: 30 })).toBeNull();
    expect(nameFor(FILES[0]!, { ...big, width: 60 })?.endsWith("…")).toBe(true);
  });
});
