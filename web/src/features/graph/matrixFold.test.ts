import { describe, expect, it } from "vitest";
import { buildMatrix, cellAt } from "./matrix";
import { focusKeys, foldMatrix, restrictMatrix, usedKeys } from "./matrixFold";
import { foldersOf, splitName } from "./matrixNames";
import type { LayerBand, LayerLink, ModuleRow } from "./types";

const row = (name: string, layer: string | null = "app"): ModuleRow => ({
  name,
  layer,
  incoming: 0,
  outgoing: 0,
  stability: null,
  types: 1,
  files: 1,
  in_cycle: false,
  violations: 0,
});
const link = (from: string, to: string, count: number, flags = {}): LayerLink => ({
  from,
  to,
  count,
  violates_layering: false,
  in_cycle: false,
  ...flags,
});
const BANDS: LayerBand[] = [{ name: "app", rank: 0, y: 0, height: 10 }];
const ROWS = [
  row("shop.ui.cart"),
  row("shop.ui.list"),
  row("shop.core.db"),
  row("shop.core.users"),
  row("lone"),
];
const LINKS = [
  link("shop.ui.cart", "shop.core.db", 3),
  link("shop.ui.list", "shop.core.db", 4),
  link("shop.ui.list", "shop.core.users", 2, { violates_layering: true }),
  link("shop.ui.cart", "shop.ui.list", 9),
  link("lone", "shop.core.db", 1),
];
const UI = "folder:app|shop.ui";
const CORE = "folder:app|shop.core";

describe("names and folders of the matrix", () => {
  it("cuts a qualified name at its last separator", () => {
    expect(splitName("frontend.src.views.room")).toEqual({
      path: "frontend.src.views",
      short: "room",
    });
    expect(splitName("crate::scan::walk")).toEqual({ path: "crate::scan", short: "walk" });
    expect(splitName("plain")).toEqual({ path: "", short: "plain" });
    expect(splitName("ends.")).toEqual({ path: "", short: "ends." });
  });

  it("makes a folder of two modules of one layer that share a path, and leaves a lone one out", () => {
    const folders = foldersOf(ROWS);
    expect(folders.get("shop.ui.cart")?.key).toBe(UI);
    expect(folders.get("shop.core.db")?.size).toBe(2);
    expect(folders.has("lone")).toBe(false);
  });
});

describe("the folded matrix", () => {
  const model = buildMatrix(ROWS, LINKS, BANDS, { grouped: true, language: "en", folded: true });

  it("keeps the modules of a folder together", () => {
    const names = model.modules.map((name) => name.split(".")[1]);
    expect(names.join()).not.toMatch(/ui,core,ui|core,ui,core/);
  });

  it("adds up the uses of a closed folder and leaves out the uses inside it", () => {
    const closed = foldMatrix(model, new Set());
    expect(closed.modules).toHaveLength(3);
    expect(cellAt(closed, UI, CORE)).toMatchObject({ count: 9, violation: true });
    expect(cellAt(closed, UI, UI)).toBeUndefined();
    expect(closed.items.get(UI)).toMatchObject({ label: "ui", path: "shop", size: 2 });
  });

  it("shows the head and the modules of an open folder, the other folder stays one row", () => {
    const open = foldMatrix(model, new Set([UI]));
    expect(open.items.get(UI)?.kind).toBe("open");
    expect(open.items.get("shop.ui.cart")).toMatchObject({ indent: true, label: "cart" });
    expect(cellAt(open, "shop.ui.cart", "shop.ui.list")?.count).toBe(9);
    expect(cellAt(open, "shop.ui.list", CORE)?.count).toBe(6);
  });

  it("restricts to the modules that take part, and to a focus with its neighbours", () => {
    const flat = buildMatrix(ROWS, LINKS, BANDS, { grouped: true, language: "en" });
    expect(usedKeys(flat).size).toBe(5);
    const near = focusKeys(flat, "shop.core.users", 10);
    expect([...near].sort()).toEqual(["shop.core.users", "shop.ui.list"]);
    const small = restrictMatrix(flat, near);
    expect(small.modules).toHaveLength(2);
    expect(cellAt(small, "shop.ui.list", "shop.core.users")?.step).toBe(5);
    expect(focusKeys(flat, "shop.core.db", 2).size).toBe(2);
  });

  it("says in the head of a closed folder that it hides a violation or a cycle", () => {
    const inside = buildMatrix(
      [row("a.x.one"), row("a.x.two"), row("a.y.three"), row("a.y.four")],
      [
        link("a.x.one", "a.x.two", 2, { violates_layering: true }),
        link("a.y.three", "a.y.four", 1, { in_cycle: true }),
      ],
      BANDS,
      { grouped: true, language: "en", folded: true },
    );
    const closed = foldMatrix(inside, new Set());
    expect(closed.items.get("folder:app|a.x")?.inner).toBe("violation");
    expect(closed.items.get("folder:app|a.y")?.inner).toBe("cycle");
    expect(foldMatrix(inside, new Set(["folder:app|a.x"])).items.get("a.x.one")?.inner).toBeNull();
  });
});
