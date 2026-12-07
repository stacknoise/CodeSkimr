import type { ExplainAnswer, FlowEdge } from "../explain/types";
import { FRAME, KIND, NONE, WAY } from "./consts";

/** A stretch of lines of one function that a loop or a branch holds. */
export interface Frame {
  kind: (typeof FRAME)[keyof typeof FRAME];
  first: number;
  last: number;
}

type Flow = ExplainAnswer["flow"];

/** The nodes that can be reached from `start` without passing through `stop` or a way back. */
function reach(edges: FlowEdge[], start: number, stop: number): Set<number> {
  const seen = new Set<number>();
  const todo = [start];
  while (todo.length > 0) {
    const at = todo.pop() ?? NONE;
    if (at === stop || seen.has(at)) {
      continue;
    }
    seen.add(at);
    edges
      .filter((edge) => edge.from === at && edge.kind !== WAY.back)
      .forEach((edge) => todo.push(edge.to));
  }
  return seen;
}

/** The lines the given nodes cover, `null` for nodes without lines. */
function span(flow: Flow, nodes: Iterable<number>): [number, number] | null {
  const lines = [...nodes].flatMap((at) => {
    const node = flow.nodes[at];
    return node?.first_line != null && node.last_line != null
      ? [node.first_line, node.last_line]
      : [];
  });
  return lines.length === 0 ? null : [Math.min(...lines), Math.max(...lines)];
}

function target(edges: FlowEdge[], from: number, kind: FlowEdge["kind"]): number | null {
  return edges.find((edge) => edge.from === from && edge.kind === kind)?.to ?? null;
}

/** The nodes of one way out of a branch or loop: what only that way reaches. */
function only(flow: Flow, from: number, other: number | null, head: number): Set<number> {
  const mine = reach(flow.edges, from, head);
  const theirs = other === null ? new Set<number>() : reach(flow.edges, other, head);
  return new Set([...mine].filter((at) => !theirs.has(at)));
}

function framesOfNode(flow: Flow, at: number): Frame[] {
  const node = flow.nodes[at];
  const yes = target(flow.edges, at, WAY.yes);
  const no = target(flow.edges, at, WAY.no);
  if (node === undefined || yes === null) {
    return [];
  }
  const head = span(flow, [at]);
  const inside = span(flow, only(flow, yes, no, at));
  if (node.kind === KIND.loop) {
    return inside === null || head === null
      ? []
      : [
          {
            kind: FRAME.loop,
            first: Math.min(head[0], inside[0]),
            last: Math.max(head[1], inside[1]),
          },
        ];
  }
  const outside = no === null ? null : span(flow, only(flow, no, yes, at));
  return [
    ...(inside === null ? [] : [{ kind: FRAME.then, first: inside[0], last: inside[1] }]),
    ...(outside === null ? [] : [{ kind: FRAME.otherwise, first: outside[0], last: outside[1] }]),
  ];
}

/** The frames of a function: its loops and the two ways of its branches, from the flow of its
 * code (ADR 0158). A node of kind `guard` (an early exit) holds no frame. */
export function framesOf(flow: Flow): Frame[] {
  return flow.nodes.flatMap((node, at) =>
    node.kind === KIND.loop || node.kind === KIND.decision ? framesOfNode(flow, at) : [],
  );
}
