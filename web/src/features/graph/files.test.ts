import { describe, expect, it } from "vitest";
import { MODULES } from "../../tests/modules-answer";
import { filesAsModules } from "./files";
import type { FilesData } from "./types";

const FILES: FilesData = {
  snapshot: 5,
  files: [
    {
      path: "cart/cart.rs",
      module: "Cart",
      layer: "app",
      incoming: 1,
      outgoing: 3,
      in_cycle: true,
      violations: 0,
    },
    {
      path: "db/db.rs",
      module: "Db",
      layer: "data",
      incoming: 0,
      outgoing: 0,
      in_cycle: false,
      violations: 0,
    },
  ],
  links: [
    { from: "cart/cart.rs", to: "db/db.rs", count: 3, violates_layering: false, in_cycle: true },
  ],
  files_more: 4,
  cycles: 2,
};

describe("filesAsModules", () => {
  const modules = { ...MODULES, focus: null, unresolved: [] };
  const shown = filesAsModules(modules, FILES);

  it("puts the files in the place of the modules and keeps the layers of the picture", () => {
    expect(shown.modules.map((row) => row.name)).toEqual(["cart/cart.rs", "db/db.rs"]);
    expect(shown.modules[0]?.layer).toBe("app");
    expect(shown.bands).toEqual(MODULES.bands);
  });

  it("takes the links, the rest and the count of the rings from the files", () => {
    expect(shown.links).toEqual(FILES.links);
    expect(shown.modules_more).toBe(4);
    expect(shown.cycles).toHaveLength(2);
  });

  it("gives the stability of a file as the share of its outgoing uses, none without uses", () => {
    expect(shown.modules[0]?.stability).toBe(750);
    expect(shown.modules[1]?.stability).toBeNull();
  });
});
