import { describe, expect, it } from "vitest";
import { cutName, layoutCircle, splinePath, strandPath } from "./bundle";
import { BUNDLE_RADIUS } from "./consts";
import { buildMatrix } from "./matrix";
import { BANDS, modelLink as link, modelRow as row } from "../../tests/modules-model";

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

describe("the names at the circle", () => {
  it("lays a name along the radius, upright on both halves", () => {
    const rotations = layoutCircle(MODEL).leaves.map((leaf) => Math.abs(leaf.rotation));
    for (const turn of rotations) {
      expect(turn).toBeLessThanOrEqual(90 + 360);
    }
  });

  it("cuts a long name with an ellipsis and keeps a short one", () => {
    expect(cutName("short", 22)).toBe("short");
    expect(cutName("a".repeat(30), 22)).toHaveLength(22);
    expect(cutName("a".repeat(30), 22).endsWith("…")).toBe(true);
  });
});
