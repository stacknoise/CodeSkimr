import { describe, expect, it } from "vitest";
import { GEOMETRY } from "./consts";
import { layersOf, layoutFlow } from "./layout";
import type { FlowEdge, FlowNode } from "./types";

const node = (kind: FlowNode["kind"]): FlowNode => ({ kind, first_line: null, last_line: null });
const edge = (from: number, to: number, kind: FlowEdge["kind"] = "next"): FlowEdge => ({
  from,
  to,
  kind,
});

describe("layersOf", () => {
  it("puts every node below everything that leads to it", () => {
    // 0 -> 1, 1 -yes-> 2, 1 -no-> 3, 2 -> 3, 3 -> 4
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(1, 3, "no"), edge(2, 3), edge(3, 4)];
    expect(layersOf(5, edges)).toEqual([0, 1, 2, 3, 4]);
  });

  it("ignores back edges, but puts what follows a loop below its body", () => {
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(2, 1, "back"), edge(1, 3, "no")];
    expect(layersOf(4, edges)).toEqual([0, 1, 2, 3]);
  });
});

describe("layoutFlow", () => {
  it("draws a straight line one box below the other, centred", () => {
    const picture = layoutFlow(
      [node("start"), node("step"), node("end")],
      [edge(0, 1), edge(1, 2)],
    );
    const centres = picture.boxes.map((box) => box.x + box.width / 2);
    expect(new Set(centres).size).toBe(1);
    const tops = picture.boxes.map((box) => box.y);
    expect(tops).toEqual([...tops].sort((a, b) => a - b));
    expect(new Set(tops).size).toBe(3);
    expect(picture.arrows).toHaveLength(2);
  });

  it("puts the two ways out of a decision side by side", () => {
    const nodes = [node("start"), node("decision"), node("step"), node("step"), node("end")];
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(1, 3, "no"), edge(2, 4), edge(3, 4)];
    const { boxes } = layoutFlow(nodes, edges);
    expect(boxes[2]?.y).toBe(boxes[3]?.y);
    expect(boxes[2]?.x).toBeLessThan(boxes[3]?.x ?? 0);
  });

  it("leads a back edge round the right side and makes the picture wider for it", () => {
    const nodes = [node("start"), node("loop"), node("step"), node("end")];
    const looped = layoutFlow(nodes, [
      edge(0, 1),
      edge(1, 2, "yes"),
      edge(1, 3, "no"),
      edge(2, 1, "back"),
    ]);
    expect(looped.width).toBeGreaterThan(Math.max(...looped.boxes.map((box) => box.x + box.width)));
    const back = looped.arrows.find((arrow) => arrow.kind === "back");
    expect(back?.path.startsWith("M")).toBe(true);
    expect(back?.labelX).toBeGreaterThan(Math.max(...looped.boxes.map((box) => box.x + box.width)));
  });

  it("keeps every box inside the picture", () => {
    const nodes = [node("start"), node("decision"), node("step"), node("step"), node("end")];
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(1, 3, "no"), edge(2, 4), edge(3, 4)];
    const picture = layoutFlow(nodes, edges);
    for (const box of picture.boxes) {
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(picture.width);
      expect(box.y + box.height).toBeLessThanOrEqual(picture.height);
    }
  });

  it("puts the word of a decision edge beside the line, on the side it leans to", () => {
    const nodes = [node("start"), node("decision"), node("step"), node("step"), node("end")];
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(1, 3, "no"), edge(2, 4), edge(3, 4)];
    const picture = layoutFlow(nodes, edges);
    const decision = picture.boxes[1];
    const centre = (decision?.x ?? 0) + (decision?.width ?? 0) / 2;
    const yes = picture.arrows.find((arrow) => arrow.kind === "yes");
    const no = picture.arrows.find((arrow) => arrow.kind === "no");
    expect(yes?.labelAnchor).toBe("end");
    expect(yes?.labelX).toBeLessThan(centre);
    expect(no?.labelAnchor).toBe("start");
    expect(no?.labelX).toBeGreaterThan(centre);
    // the word stands between the start and the end of the curve, not on a box (the line leaves the box straight down first)
    const top = (decision?.y ?? 0) + (decision?.height ?? 0);
    expect(yes?.labelY).toBeGreaterThan(top);
    expect(yes?.labelY).toBeLessThan(picture.boxes[2]?.y ?? 0);
  });

  it("puts the word of a back edge outside the right side of the picture", () => {
    const nodes = [node("start"), node("loop"), node("step"), node("end")];
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(2, 1, "back"), edge(1, 3, "no")];
    const picture = layoutFlow(nodes, edges);
    const back = picture.arrows.find((arrow) => arrow.kind === "back");
    const right = Math.max(...picture.boxes.map((box) => box.x + box.width));
    expect(back?.labelAnchor).toBe("start");
    expect(back?.labelX).toBeGreaterThan(right);
  });

  it("keeps the two words of a decision apart and puts a straight edge's word beside it", () => {
    const nodes = [node("start"), node("decision"), node("step"), node("step"), node("end")];
    const picture = layoutFlow(nodes, [
      edge(0, 1),
      edge(1, 2, "yes"),
      edge(1, 3, "no"),
      edge(2, 4),
      edge(3, 4),
    ]);
    const yes = picture.arrows.find((arrow) => arrow.kind === "yes");
    const no = picture.arrows.find((arrow) => arrow.kind === "no");
    // the "end" anchored word grows to the left, the "start" one to the right: they never meet
    expect((no?.labelX ?? 0) - (yes?.labelX ?? 0)).toBeGreaterThanOrEqual(GEOMETRY.labelDx * 2);
    const straight = layoutFlow([node("start"), node("step")], [edge(0, 1)]).arrows[0];
    const first = layoutFlow([node("start"), node("step")], [edge(0, 1)]).boxes[0];
    expect(straight?.labelX).toBeCloseTo(
      (first?.x ?? 0) + (first?.width ?? 0) / 2 + GEOMETRY.labelDx,
      5,
    );
  });

  it("leads an edge that skips rows through a lane beside the boxes, not through them", () => {
    // 0 start -> 1 decision; yes -> 2 return -> 5 end (skips rows); no -> 3 step -> 4 step -> 5
    const nodes = [
      node("start"),
      node("decision"),
      node("return"),
      node("step"),
      node("step"),
      node("end"),
    ];
    const edges = [
      edge(0, 1),
      edge(1, 2, "yes"),
      edge(1, 3, "no"),
      edge(3, 4),
      edge(2, 5),
      edge(4, 5),
    ];
    const picture = layoutFlow(nodes, edges);
    const skipping = picture.arrows.find((arrow) => arrow.from === 2 && arrow.to === 5);
    const passed = picture.boxes[4];
    const numbers = (skipping?.path.match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number);
    const xs = numbers.filter((_, index) => index % 2 === 0);
    // the curve has a point (the lane) that lies outside the box it passes
    const left = (passed?.x ?? 0) - 1;
    expect(xs.some((x) => x < left)).toBe(true);
  });

  it("puts what follows a loop below its body and leads the way out round the left", () => {
    const nodes = [node("start"), node("loop"), node("step"), node("end")];
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(2, 1, "back"), edge(1, 3, "no")];
    const { boxes } = layoutFlow(nodes, edges);
    expect(boxes[3]?.y).toBeGreaterThan(boxes[2]?.y ?? 0);
    const centre = (index: number): number =>
      (boxes[index]?.x ?? 0) + (boxes[index]?.width ?? 0) / 2;
    expect(centre(3)).toBeCloseTo(centre(1));
  });
  it("lets two lines that reach the same box end at different points of its top", () => {
    const nodes = [node("start"), node("decision"), node("step"), node("end")];
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(1, 3, "no"), edge(2, 3)];
    const { arrows } = layoutFlow(nodes, edges);
    const ends = arrows
      .filter((arrow) => arrow.to === 3)
      .map((arrow) => arrow.path.match(/-?\d+(?:\.\d+)?/g)?.slice(-2)[0]);
    expect(ends).toHaveLength(2);
    expect(ends[0]).not.toBe(ends[1]);
  });
});

describe("layoutFlow right angles", () => {
  it("draws every edge with straight horizontal and vertical pieces only", () => {
    const nodes = [node("start"), node("decision"), node("step"), node("step"), node("end")];
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(1, 3, "no"), edge(2, 4), edge(3, 4)];
    for (const arrow of layoutFlow(nodes, edges).arrows) {
      expect(arrow.path).not.toMatch(/C/);
      const points = (arrow.path.match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number);
      for (let i = 2; i + 1 < points.length; i += 2) {
        const sameX = points[i] === points[i - 2];
        const sameY = points[i + 1] === points[i - 1];
        expect(sameX || sameY).toBe(true);
      }
    }
  });
});

describe("the way out of a loop", () => {
  it("runs down one lane past the boxes of the rows it passes", () => {
    const nodes = [
      node("start"),
      node("loop"),
      node("step"),
      node("decision"),
      node("step"),
      node("step"),
      node("end"),
    ];
    const edges = [
      edge(0, 1),
      edge(1, 2, "yes"),
      edge(2, 3),
      edge(3, 4, "yes"),
      edge(3, 5, "no"),
      edge(4, 1, "back"),
      edge(5, 1, "back"),
      edge(1, 6, "no"),
    ];
    const way = layoutFlow(nodes, edges).arrows.find(
      (arrow) => arrow.kind === "no" && arrow.from === 1,
    );
    const xs = [...(way?.path.matchAll(/[ML]([-\d.]+)[ ,]/g) ?? [])].map((hit) => hit[1]);
    // start, the lane, the lane again at the bottom, the end: three distinct x at most
    expect(new Set(xs).size).toBeLessThanOrEqual(3);
  });
});

/** A loop whose body is a branch: two steps side by side, each with a way back. */
const BRANCH_IN_LOOP = {
  nodes: [node("start"), node("loop"), node("decision"), node("step"), node("step")],
  edges: [
    edge(0, 1),
    edge(1, 2, "yes"),
    edge(2, 3, "yes"),
    edge(2, 4, "no"),
    edge(3, 1, "back"),
    edge(4, 1, "back"),
  ],
};

describe("the way back of a loop", () => {
  it("does not run through the box beside the one it leaves", () => {
    const picture = layoutFlow(BRANCH_IN_LOOP.nodes, BRANCH_IN_LOOP.edges);
    const left = picture.boxes[3];
    const back = picture.arrows.find((arrow) => arrow.kind === "back" && arrow.from === 3);
    // The line starts at the bottom of the left box, not at its right side beside the other box.
    const start = back?.path.match(/^M([-\d.]+) ([-\d.]+)/);
    expect(Number(start?.[2])).toBe((left?.y ?? 0) + (left?.height ?? 0));
  });
});

describe("the words of the ways back", () => {
  it("stand at different heights when a loop has two ways back", () => {
    const words = layoutFlow(BRANCH_IN_LOOP.nodes, BRANCH_IN_LOOP.edges)
      .arrows.filter((arrow) => arrow.kind === "back")
      .map((arrow) => arrow.labelY);
    expect(Math.abs((words[0] ?? 0) - (words[1] ?? 0))).toBeGreaterThanOrEqual(GEOMETRY.labelStep);
  });

  it("leads the way back of a loop next to the loop, not along the widest row of the picture", () => {
    // A wide row (a decision with three ways) stands above a small loop.
    const nodes = [
      node("start"),
      node("decision"),
      node("step"),
      node("step"),
      node("step"),
      node("loop"),
      node("step"),
      node("end"),
    ];
    const edges = [
      edge(0, 1),
      edge(1, 2, "case"),
      edge(1, 3, "case"),
      edge(1, 4, "case"),
      edge(2, 5),
      edge(3, 5),
      edge(4, 5),
      edge(5, 6, "yes"),
      edge(6, 5, "back"),
      edge(5, 7, "no"),
    ];
    const { boxes, arrows } = layoutFlow(nodes, edges);
    const wide = Math.max(...boxes.map((box) => box.x + box.width));
    const loopRight = Math.max(...[5, 6].map((i) => (boxes[i]?.x ?? 0) + (boxes[i]?.width ?? 0)));
    const back = arrows.find((arrow) => arrow.kind === "back");
    expect(wide).toBeGreaterThan(loopRight + 2 * GEOMETRY.loopLane);
    expect(back?.labelX).toBeLessThan(wide);
  });

  it("keeps the way back right of a forward edge that runs past the loop on the right", () => {
    // 1 -yes-> 5 runs past the rows of the loop 2 .. 3 on its way to 5.
    const nodes = [
      node("start"),
      node("decision"),
      node("loop"),
      node("step"),
      node("step"),
      node("end"),
    ];
    const edges = [
      edge(0, 1),
      edge(1, 2, "no"),
      edge(1, 5, "yes"),
      edge(2, 3, "yes"),
      edge(3, 2, "back"),
      edge(2, 4, "no"),
      edge(4, 5),
    ];
    const { arrows } = layoutFlow(nodes, edges);
    const back = arrows.find((arrow) => arrow.kind === "back");
    const past = arrows.find((arrow) => arrow.from === 1 && arrow.to === 5);
    const xs = [...(past?.path ?? "").matchAll(/[ML](-?[\d.]+) /g)].map((match) =>
      Number(match[1]),
    );
    const passX = Math.max(...xs);
    expect(back?.labelX).toBeGreaterThan(passX);
  });
});
