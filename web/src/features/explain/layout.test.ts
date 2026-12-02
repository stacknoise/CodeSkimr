import { describe, expect, it } from "vitest";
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

  it("ignores back edges, which return upwards", () => {
    const edges = [edge(0, 1), edge(1, 2, "yes"), edge(2, 1, "back"), edge(1, 3, "no")];
    expect(layersOf(4, edges)).toEqual([0, 1, 2, 2]);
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
    const plain = [edge(0, 1), edge(1, 2, "yes"), edge(1, 3, "no")];
    const withBack = [...plain, edge(2, 1, "back")];
    const flat = layoutFlow(nodes, plain);
    const looped = layoutFlow(nodes, withBack);
    expect(looped.width).toBeGreaterThan(flat.width);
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
});
