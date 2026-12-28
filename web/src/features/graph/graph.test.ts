import { describe, expect, it } from "vitest";
import { EDGE_STYLE, LEVEL } from "./consts";
import { graphLevel, resetGraph, setGraphFocus, setGraphLevel } from "./graph";
import {
  arrowInset,
  bandPlace,
  edgeKind,
  edgeOpacity,
  lookKind,
  edgeLabelAt,
  edgePath,
  pairShift,
  probableOpacity,
  probableTouches,
  relatedTo,
  shown,
} from "./geometry";
import { neighboursOf, violations } from "./neighbours";
import type { LayerBox, LayerLink } from "./types";
import { fit, pan, zoomAt } from "./viewport";

const box = (name: string, x: number, y: number): LayerBox => ({
  name,
  label: name,
  context: "",
  x,
  y,
  width: 100,
  height: 40,
  rank: 0,
  order: 0,
  layer: null,
  types: null,
  symbol: null,
});
const link = (from: string, to: string, count = 1, violates = false): LayerLink => ({
  from,
  to,
  count,
  violates_layering: violates,
  in_cycle: false,
});

describe("edges", () => {
  it("colours the edges of the selection by direction and always marks a break red", () => {
    expect(edgeKind(link("ui", "core"), "ui")).toBe("out");
    expect(edgeKind(link("ui", "core"), "core")).toBe("in");
    expect(edgeKind(link("ui", "core"), "db")).toBe("weak");
    expect(edgeKind(link("core", "ui", 1, true), "ui")).toBe("violation");
    const broken = link("core", "ui", 1, true);
    expect(lookKind(broken, null, false)).toBe("weak");
    expect(lookKind(broken, "db", false)).toBe("weak");
    expect(lookKind(broken, "ui", false)).toBe("violation");
    expect(lookKind(broken, null, true)).toBe("violation");
  });

  it("steps a violation back with all connections weak, also while only violations are shown", () => {
    const broken = link("core", "ui", 1, true);
    expect(edgeOpacity(broken, null, true, true)).toBe(EDGE_STYLE.weak.opacity);
    expect(edgeOpacity(broken, "db", true, true)).toBe(EDGE_STYLE.weak.opacity);
    expect(edgeOpacity(broken, "ui", true, true)).toBe(1);
    expect(edgeOpacity(broken, null, true, false)).toBe(1);
    expect(edgeOpacity(link("ui", "core"), null, false, false)).toBe(1);
    expect(edgeOpacity(link("ui", "core"), null, false, true)).toBe(EDGE_STYLE.weak.opacity);
  });

  it("draws a cycle edge red only when it touches the selection, never without one", () => {
    const cycle = { ...link("ui", "core"), in_cycle: true };
    expect(edgeKind(cycle, null)).toBe("weak");
    expect(edgeKind(cycle, "ui")).toBe("cycle");
    expect(edgeKind(cycle, "core")).toBe("cycle");
    expect(edgeKind(cycle, "db")).toBe("weak");
  });

  it("hides every edge but the breaks with 'violations only', and edges to oneself always", () => {
    expect(shown(link("a", "b"), true)).toBe(false);
    expect(shown(link("a", "b", 1, true), true)).toBe(true);
    expect(shown(link("a", "a"), false)).toBe(false);
  });

  it("leaves the bottom of the upper box and enters the top of the lower one", () => {
    expect(edgePath(box("a", 0, 0), box("b", 200, 100))).toBe("M50 40 C50 70 250 70 250 100");
    expect(edgePath(box("b", 200, 100), box("a", 0, 0))).toBe("M250 100 C250 70 50 70 50 40");
  });

  it("loops above two boxes of one row", () => {
    expect(edgePath(box("a", 0, 100), box("b", 200, 100))).toBe("M50 100 C50 66 250 66 250 100");
  });

  it("stops the path short of the box so the line ends on the base of the arrow head", () => {
    const inset = arrowInset(2);
    expect(inset).toBe(14);
    expect(edgePath(box("a", 0, 0), box("b", 200, 100), inset)).toBe("M50 40 C50 70 250 70 250 86");
    expect(edgePath(box("b", 200, 100), box("a", 0, 0), inset)).toBe(
      "M250 100 C250 70 50 70 50 54",
    );
    expect(edgePath(box("a", 0, 100), box("b", 200, 100), inset)).toBe(
      "M50 100 C50 66 250 66 250 86",
    );
  });
});

describe("the two directions of a pair", () => {
  const pair = [link("a", "b"), link("b", "a"), link("a", "c")];

  it("moves a link with a counterpart sideways, in opposite ways, and leaves the others alone", () => {
    expect(pairShift(pair[0]!, pair)).toBe(28);
    expect(pairShift(pair[1]!, pair)).toBe(-28);
    expect(pairShift(pair[2]!, pair)).toBe(0);
  });

  it("draws the path and puts the number on the same side, so the numbers do not overlap", () => {
    const a = box("a", 0, 0);
    const b = box("b", 200, 100);
    expect(edgePath(a, b, 0, 28)).toBe("M78 40 C78 70 278 70 278 100");
    expect(edgePath(b, a, 0, -28)).toBe("M222 100 C222 70 22 70 22 40");
    expect(edgeLabelAt(a, b, 28).x).toBe(178);
    expect(edgeLabelAt(b, a, -28).x).toBe(122);
  });
});

describe("the number of a short edge", () => {
  it("lies beside the line, on the side of the shift, where the boxes are close", () => {
    const top = box("a", 0, 0);
    const near = box("b", 0, 70);
    const far = box("c", 0, 140);
    expect(edgeLabelAt(top, near).x).toBe(top.x + top.width / 2 + 36);
    expect(edgeLabelAt(near, top, -28).x).toBe(near.x + near.width / 2 - 28 - 36);
    expect(edgeLabelAt(top, far).x).toBe(top.x + top.width / 2);
  });

  it("moves to the left of the line where it would be cut at the right edge of the picture", () => {
    const top = box("a", 100, 0);
    const near = box("b", 100, 70);
    const middle = top.x + top.width / 2;
    expect(edgeLabelAt(top, near, 0, 0, middle + 36 + 22).x).toBe(middle + 36);
    expect(edgeLabelAt(top, near, 0, 0, middle + 36 + 21).x).toBe(middle - 36);
  });

  it("stays inside a very narrow picture where neither side of the line has room", () => {
    const top = box("a", 0, 0);
    const near = box("b", 0, 70);
    const narrow = 60;
    const half = 22;
    const x = edgeLabelAt(top, near, 0, 0, narrow).x;
    expect(x).toBeGreaterThanOrEqual(half);
    expect(x).toBeLessThanOrEqual(narrow - half);
    expect(edgeLabelAt(top, near, 0, 0, half).x).toBe(half / 2);
  });
});

describe("bands", () => {
  it("are drawn 8 units apart: each gives up half of the gap at the top and at the bottom", () => {
    expect(bandPlace({ y: 0, height: 60 })).toEqual({ y: 4, height: 52 });
    expect(bandPlace({ y: 60, height: 60 })).toEqual({ y: 64, height: 52 });
    expect(bandPlace({ y: 0, height: 6 }).height).toBe(0);
  });
});

describe("probable edges", () => {
  const edge = { from: "a", to: "b" };

  it("are drawn in colour only where they touch the selection", () => {
    expect(probableTouches(edge, null)).toBe(false);
    expect(probableTouches(edge, "a")).toBe(true);
    expect(probableTouches(edge, "c")).toBe(false);
  });

  it("are full at rest and where they touch, and step back apart from the selection with 'weak' on", () => {
    expect(probableOpacity(edge, null, true)).toBe(1);
    expect(probableOpacity(edge, "a", true)).toBe(1);
    expect(probableOpacity(edge, "c", false)).toBe(1);
    expect(probableOpacity(edge, "c", true)).toBe(0.35);
  });
});

describe("neighbours", () => {
  const links = [
    link("ui", "core", 5),
    link("ui", "db", 2),
    link("db", "core", 3),
    link("ui", "ui", 9),
  ];

  it("lists what a layer uses and what uses it, and sums the references", () => {
    const result = neighboursOf("ui", links);
    expect(result.uses.map((item) => item.to)).toEqual(["core", "db"]);
    expect(result.usedBy).toEqual([]);
    expect(result.references).toBe(7);
    expect(neighboursOf("core", links).usedBy.map((item) => item.from)).toEqual(["ui", "db"]);
  });

  it("lists the breaks of the layering, most references first", () => {
    const broken = violations([link("a", "b", 1, true), link("c", "d", 4, true), link("e", "f")]);
    expect(broken.map((item) => item.from)).toEqual(["c", "a"]);
  });
});

describe("viewport", () => {
  it("fits the picture into the area, centred, and never enlarges it", () => {
    expect(fit({ width: 1000, height: 500 }, { width: 564, height: 400 })).toEqual({
      scale: 0.5,
      x: 32,
      y: 75,
    });
    expect(fit({ width: 10, height: 10 }, { width: 500, height: 500 }).scale).toBe(1);
    expect(fit({ width: 0, height: 0 }, { width: 500, height: 500 })).toEqual({
      scale: 1,
      x: 0,
      y: 0,
    });
  });

  it("zooms around the pointer so that the point under it stays", () => {
    const view = { scale: 1, x: 0, y: 0 };
    const zoomed = zoomAt(view, -5, { x: 100, y: 50 });
    expect(zoomed.scale).toBeGreaterThan(1);
    expect(100 * (zoomed.scale - 1) + zoomed.x).toBeCloseTo(0);
    expect(zoomAt(view, 1000, { x: 0, y: 0 }).scale).toBe(0.2);
    expect(zoomAt(view, -1000, { x: 0, y: 0 }).scale).toBe(3);
  });

  it("pans by the distance of the pointer", () => {
    expect(pan({ scale: 2, x: 1, y: 2 }, 10, -5)).toEqual({ scale: 2, x: 11, y: -3 });
  });
});

describe("resetGraph", () => {
  it("leaves the type level, because the focus it needs is forgotten", () => {
    setGraphLevel(LEVEL.types);
    setGraphFocus(7);
    resetGraph();
    expect(graphLevel()).toBe(LEVEL.layers);
    setGraphLevel(LEVEL.namespaces);
    resetGraph();
    expect(graphLevel()).toBe(LEVEL.namespaces);
  });
});

describe("relatedTo", () => {
  it("is empty of meaning while nothing is selected", () => {
    expect(relatedTo(null, [link("a", "b")], false)).toBeNull();
  });

  it("holds the selection and its direct neighbours, and no other box", () => {
    const links = [link("a", "b"), link("c", "a"), link("d", "e"), link("a", "a")];
    expect([...relatedTo("a", links, false)!].sort()).toEqual(["a", "b", "c"]);
  });

  it("counts only the edges that are drawn", () => {
    const links = [link("a", "b", 1, true), link("a", "c")];
    expect([...relatedTo("a", links, true)!].sort()).toEqual(["a", "b"]);
  });
});
