import { describe, expect, it } from "vitest";
import { analyse, foldFlow } from "./fold";

import type { FlowEdge, FlowNode } from "./types";

/** The budgets are about four times what was measured (analysing about 80 ms, folding about 20 ms,
 * opening a branch about 15 ms on 2,003 nodes), not generous. */
const FOLD_BUDGET_MS = 100;
const ANALYSE_BUDGET_MS = 300;

const node = (kind: FlowNode["kind"], line: number | null = null): FlowNode => ({
  kind,
  first_line: line,
  last_line: line,
});
const edge = (from: number, to: number, kind: FlowEdge["kind"] = "next"): FlowEdge => ({
  from,
  to,
  kind,
});

/** start -> if(1); yes -> a(2) -> b(3) -> c(4); no -> c(4); c(4) -> end. The branch of the `if` is
 * a(2) and b(3); c(4) is where both ways meet again, so it is not folded away. */
const BRANCHY = {
  nodes: [
    node("start"),
    node("decision", 1),
    node("step", 2),
    node("step", 3),
    node("step", 4),
    node("end"),
  ],
  edges: [edge(0, 1), edge(1, 2, "yes"), edge(2, 3), edge(3, 4), edge(1, 4, "no"), edge(4, 5)],
};

describe("foldFlow", () => {
  it("shows the whole graph while it is not larger than the limit", () => {
    const shown = foldFlow({ ...BRANCHY, max_nodes: 6 }, new Set());
    expect(shown.nodes.map((n) => n.id)).toEqual([0, 1, 2, 3, 4, 5]);
    expect(shown.edges).toHaveLength(BRANCHY.edges.length);
  });

  it("folds the inner branch of a decision into one box that says how much it hides", () => {
    const shown = foldFlow({ ...BRANCHY, max_nodes: 5 }, new Set());
    const folded = shown.nodes.find((n) => n.kind === "folded");
    expect(folded?.owner).toBe(1);
    expect(folded?.hidden).toBe(2);
    expect(folded?.first_line).toBe(2);
    expect(folded?.last_line).toBe(3);
    expect(shown.nodes.map((n) => n.id).filter((id) => id === 2 || id === 3)).toEqual([]);
    const at = (id: number) => shown.nodes.findIndex((n) => n.id === id);
    const holder = shown.nodes.indexOf(folded as (typeof shown.nodes)[number]);
    const edges = shown.edges.map((e) => `${e.from}>${e.to}:${e.kind}`);
    expect(edges).toContain(`${at(1)}>${holder}:yes`);
    expect(edges).toContain(`${holder}>${at(4)}:next`);
    expect(edges).toContain(`${at(1)}>${at(4)}:no`);
  });

  it("leaves a branch open that the user unfolded", () => {
    const shown = foldFlow({ ...BRANCHY, max_nodes: 5 }, new Set([1]));
    expect(shown.nodes.some((n) => n.kind === "folded")).toBe(false);
  });

  it("keeps the way back of a loop from its folded body to its head", () => {
    const loop = {
      nodes: [node("start"), node("loop", 1), node("step", 2), node("step", 3), node("end")],
      edges: [edge(0, 1), edge(1, 2, "yes"), edge(2, 3), edge(3, 1, "back"), edge(1, 4, "no")],
      max_nodes: 4,
    };
    const shown = foldFlow(loop, new Set());
    const holder = shown.nodes.findIndex((n) => n.kind === "folded");
    const head = shown.nodes.findIndex((n) => n.id === 1);
    expect(shown.edges).toContainEqual({ from: holder, to: head, kind: "back" });
  });

  it("does not fold a branch that hides fewer than two nodes", () => {
    const small = {
      nodes: [node("start"), node("decision", 1), node("step", 2), node("end")],
      edges: [edge(0, 1), edge(1, 2, "yes"), edge(2, 3), edge(1, 3, "no")],
      max_nodes: 2,
    };
    expect(foldFlow(small, new Set()).nodes).toHaveLength(4);
  });
});

/** A function of `depth` decisions inside each other, each with a join behind it: 2 * depth + 3 nodes. */
function nested(depth: number) {
  const nodes: FlowNode[] = [
    node("start"),
    ...Array.from({ length: depth }, () => node("decision", 1)),
  ];
  const joins = Array.from({ length: depth }, () => nodes.push(node("step", 2)) - 1);
  const last = nodes.push(node("step", 3)) - 1;
  const end = nodes.push(node("end")) - 1;
  const edges = [edge(0, 1), edge(1 + depth - 1, last, "yes"), edge(last, joins[depth - 1] ?? 0)];
  for (let level = 1; level <= depth; level += 1) {
    const join = joins[level - 1] ?? 0;
    edges.push(edge(level, join, "no"));
    if (level < depth) {
      edges.push(edge(level, level + 1, "yes"), edge(joins[level] ?? 0, join));
    }
  }
  edges.push(edge(joins[0] ?? 0, end));
  return { nodes, edges, max_nodes: 60 };
}

describe("foldFlow on a big function", () => {
  it("folds 2,003 nodes inside each other quickly and opens a branch quickly", () => {
    const flow = nested(1000);
    const found = analyse(flow.nodes, flow.edges);
    const first = performance.now();
    const shown = foldFlow(flow, new Set(), found);
    const folding = performance.now() - first;
    expect(flow.nodes).toHaveLength(2003);
    expect(shown.nodes.length).toBeLessThanOrEqual(60);
    const second = performance.now();
    foldFlow(flow, new Set([1]), found);
    const opening = performance.now() - second;
    expect(folding).toBeLessThan(FOLD_BUDGET_MS);
    expect(opening).toBeLessThan(FOLD_BUDGET_MS);
  });

  it("analyses 2,003 nodes inside each other quickly", () => {
    const flow = nested(1000);
    const first = performance.now();
    analyse(flow.nodes, flow.edges);
    const took = performance.now() - first;
    expect(took).toBeLessThan(ANALYSE_BUDGET_MS);
  });
});
