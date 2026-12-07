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
});
