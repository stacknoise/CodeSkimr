import { describe, expect, it } from "vitest";
import { arrowsOf, centres, onBorder, route, strokeOf } from "./diagramGeometry";
import { MAX_STROKE, MIN_STROKE, NODE_WIDTH } from "./consts";

const flow = (consumer: number, provider: number, kind: string, count: number) => ({
  rule: "r",
  kind,
  consumer,
  provider,
  count,
});

describe("the arrows of the diagram", () => {
  it("bundles the rules between two sub projects and puts the lightest first", () => {
    const arrows = arrowsOf([
      flow(2, 1, "route", 12),
      flow(2, 1, "name", 5),
      flow(3, 1, "name", 4),
      flow(2, 1, "route", 1),
    ]);
    expect(arrows.map((arrow) => [arrow.consumer, arrow.count])).toEqual([
      [3, 4],
      [2, 18],
    ]);
    expect(arrows[1]?.kinds).toEqual([
      { kind: "route", count: 13 },
      { kind: "name", count: 5 },
    ]);
  });

  it("keeps the arrow back apart from the arrow there", () => {
    const [left, right] = centres(2);
    const there = route(left!, right!);
    const back = route(right!, left!);
    expect(there.middle.y).not.toBeCloseTo(back.middle.y);
  });

  it("starts an arrow at the border of a box", () => {
    const from = { x: 100, y: 100 };
    const edge = onBorder(from, { x: 500, y: 100 });
    expect(edge).toEqual({ x: 100 + NODE_WIDTH / 2, y: 100 });
  });

  it("makes the heaviest arrow the thickest", () => {
    expect(strokeOf(0, 10)).toBe(MIN_STROKE);
    expect(strokeOf(10, 10)).toBe(MAX_STROKE);
  });
});
