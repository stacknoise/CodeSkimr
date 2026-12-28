import { describe, expect, it } from "vitest";
import { GEOMETRY } from "./consts";
import { PER_ROW, place } from "./geometry";
import type { PictureModel } from "./types";

function cell(name: string) {
  return { name, files: 1, uses: 0, usedBy: 0, inCycle: false };
}

const MODEL: PictureModel = {
  bands: [
    { name: "Api", mayUse: null, cells: [cell("a")], chips: [] },
    {
      name: "Data",
      mayUse: null,
      cells: Array.from({ length: PER_ROW + 1 }, (_, at) => cell(`d${at}`)),
      chips: [{ id: "c", kind: "rule", from: "x", to: "y", count: 1, group: "g" }],
    },
  ],
  loose: [cell("legacy")],
  looseLinks: [{ module: "legacy", layer: "Data", direction: "uses", count: 2 }],
  arrows: [
    { id: "down", from: "Api", to: "Data", count: 5, violation: false, group: null },
    { id: "up", from: "Data", to: "Api", count: 1, violation: true, group: "g" },
  ],
  groups: [],
  cycles: [],
  left: 0,
};

const TEXT = () => "a chip";

describe("place", () => {
  const placed = place(MODEL, TEXT);

  it("stacks the bands with a gap and grows a band by its rows", () => {
    const [api, data] = placed.bands;
    expect(data!.y).toBe(api!.y + api!.height + GEOMETRY.gapHeight);
    expect(data!.height).toBeGreaterThan(api!.height);
    expect(data!.cells.at(PER_ROW)!.y).toBeGreaterThan(data!.cells[0]!.y);
  });

  it("lets a down arrow start at the bottom of its band and an up arrow at the top", () => {
    const [down, up] = placed.arrows;
    expect(down!.fromY).toBe(placed.bands[0]!.y + placed.bands[0]!.height);
    expect(down!.toY).toBe(placed.bands[1]!.y);
    expect(up!.fromY).toBe(placed.bands[1]!.y);
    expect(up!.toY).toBe(placed.bands[0]!.y + placed.bands[0]!.height);
    expect(down!.x).not.toBe(up!.x);
  });

  it("puts the loose column to the right and gives every dashed link ends", () => {
    expect(placed.column!.x).toBeGreaterThan(GEOMETRY.bandX + GEOMETRY.bandWidth);
    expect(placed.width).toBeGreaterThan(placed.column!.x + placed.column!.width);
    expect(placed.links).toHaveLength(1);
    expect(placed.links[0]!.toX).toBe(GEOMETRY.bandX + GEOMETRY.bandWidth);
  });

  it("has no column without modules that have no layer", () => {
    expect(place({ ...MODEL, loose: [], looseLinks: [] }, TEXT).column).toBeNull();
  });

  it("gives arrows whose spans meet a lane each, also those that skip a band", () => {
    const names = ["A", "B", "C", "D"];
    const bands = names.map((name) => ({ name, mayUse: null, cells: [cell(name)], chips: [] }));
    const arrow = (from: string, to: string, at: number) => ({
      id: `${from}${to}${at}`,
      from,
      to,
      count: at + 1,
      violation: false,
      group: null,
    });
    const arrows = [
      ...Array.from({ length: 4 }, (_, at) => arrow("A", "C", at)),
      ...Array.from({ length: 14 }, (_, at) => arrow("B", "C", at)),
    ];
    const many = place({ ...MODEL, bands, arrows, loose: [], looseLinks: [] }, TEXT);
    const xs = many.arrows.slice(0, 3).map((one) => one.x);
    expect(new Set(xs).size).toBe(3);
    const near = many.arrows.slice(4, 14).map((one) => one.x);
    expect(new Set(near).size).toBe(10);
    // no number sits on the line of an arrow that skips a band
    const strip = Math.min(...xs);
    for (const x of near) {
      expect(x + GEOMETRY.pillWidth / 2).toBeLessThan(strip);
    }
  });
});

describe("place with rows and a side lane (ADR 0280)", () => {
  const band = (name: string, row: number, side = false) => ({
    name,
    mayUse: null,
    cells: [cell(`${name}1`)],
    chips: [],
    row,
    side,
  });
  const model: PictureModel = {
    ...MODEL,
    bands: [band("Ui", 0), band("Orders", 1), band("Billing", 1), band("Tools", 2, true)],
    loose: [],
    looseLinks: [],
    arrows: [
      { id: "a", from: "Ui", to: "Orders", count: 1, violation: false, group: null },
      { id: "b", from: "Orders", to: "Billing", count: 2, violation: true, group: "g" },
      { id: "c", from: "Tools", to: "Orders", count: 1, violation: false, group: null },
    ],
  };
  const placed = place(model, TEXT);
  const [ui, orders, billing, tools] = placed.bands;

  it("puts the layers of one row side by side with one top and one height", () => {
    expect(billing!.y).toBe(orders!.y);
    expect(billing!.height).toBe(orders!.height);
    expect(billing!.x).toBeGreaterThanOrEqual(orders!.x + orders!.width);
    expect(billing!.x + billing!.width).toBeLessThanOrEqual(GEOMETRY.bandX + GEOMETRY.bandWidth);
  });

  it("stands the side lane right of all rows", () => {
    expect(tools!.x).toBeGreaterThanOrEqual(GEOMETRY.bandX + GEOMETRY.bandWidth);
    expect(ui!.width).toBe(GEOMETRY.bandWidth);
    expect(placed.width).toBeGreaterThan(tools!.x + tools!.width);
  });

  it("draws an arrow between the layers of a row level and one to the side lane to the lane", () => {
    const [down, within, lane] = placed.arrows;
    expect(down!.toX).toBeUndefined();
    expect(within!.fromY).toBe(within!.toY);
    expect(within!.x).toBe(orders!.x + orders!.width);
    expect(within!.toX).toBe(billing!.x);
    expect(lane!.x).toBe(tools!.x);
  });

  it("leads an arrow from the first to the side lane over the row when a layer stands between", () => {
    const row: PictureModel = {
      ...model,
      bands: [band("A", 0), band("B", 0), band("C", 0), band("Tools", 1, true)],
      arrows: [
        { id: "x", from: "A", to: "Tools", count: 1, violation: false, group: null },
        { id: "y", from: "C", to: "Tools", count: 1, violation: false, group: null },
      ],
    };
    const result = place(row, TEXT);
    const [far, near] = result.arrows;
    expect(far!.path).toBeDefined();
    expect(far!.pillY).toBeLessThan(result.bands[0]!.y);
    expect(far!.pillY).toBeGreaterThan(0);
    expect(near!.path).toBeUndefined();
  });

  it("fits three layers of one row into the width of the picture, their modules inside each", () => {
    const three: PictureModel = {
      ...model,
      bands: [band("A", 0), band("B", 0), band("C", 0)],
      arrows: [],
    };
    const bands = place(three, TEXT).bands;
    const right = GEOMETRY.bandX + GEOMETRY.bandWidth;
    expect(Math.round(bands.at(-1)!.x + bands.at(-1)!.width)).toBeLessThanOrEqual(right);
    for (const one of bands) {
      const cell = one.cells[0]!;
      expect(cell.x + cell.width).toBeLessThanOrEqual(one.x + one.width);
    }
  });
});

describe("place with arrows that skip rows (an invented shop with three layers in a row)", () => {
  const band = (name: string, row: number, cells = 6) => ({
    name,
    mayUse: null,
    cells: Array.from({ length: cells }, (_, at) => cell(`${name}${at}`)),
    chips: [],
    row,
  });
  const arrow = (id: string, from: string, to: string) => ({
    id,
    from,
    to,
    count: 3,
    violation: false,
    group: null,
  });
  const model: PictureModel = {
    ...MODEL,
    bands: [
      band("Web", 0),
      band("Orders", 1),
      band("Stock", 1),
      band("Billing", 1),
      band("Cache", 2),
      band("Store", 2),
    ],
    loose: [],
    looseLinks: [],
    arrows: [
      arrow("a", "Web", "Store"),
      arrow("b", "Web", "Cache"),
      arrow("c", "Orders", "Stock"),
      arrow("d", "Orders", "Cache"),
    ],
  };
  const placed = place(model, TEXT);
  const inside = (
    x: number,
    y: number,
    box: { x: number; y: number; width: number; height: number },
  ) => x >= box.x && x <= box.x + box.width && y >= box.y && y <= box.y + box.height;

  it("runs every upright stretch of a line past all modules and chips of the layers it passes", () => {
    const things = placed.bands.flatMap((one) => [...one.cells, ...one.chips]);
    for (const one of placed.arrows) {
      const path = one.path ?? [
        { x: one.x, y: one.fromY },
        { x: one.toX ?? one.x, y: one.toY },
      ];
      for (const [from, to] of path.slice(1).map((point, at) => [path[at]!, point] as const)) {
        for (let y = Math.min(from.y, to.y); y <= Math.max(from.y, to.y); y += 4) {
          const x =
            from.x === to.x
              ? from.x
              : from.x + ((to.x - from.x) * (y - from.y)) / (to.y - from.y || 1);
          expect(things.some((thing) => inside(x, y, thing))).toBe(false);
        }
      }
    }
  });

  it("runs an arrow that skips rows down a lane right of all bands, with its number on it", () => {
    const right = GEOMETRY.bandX + GEOMETRY.bandWidth;
    for (const one of placed.arrows.filter((two) => two.path !== undefined)) {
      expect(one.pillX).toBeGreaterThan(right);
      expect(one.path!.at(-1)!.y).toBe(one.toY);
      expect(one.path![0]!.y).toBe(one.fromY);
    }
    expect(placed.width).toBeGreaterThan(right + GEOMETRY.laneOut);
  });

  it("keeps the numbers of the arrows off every layer", () => {
    for (const one of placed.arrows) {
      const pill = { x: one.pillX ?? one.x, y: one.pillY };
      expect(placed.bands.some((band) => inside(pill.x, pill.y, band))).toBe(false);
    }
  });
});

describe("place keeps the numbers of the arrows apart (an invented shop with a side lane)", () => {
  const layer = (name: string, row: number, side = false) => ({
    name,
    mayUse: null,
    cells: [cell(`${name}1`)],
    chips: [],
    row,
    side,
  });
  const names = ["Web", "Api", "Cli", "App", "Domain", "Data"];
  const uses: [string, string][] = [
    ["Web", "App"],
    ["Web", "Domain"],
    ["Web", "Data"],
    ["Api", "App"],
    ["Api", "Domain"],
    ["Api", "Tools"],
    ["Cli", "App"],
    ["Cli", "Data"],
    ["App", "Domain"],
    ["App", "Data"],
    ["Domain", "Data"],
    ["Data", "Tools"],
  ];
  const model: PictureModel = {
    ...MODEL,
    bands: [...names.map((name, at) => layer(name, Math.max(0, at - 2))), layer("Tools", 9, true)],
    loose: [],
    looseLinks: [],
    arrows: uses.map(([from, to], at) => ({
      id: String(at),
      from,
      to,
      count: 2,
      violation: false,
      group: null,
    })),
  };

  it("never lets one number cover another", () => {
    const spots = place(model, TEXT).arrows.map((one) => ({ x: one.pillX ?? one.x, y: one.pillY }));
    spots.forEach((one, at) => {
      spots.slice(at + 1).forEach((other) => {
        const covers =
          Math.abs(one.x - other.x) < GEOMETRY.pillWidth &&
          Math.abs(one.y - other.y) < GEOMETRY.pillHeight;
        expect(covers).toBe(false);
      });
    });
  });

  it("keeps every number on the line of its own arrow", () => {
    for (const one of place(model, TEXT).arrows) {
      const points = one.path ?? [
        { x: one.x, y: one.fromY },
        { x: one.toX ?? one.x, y: one.toY },
      ];
      const at = { x: one.pillX ?? one.x, y: one.pillY };
      const near = points.slice(1).some((end, index) => {
        const start = points[index]!;
        const length = Math.hypot(end.x - start.x, end.y - start.y);
        const across =
          Math.abs((end.x - start.x) * (at.y - start.y) - (end.y - start.y) * (at.x - start.x)) /
          length;
        return across <= 1;
      });
      expect(near).toBe(true);
    }
  });
});
