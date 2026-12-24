import { describe, expect, it } from "vitest";
import type { ModulesData } from "../types";
import type { RuleOut, ViolationOut } from "../../rules/types";
import { buildModel, isUnder, layerOfPrefix } from "./model";
import type { PictureInput } from "./types";

function row(name: string, layer: string | null, extra = {}) {
  return {
    name,
    layer,
    incoming: 1,
    outgoing: 2,
    stability: null,
    types: 4,
    files: 2,
    in_cycle: false,
    violations: 0,
    ...extra,
  };
}

function link(from: string, to: string, count: number, violates = false) {
  return { from, to, count, violates_layering: violates, in_cycle: false };
}

function modules(parts: Partial<ModulesData>): ModulesData {
  return {
    snapshot: 1,
    width: 0,
    height: 0,
    boxes: [],
    bands: [],
    links: [],
    focus: null,
    unresolved: [],
    modules: [],
    modules_more: 0,
    cycles: [],
    violations: [],
    risks: [],
    ...parts,
  };
}

function violation(from: string, to: string, layers: [string, string] | null): ViolationOut {
  return {
    from,
    to,
    old: false,
    places: [{ path: "a.rs", line: 3, column: 1 }],
    ring: null,
    from_symbol: null,
    to_symbol: null,
    from_layer: layers?.[0] ?? null,
    to_layer: layers?.[1] ?? null,
  };
}

function rule(parts: Partial<RuleOut>): RuleOut {
  return {
    id: "r",
    kind: "layers",
    from: "",
    to: "",
    internal: [],
    reason: null,
    allowed: [],
    violations: [],
    new: 0,
    ...parts,
  };
}

function input(parts: Partial<PictureInput> = {}): PictureInput {
  return {
    layers: ["Api", "Services", "Data"],
    owned: { Api: ["Shop.Api"], Services: ["Shop.Orders"], Data: ["Shop.Db"] },
    modules: modules({
      modules: [
        row("Shop.Api", "Api"),
        row("Shop.Orders", "Services"),
        row("Shop.Db", "Data"),
        row("Shop.Legacy", null),
      ],
      links: [
        link("Shop.Api", "Shop.Orders", 28),
        link("Shop.Orders", "Shop.Db", 10, true),
        link("Shop.Legacy", "Shop.Db", 6),
      ],
    }),
    rules: null,
    ...parts,
  };
}

describe("isUnder and layerOfPrefix", () => {
  it("knows a name below a prefix, with either separator", () => {
    expect(isUnder("Shop.Orders.Cart", "Shop.Orders")).toBe(true);
    expect(isUnder("shop::orders::cart", "shop::orders")).toBe(true);
    expect(isUnder("Shop.OrdersX", "Shop.Orders")).toBe(false);
  });

  it("finds the layer of a prefix through a module or through a namespace of the layer", () => {
    expect(layerOfPrefix(input(), "Shop.Orders")).toBe("Services");
    expect(layerOfPrefix(input(), "Shop.Api.Dto")).toBe("Api");
  });
});

describe("buildModel", () => {
  it("puts the modules in the band of their layer and the rest in the loose column", () => {
    const model = buildModel(input());
    expect(model.bands.map((band) => band.cells.length)).toEqual([1, 1, 1]);
    expect(model.loose.map((cell) => cell.name)).toEqual(["Shop.Legacy"]);
  });

  it("sums the references between two layers and marks a break of the layering", () => {
    const model = buildModel(input());
    const allowed = model.arrows.find((arrow) => arrow.from === "Api");
    const broken = model.arrows.find((arrow) => arrow.from === "Services");
    expect(allowed).toMatchObject({ to: "Services", count: 28, violation: false, group: null });
    expect(broken).toMatchObject({ to: "Data", count: 10, violation: true });
  });

  it("gives a dashed link to a module without a layer", () => {
    expect(buildModel(input()).looseLinks).toEqual([
      { module: "Shop.Legacy", layer: "Data", direction: "uses", count: 6 },
    ]);
  });

  it("groups the violations of the layer rule by the pair of layers", () => {
    const layers = rule({
      allowed: [{ layer: "Data", may_use: [] }],
      violations: [
        violation("Shop.Db.A", "Shop.Orders.B", ["Data", "Services"]),
        violation("Shop.Db.C", "Shop.Orders.D", ["Data", "Services"]),
      ],
    });
    const model = buildModel(input({ rules: { rules: [layers] } }));
    expect(model.groups).toHaveLength(1);
    expect(model.groups[0]).toMatchObject({ from: "Data", to: "Services", places: 2 });
    const arrow = model.arrows.find((one) => one.from === "Data");
    expect(arrow).toMatchObject({ violation: true, count: 2, group: model.groups[0]?.id });
    expect(model.bands[2]?.mayUse).toEqual([]);
  });

  it("shows a broken forbid rule inside one layer as a chip, across layers as an arrow", () => {
    const inside = rule({
      id: "in",
      kind: "forbid",
      from: "Shop.Orders",
      to: "Shop.Orders.Cart",
      violations: [violation("a", "b", null)],
    });
    const across = rule({
      id: "out",
      kind: "forbid",
      from: "Shop.Api",
      to: "Shop.Db",
      violations: [violation("c", "d", null)],
    });
    const model = buildModel(input({ rules: { rules: [inside, across] } }));
    expect(model.bands[1]?.chips).toHaveLength(1);
    expect(model.arrows.find((arrow) => arrow.from === "Api" && arrow.to === "Data")).toMatchObject(
      { violation: true, count: 1 },
    );
  });

  it("keeps a group for a break that only the dependency map sees", () => {
    const seen = input({
      modules: modules({
        ...input().modules,
        violations: [
          {
            edge: { from: "Shop.Db", to: "Shop.Api", count: 3 },
            from_layer: "Data",
            to_layer: "Api",
          },
        ],
      }),
    });
    expect(buildModel(seen).groups[0]).toMatchObject({ rule: "edges", places: 3 });
  });

  it("makes a chip of a cycle whose modules lie in one layer", () => {
    const ring = {
      modules: ["Shop.Orders", "Shop.Orders.Cart"],
      edges: [],
      resolution: [{ from: "a", to: "b", count: 2 }],
    };
    const cyclic = input({
      modules: modules({
        modules: [row("Shop.Orders", "Services"), row("Shop.Orders.Cart", "Services")],
        cycles: [ring],
      }),
    });
    expect(buildModel(cyclic).bands[1]?.chips[0]).toMatchObject({ kind: "cycle", count: 2 });
  });
});

describe("buildModel with levels (ADR 0280)", () => {
  it("orders the bands by rows, gives them their row and puts the side lane last", () => {
    const model = buildModel(
      input({
        layers: ["Api", "Services", "Data"],
        levelRows: {
          rows: [
            { number: 1, names: ["Api"] },
            { number: 2, names: ["Services", "Data"] },
          ],
          side: [],
        },
      }),
    );
    expect(model.bands.map((band) => [band.name, band.row, band.side])).toEqual([
      ["Api", 0, false],
      ["Services", 1, false],
      ["Data", 1, false],
    ]);
    const lane = buildModel(
      input({ levelRows: { rows: [{ number: 1, names: ["Api", "Data"] }], side: ["Services"] } }),
    );
    expect(lane.bands.map((band) => band.side)).toEqual([false, false, true]);
  });
});
