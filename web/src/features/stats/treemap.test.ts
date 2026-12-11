import { describe, expect, it } from "vitest";
import type { MapFile } from "./types";
import {
  bandOf,
  crumbsOf,
  enterFolder,
  filesIn,
  fitText,
  folderGroups,
  groupsOf,
  isRest,
  layoutFolder,
  layoutOverview,
  nameFor,
  parentFolder,
  squarify,
} from "./treemap";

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
    const layout = layoutFolder(FILES, "src", 1000, 560);
    expect(layout).toHaveLength(2);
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
    expect(layoutFolder([], "", 1000, 560)).toEqual([]);
    expect(layoutOverview([], 1000, 560)).toEqual([]);
  });

  it("weights the complexity of a folder by the lines of its files", () => {
    const heavy = { ...file("a/b/x.cs", 90), complexity: 10 };
    const light = { ...file("a/b/y.cs", 10), complexity: 0 };
    expect(groupsOf([heavy, light])[0]?.complexity).toBe(9);
  });
});

const DEEP = [
  file("app/ui/a/One.ts", 100),
  file("app/ui/a/Two.ts", 80),
  file("app/ui/b/Three.ts", 60),
  file("app/ui/Top.ts", 20),
  file("tools/Run.ts", 30),
];

describe("the folders of the code map", () => {
  it("takes the files of a folder at any depth and lets the root hold all of them", () => {
    expect(filesIn(DEEP, "")).toHaveLength(5);
    expect(filesIn(DEEP, "app/ui").map((entry) => entry.path)).toHaveLength(4);
    expect(filesIn(DEEP, "app/ui/a")).toHaveLength(2);
  });

  it("shows the subfolders of a folder and the files lying directly in it", () => {
    const names = folderGroups(DEEP, "app/ui").map((group) => group.name);
    expect(names.sort()).toEqual(["app/ui", "app/ui/a", "app/ui/b"]);
    expect(folderGroups(DEEP, "").map((group) => group.name)).toContain("tools");
  });

  it("passes a folder that only leads to one subfolder", () => {
    expect(enterFolder(DEEP, "app")).toBe("app/ui");
    expect(enterFolder(DEEP, "app/ui")).toBe("app/ui");
    expect(enterFolder(DEEP, "")).toBe("");
  });

  it("names the way from the root and goes one step up", () => {
    expect(crumbsOf(DEEP, "app/ui/a")).toEqual(["", "app/ui", "app/ui/a"]);
    expect(parentFolder(DEEP, "app/ui/a")).toBe("app/ui");
    expect(parentFolder(DEEP, "app/ui")).toBe("");
    expect(parentFolder(DEEP, "")).toBe("");
  });

  it("gives a folder frame that is too small no heading", () => {
    const wide = layoutFolder(DEEP, "app/ui", 1000, 560);
    expect(wide.every((entry) => entry.head > 0)).toBe(true);
    const narrow = layoutFolder(DEEP, "app/ui", 100, 40);
    expect(narrow.some((entry) => entry.head === 0)).toBe(true);
  });

  it("bundles the areas that are too small into one that keeps their lines", () => {
    const many = Array.from({ length: 60 }, (_, index) => file(`pkg/part/f${index}.ts`, 5));
    const big = file("pkg/part/Big.ts", 4000);
    const placed = layoutFolder([big, ...many], "pkg/part", 400, 300)[0]?.files ?? [];
    const rests = placed.filter((entry) => isRest(entry.item));
    expect(rests).toHaveLength(1);
    const rest = rests[0]?.item;
    expect(rest && isRest(rest) ? rest.count + (placed.length - 1) : 0).toBe(61);
    const lines = placed.reduce((sum, entry) => sum + entry.item.loc, 0);
    expect(lines).toBe(4000 + 60 * 5);
  });

  it("cuts a name but never a number", () => {
    expect(fitText(["src/shop · 1,480 lines", "src/shop"], 200, true)).toBe(
      "src/shop · 1,480 lines",
    );
    expect(fitText(["src/shop · 1,480 lines", "src/shop"], 50, true)).toBe("src/s…");
    expect(fitText(["1,480 lines"], 40, false)).toBeNull();
    expect(fitText(["1,480 lines"], 10, true)).toBeNull();
  });
});

describe("the colour and the names of the code map", () => {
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
