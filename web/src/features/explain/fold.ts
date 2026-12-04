import { FOLDABLE_KINDS, MIN_FOLDED, FOLDED_KIND, NEXT_KIND, NODE, WAY } from "./consts";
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

/** The ways on and the ways in of every node (the `back` edges return upwards and are left out). */
function waysOf(count: number, edges: readonly FlowEdge[], forward: boolean): number[][] {
  const ways: number[][] = Array.from({ length: count }, () => []);
  for (const edge of edges) {
    if (edge.kind !== WAY.back) {
      ways[forward ? edge.from : edge.to]?.push(forward ? edge.to : edge.from);
    }
  }
  return ways;
}

/** The nodes in the order in which a depth first walk from `root` leaves them. */
function postorder(root: number, next: readonly number[][]): number[] {
  const order: number[] = [];
  const seen = new Set<number>([root]);
  const stack: Array<{ node: number; at: number }> = [{ node: root, at: 0 }];
  while (stack.length > 0) {
    const top = stack[stack.length - 1] as { node: number; at: number };
    const child = next[top.node]?.[top.at];
    top.at += 1;
    if (child === undefined) {
      order.push(top.node);
      stack.pop();
    } else if (!seen.has(child)) {
      seen.add(child);
      stack.push({ node: child, at: 0 });
    }
  }
  return order;
}

/** The immediate dominator of every node that `root` reaches (Cooper, Harvey and Kennedy): the last
 * node that all ways from `root` to it pass. The root is its own; unreachable nodes have none. */
function dominators(
  root: number,
  next: readonly number[][],
  before: readonly number[][],
): Array<number | undefined> {
  const order = postorder(root, next);
  const rank = new Map(order.map((node, index) => [node, index]));
  const idom: Array<number | undefined> = Array.from({ length: next.length }, () => undefined);
  idom[root] = root;
  const meet = (a: number, b: number): number => {
    let x = a;
    let y = b;
    while (x !== y) {
      x = (rank.get(x) ?? 0) < (rank.get(y) ?? 0) ? (idom[x] ?? root) : x;
      y = (rank.get(y) ?? 0) < (rank.get(x) ?? 0) ? (idom[y] ?? root) : y;
    }
    return x;
  };
  for (let changed = true; changed;) {
    changed = false;
    for (const node of [...order].reverse()) {
      const known = (before[node] ?? []).filter((p) => idom[p] !== undefined && rank.has(p));
      const [first, ...others] = known;
      if (node !== root && first !== undefined) {
        const found = others.reduce(meet, first);
        changed = changed || idom[node] !== found;
        idom[node] = found;
      }
    }
  }
  return idom;
}

/** The nodes below `owner` in the tree of the dominators, `owner` left out. */
function below(owner: number, tree: readonly number[][]): Set<number> {
  const found = new Set<number>();
  const todo = [...(tree[owner] ?? [])];
  while (todo.length > 0) {
    const node = todo.pop() as number;
    found.add(node);
    todo.push(...(tree[node] ?? []));
  }
  return found;
}

/** The inner nodes of every node that opens a branch worth folding (two nodes or more): those that
 * can only be reached through it and that not every way out of it passes, so the join behind a
 * branch is not among them. Computed once per answer, with the dominators of the graph. */
export function analyse(
  nodes: readonly FlowNode[],
  edges: readonly FlowEdge[],
): Map<number, Set<number>> {
  const forward = waysOf(nodes.length, edges, true);
  const backward = waysOf(nodes.length, edges, false);
  const start = nodes.findIndex((node) => node.kind === NODE.start);
  const end = nodes.findIndex((node) => node.kind === NODE.end);
  const idom = dominators(start, forward, backward);
  const ipdom = dominators(end, backward, forward);
  const tree: number[][] = Array.from({ length: nodes.length }, () => []);
  idom.forEach((parent, node) => {
    if (parent !== undefined && node !== start) {
      tree[parent]?.push(node);
    }
  });
  const found = new Map<number, Set<number>>();
  nodes.forEach((node, owner) => {
    if (FOLDABLE_KINDS.has(node.kind) && idom[owner] !== undefined) {
      const inner = below(owner, tree);
      for (let join = ipdom[owner]; join !== undefined && join !== end; join = ipdom[join]) {
        inner.delete(join);
      }
      inner.delete(end);
      if (inner.size >= MIN_FOLDED) {
        found.set(owner, inner);
      }
    }
  });
  return found;
}

/** The nodes that are not shown when the branches of `folded` are folded. */
function hiddenBy(folded: readonly number[], found: Map<number, Set<number>>): Set<number> {
  return new Set(folded.flatMap((owner) => [...(found.get(owner) ?? [])]));
}

/** How many branches lie in each branch: a branch that lies in another one is an inner branch. */
function depths(found: Map<number, Set<number>>): Map<number, number> {
  const depth = new Map<number, number>([...found.keys()].map((owner) => [owner, 0]));
  for (const inner of found.values()) {
    for (const node of inner) {
      if (depth.has(node)) {
        depth.set(node, (depth.get(node) ?? 0) + 1);
      }
    }
  }
  return depth;
}

/** Chooses the branches to fold until at most `max` nodes are shown: inner branches first, the
 * biggest of them first; the branches in `open` stay unfolded. One pass over the branches. */
export function chooseFolds(
  total: number,
  found: Map<number, Set<number>>,
  max: number,
  open: ReadonlySet<number>,
): number[] {
  const depth = depths(found);
  const size = (owner: number) => found.get(owner)?.size ?? 0;
  const order = [...found.keys()]
    .filter((owner) => !open.has(owner))
    .sort(
      (a, b) =>
        Number((depth.get(b) ?? 0) > 0) - Number((depth.get(a) ?? 0) > 0) ||
        size(b) - size(a) ||
        a - b,
    );
  const folded: number[] = [];
  const hidden = new Set<number>();
  let shown = total;
  for (const owner of order) {
    if (shown <= max) {
      break;
    }
    const inner = found.get(owner) ?? new Set<number>();
    const gone = [...inner].filter((node) => !hidden.has(node));
    const swallowed = folded.filter((other) => !hidden.has(other) && inner.has(other)).length;
    const gain = gone.length + swallowed - 1;
    if (!hidden.has(owner) && gain >= 1) {
      gone.forEach((node) => hidden.add(node));
      folded.push(owner);
      shown -= gain;
    }
  }
  return folded;
}

/** The graph of the answer as it is shown: with the inner branches folded while it has more nodes
 * than `max_nodes` (ADR 0158), except the branches in `open`, which the user unfolded. */
export function foldFlow(
  flow: { nodes: readonly FlowNode[]; edges: readonly FlowEdge[]; max_nodes: number },
  open: ReadonlySet<number>,
  found: Map<number, Set<number>> = analyse(flow.nodes, flow.edges),
): Shown {
  const folded = chooseFolds(flow.nodes.length, found, flow.max_nodes, open);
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
    const from = hiddenOwner(edge.from, moves);
    const to = hiddenOwner(edge.to, moves);
    if (from !== undefined && to === from) {
      continue;
    }
    if (to !== undefined && !moves.hidden.has(edge.from)) {
      into.set(to, new Set([...(into.get(to) ?? []), edge.kind]));
      continue;
    }
    keep(kept, edge, [from, moves]);
  }
  return [...kept.values(), ...entries(into, moves)];
}

/** The node that holds the folded branch `node` is part of; `undefined` for a shown node. */
function hiddenOwner(node: number, moves: Moves): number | undefined {
  return moves.hidden.has(node) ? moves.ownerOf(node) : undefined;
}

/** Keeps `edge` between the shown places of its ends: from the placeholder if it starts in a
 * folded branch (`from` names the owner). */
function keep(
  kept: Map<string, FlowEdge>,
  edge: FlowEdge,
  [from, moves]: [number | undefined, Moves],
) {
  const start = from === undefined ? moves.position.get(edge.from) : moves.holder.get(from);
  const end = moves.position.get(edge.to);
  if (start !== undefined && end !== undefined) {
    kept.set(`${start}>${end}>${edge.kind}`, { from: start, to: end, kind: edge.kind });
  }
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
