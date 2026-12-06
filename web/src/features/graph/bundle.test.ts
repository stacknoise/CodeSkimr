import { describe, expect, it } from "vitest";
import { layoutCircle, splinePath, strandPath } from "./bundle";
import { BUNDLE_RADIUS } from "./consts";
import { buildMatrix } from "./matrix";
import type { LayerBand, LayerLink, ModuleRow } from "./types";

const row = (name: string, layer: string | null): ModuleRow => ({
  name,
  layer,
  incoming: 0,
  outgoing: 0,
  stability: null,
  types: 1,
  in_cycle: false,
  violations: 0,
});
const link = (from: string, to: string): LayerLink => ({
  from,
  to,
  count: 1,
  violates_layering: false,
  in_cycle: false,
});
const BANDS: LayerBand[] = [
  { name: "app", rank: 0, y: 0, height: 10 },
  { name: "data", rank: 1, y: 10, height: 10 },
];
const MODEL = buildMatrix(
  [row("Api", "app"), row("Cart", "app"), row("Db", "data")],
  [link("Api", "Db"), link("Cart", "Api")],
  BANDS,
  true,
  "en",
);

describe("the bundled edges", () => {
  it("puts every module on the circle, the layer that the others use first, an arc per layer", () => {
    const circle = layoutCircle(MODEL);
    expect(circle.leaves.map((leaf) => leaf.name)).toEqual(["Db", "Api", "Cart"]);
    for (const leaf of circle.leaves) {
      expect(Math.hypot(leaf.dot.x, leaf.dot.y)).toBeCloseTo(BUNDLE_RADIUS);
    }
    expect(circle.arcs.map((arc) => arc.layer)).toEqual(["data", "app"]);
  });

  it("writes the names on the side of the circle they lie on", () => {
    const [first] = layoutCircle(MODEL).leaves;
    expect(first?.anchor).toBe("start");
  });

  it("starts the path of a strand on its module and ends it on the other", () => {
    const circle = layoutCircle(MODEL);
    const cell = MODEL.cells.get("Api")?.get("Db");
    const path = strandPath(cell!, circle, 0.85)!;
    const start = circle.leaves.find((leaf) => leaf.name === "Api")!.dot;
    const numbers = path.split(" ").filter((part) => part !== "" && Number.isFinite(Number(part)));
    expect(Number(numbers[0])).toBeCloseTo(start.x);
    expect(Number(numbers[1])).toBeCloseTo(start.y);
    const end = circle.leaves.find((leaf) => leaf.name === "Db")!.dot;
    expect(Number(numbers.at(-2))).toBeCloseTo(end.x);
    expect(Number(numbers.at(-1))).toBeCloseTo(end.y);
  });

  it("draws a straight strand when the strength is 0", () => {
    const circle = layoutCircle(MODEL);
    const cell = MODEL.cells.get("Api")?.get("Db")!;
    const straight = strandPath(cell, circle, 0)!;
    const bent = strandPath(cell, circle, 1)!;
    expect(straight).not.toBe(bent);
  });

  it("gives nothing for no points and a path for a single one", () => {
    expect(splinePath([])).toBe("");
    expect(splinePath([{ x: 1, y: 2 }])).toContain("M 1 2");
  });
});
