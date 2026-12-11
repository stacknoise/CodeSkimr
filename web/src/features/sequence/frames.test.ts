import { describe, expect, it } from "vitest";
import type { FlowEdge, FlowNode } from "../explain/types";
import { framesOf } from "./frames";

const node = (kind: FlowNode["kind"], first: number | null = null, last = first): FlowNode => ({
  kind,
  first_line: first,
  last_line: last,
});
const edge = (from: number, to: number, kind: FlowEdge["kind"] = "next"): FlowEdge => ({
  from,
  to,
  kind,
});

describe("framesOf", () => {
  it("frames the body of a loop with its head", () => {
    // 0 start, 1 step(1), 2 loop(2), 3 step(3-4), 4 step(6), 5 end
    const flow = {
      nodes: [
        node("start"),
        node("step", 1),
        node("loop", 2),
        node("step", 3, 4),
        node("step", 6),
        node("end"),
      ],
      edges: [
        edge(0, 1),
        edge(1, 2),
        edge(2, 3, "yes"),
        edge(3, 2, "back"),
        edge(2, 4, "no"),
        edge(4, 5),
      ],
      max_nodes: 60,
    };
    expect(framesOf(flow)).toEqual([{ kind: "loop", first: 2, last: 4 }]);
  });

  it("frames the two ways of a branch and leaves out what follows it", () => {
    // 0 start, 1 decision(1), 2 step(2), 3 step(4), 4 step(6), 5 end
    const flow = {
      nodes: [
        node("start"),
        node("decision", 1),
        node("step", 2),
        node("step", 4),
        node("step", 6),
        node("end"),
      ],
      edges: [edge(0, 1), edge(1, 2, "yes"), edge(1, 3, "no"), edge(2, 4), edge(3, 4), edge(4, 5)],
      max_nodes: 60,
    };
    expect(framesOf(flow)).toEqual([
      { kind: "if", first: 2, last: 2 },
      { kind: "else", first: 4, last: 4 },
    ]);
  });

  it("frames only the then way of an if without else", () => {
    const flow = {
      nodes: [node("start"), node("decision", 1), node("step", 2), node("step", 4), node("end")],
      edges: [edge(0, 1), edge(1, 2, "yes"), edge(1, 3, "no"), edge(2, 3), edge(3, 4)],
      max_nodes: 60,
    };
    expect(framesOf(flow)).toEqual([{ kind: "if", first: 2, last: 2 }]);
  });
});
