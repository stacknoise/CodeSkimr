import { FOLDABLE_KINDS, MIN_FOLDED, FOLDED_KIND, NEXT_KIND } from "./consts";
import type { FlowEdge, FlowNode } from "./types";

/** A node of the shown graph: a node of the answer (`id` is its index there), or a placeholder
 * for the inner branch of the node `owner` that is folded (`hidden` counts the nodes it hides). */
export interface ShownNode extends FlowNode {
  id: number;
  /** The decision, loop or `try` whose inner branch the placeholder stands for. */
  owner?: number;
  hidden?: number;
}

/** The graph that is shown: the nodes, and the edges between their positions in `nodes`. */
export interface Shown {
  nodes: ShownNode[];
  edges: FlowEdge[];
}

/** The nodes that can be reached from `from` along the edges that go on, without entering `skip`. */
function reach(from: number, skip: number | undefined, out: readonly number[][]): Set<number> {
  const seen = new Set<number>();
  const todo = [from];
  while (todo.length > 0) {
    const at = todo.pop() ?? from;
    if (at === skip || seen.has(at)) {
      continue;
    }
    seen.add(at);
    todo.push(...(out[at] ?? []));
  }
  return seen;
}

/** The ways on out of every node (the `back` edges return upwards and are left out). */
function waysOn(count: number, edges: readonly FlowEdge[]): number[][] {
  const out: number[][] = Array.from({ length: count }, () => []);
  for (const edge of edges) {
    if (edge.kind !== "back") {
      out[edge.from]?.push(edge.to);
    }
  }
  return out;
}

/** The inner nodes of the branch `owner` opens: those that only can be reached through it and that
 * not every way out of it passes (so the join behind a branch is not among them). */
function innerOf(owner: number, kinds: readonly FlowNode[], out: readonly number[][]): Set<number> {
  const start = kinds.findIndex((node) => node.kind === "start");
  const end = kinds.findIndex((node) => node.kind === "end");
  const outside = reach(start, owner, out);
  const inner = new Set<number>();
  for (const node of reach(owner, undefined, out)) {
    if (node !== owner && node !== end && !outside.has(node) && reach(owner, node, out).has(end)) {
      inner.add(node);
    }
  }
  return inner;
}

/** The inner nodes of every node that opens a branch worth folding (two nodes or more). */
function branches(
  nodes: readonly FlowNode[],
  edges: readonly FlowEdge[],
): Map<number, Set<number>> {
  const out = waysOn(nodes.length, edges);
  const found = new Map<number, Set<number>>();
  nodes.forEach((node, index) => {
    if (FOLDABLE_KINDS.has(node.kind)) {
      const inner = innerOf(index, nodes, out);
      if (inner.size >= MIN_FOLDED) {
        found.set(index, inner);
      }
    }
  });
  return found;
}

/** The nodes that are not shown when the branches of `folded` are folded. */
function hiddenBy(folded: readonly number[], found: Map<number, Set<number>>): Set<number> {
  return new Set(folded.flatMap((owner) => [...(found.get(owner) ?? [])]));
}

/** How many nodes are shown when the branches of `folded` are folded: the rest and one
 * placeholder for every branch that is not itself inside a folded one. */
function shownCount(total: number, folded: readonly number[], found: Map<number, Set<number>>) {
  const hidden = hiddenBy(folded, found);
  return total - hidden.size + folded.filter((owner) => !hidden.has(owner)).length;
}

/** How many branches each node lies in: a branch that lies in another one is an inner branch. */
function depthOf(owner: number, found: Map<number, Set<number>>): number {
  return [...found.entries()].filter(([other, inner]) => other !== owner && inner.has(owner))
    .length;
}

/** Chooses the branches to fold until at most `max` nodes are shown: inner branches first, the
 * biggest of them first; the branches in `open` stay unfolded. */
export function chooseFolds(
  nodes: readonly FlowNode[],
  edges: readonly FlowEdge[],
  max: number,
  open: ReadonlySet<number>,
): { folded: number[]; found: Map<number, Set<number>> } {
  const found = branches(nodes, edges);
  const folded: number[] = [];
  const candidates = [...found.keys()].filter((owner) => !open.has(owner));
  while (shownCount(nodes.length, folded, found) > max) {
    const hidden = hiddenBy(folded, found);
    const rest = candidates.filter((owner) => !folded.includes(owner) && !hidden.has(owner));
    const inner = rest.filter((owner) => depthOf(owner, found) > 0);
    const pool = inner.length > 0 ? inner : rest;
    const size = (owner: number) =>
      [...(found.get(owner) ?? [])].filter((n) => !hidden.has(n)).length;
    const best = pool.sort((a, b) => size(b) - size(a) || a - b)[0];
    if (best === undefined || size(best) < MIN_FOLDED) {
      break;
    }
    folded.push(best);
  }
  return { folded, found };
}

/** The graph of the answer as it is shown: with the inner branches folded while it has more nodes
 * than `max_nodes` (ADR 0158), except the branches in `open`, which the user unfolded. */
export function foldFlow(
  flow: { nodes: readonly FlowNode[]; edges: readonly FlowEdge[]; max_nodes: number },
  open: ReadonlySet<number>,
): Shown {
  const { folded, found } = chooseFolds(flow.nodes, flow.edges, flow.max_nodes, open);
  const hidden = hiddenBy(folded, found);
  const owners = folded.filter((owner) => !hidden.has(owner));
  const nodes: ShownNode[] = [];
  const position = new Map<number, number>();
  flow.nodes.forEach((node, id) => {
    if (!hidden.has(id)) {
      position.set(id, nodes.length);
      nodes.push({ ...node, id });
    }
  });
  const holder = new Map<number, number>();
  for (const owner of owners) {
    holder.set(owner, nodes.length);
    nodes.push(placeholder(flow.nodes, owner, found.get(owner) ?? new Set(), flow.nodes.length));
  }
  const ownerOf = (id: number) => owners.find((owner) => found.get(owner)?.has(id));
  return { nodes, edges: rewire(flow.edges, { position, holder, hidden, ownerOf }) };
}

/** The placeholder of the inner branch of `owner`, with the lines the branch covers. */
function placeholder(
  nodes: readonly FlowNode[],
  owner: number,
  inner: ReadonlySet<number>,
  base: number,
): ShownNode {
  const lines = [...inner].flatMap((id) => {
    const node = nodes[id];
    return node === undefined || node.first_line === null || node.last_line === null
      ? []
      : [node.first_line, node.last_line];
  });
  return {
    kind: FOLDED_KIND,
    first_line: lines.length === 0 ? null : Math.min(...lines),
    last_line: lines.length === 0 ? null : Math.max(...lines),
    id: base + owner,
    owner,
    hidden: inner.size,
  };
}

/** Where the nodes went when branches were folded. */
interface Moves {
  position: Map<number, number>;
  holder: Map<number, number>;
  hidden: Set<number>;
  ownerOf: (id: number) => number | undefined;
}

/** The edges of the shown graph: the edges between shown nodes stay, the edges into a folded
 * branch end at its placeholder, the edges out of it start there, the rest is dropped. */
function rewire(edges: readonly FlowEdge[], moves: Moves): FlowEdge[] {
  const kept = new Map<string, FlowEdge>();
  const into = new Map<number, Set<FlowEdge["kind"]>>();
  for (const edge of edges) {
    const from = moves.hidden.has(edge.from) ? moves.ownerOf(edge.from) : undefined;
    const to = moves.hidden.has(edge.to) ? moves.ownerOf(edge.to) : undefined;
    if (from !== undefined && to === from) {
      continue;
    }
    if (to !== undefined && !moves.hidden.has(edge.from)) {
      into.set(to, new Set([...(into.get(to) ?? []), edge.kind]));
      continue;
    }
    const start = from === undefined ? moves.position.get(edge.from) : moves.holder.get(from);
    const end = moves.position.get(edge.to);
    if (start !== undefined && end !== undefined) {
      kept.set(`${start}>${end}>${edge.kind}`, { from: start, to: end, kind: edge.kind });
    }
  }
  return [...kept.values(), ...entries(into, moves)];
}

/** The edges from the node that opens a folded branch to the placeholder of the branch. */
function entries(into: Map<number, Set<FlowEdge["kind"]>>, moves: Moves): FlowEdge[] {
  return [...into].flatMap(([owner, kinds]) => {
    const from = moves.position.get(owner);
    const to = moves.holder.get(owner);
    if (from === undefined || to === undefined) {
      return [];
    }
    return [{ from, to, kind: kinds.size === 1 ? ([...kinds][0] ?? NEXT_KIND) : NEXT_KIND }];
  });
}
