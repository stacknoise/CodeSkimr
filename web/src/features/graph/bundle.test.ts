import { describe, expect, it } from "vitest";
import { cutName, layoutCircle, splinePath, strandPath } from "./bundle";
import { strandOpacity } from "./BundledScreen";
import { byWeightViolationsLast } from "./weight";
import { BUNDLE_FADED_OPACITY, BUNDLE_RADIUS, BUNDLE_VIOLATION_FADED_OPACITY } from "./consts";
import { buildMatrix } from "./matrix";
import { BANDS, modelLink as link, modelRow as row } from "../../tests/modules-model";

const MODEL = buildMatrix(
  [row("Api", "app"), row("Cart", "app"), row("Db", "data")],
  [link("Api", "Db"), link("Cart", "Api")],
  BANDS,
  { grouped: true, language: "en" },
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
  it("lays a name along the radius, upright, a turn of at most a quarter on both halves", () => {
    const many = buildMatrix(
      Array.from({ length: 12 }, (_, at) => row(`M${at}`, at % 2 === 0 ? "app" : "data")),
      [],
      BANDS,
      { grouped: true, language: "en" },
    );
    for (const leaf of layoutCircle(many).leaves) {
      expect(Math.abs(leaf.rotation)).toBeLessThanOrEqual(90);
      const outward = (leaf.angle * 180) / Math.PI;
      const turned = leaf.anchor === "start" ? leaf.rotation : leaf.rotation + 180;
      expect(Math.cos(((turned - outward) * Math.PI) / 180)).toBeCloseTo(1);
    }
  });

  it("cuts a long name with an ellipsis and keeps a short one", () => {
    expect(cutName("short", 22)).toBe("short");
    expect(cutName("a".repeat(30), 22)).toHaveLength(22);
    expect(cutName("a".repeat(30), 22).endsWith("…")).toBe(true);
  });
});

describe("many modules", () => {
  it("widens the circle so that two names keep their room", () => {
    const names = Array.from({ length: 300 }, (_, at) => `m${at}`);
    const model = {
      modules: names,
      groups: [{ layer: null, start: 0, size: 300 }],
    } as unknown as Parameters<typeof layoutCircle>[0];
    const circle = layoutCircle(model);
    const [one, two] = circle.leaves;
    expect(circle.radius).toBeGreaterThan(BUNDLE_RADIUS);
    expect(
      Math.hypot((one?.dot.x ?? 0) - (two?.dot.x ?? 0), (one?.dot.y ?? 0) - (two?.dot.y ?? 0)),
    ).toBeGreaterThanOrEqual(15);
  });
});

describe("strands with all connections weak", () => {
  const cell = (from: string, to: string, violation: boolean) => ({
    from,
    to,
    count: 1,
    violation,
    cycle: false,
    step: 1,
  });

  it("keeps a violation visible but steps it back, the others only once a module is chosen", () => {
    const broken = cell("core", "ui", true);
    expect(strandOpacity(broken, null, true)).toBe(BUNDLE_VIOLATION_FADED_OPACITY);
    expect(strandOpacity(broken, "db", true)).toBe(BUNDLE_VIOLATION_FADED_OPACITY);
    expect(strandOpacity(broken, "ui", true)).toBe(1);
    expect(strandOpacity(broken, null, false)).toBe(1);
    const plain = cell("ui", "core", false);
    expect(strandOpacity(plain, null, true)).toBe(1);
    expect(strandOpacity(plain, "db", true)).toBe(BUNDLE_FADED_OPACITY);
  });

  it("draws the violations last, over heavier strands", () => {
    const heavy = { ...cell("a", "b", false), count: 9 };
    const broken = { ...cell("c", "d", true), count: 1 };
    expect(byWeightViolationsLast([broken, heavy])).toEqual([heavy, broken]);
  });
});
