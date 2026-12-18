import {
  ANCHOR,
  BIAS,
  FALLBACK_KIND,
  GEOMETRY,
  BACK_DROP,
  BACK_EXIT,
  HALF,
  LABEL_SIDE,
  MAX_ROUNDS_FACTOR,
  NODE,
  PATH_COMMAND,
  WAY,
  PATH_SEPARATOR,
} from "./consts";
import type { FlowEdge, FlowNode } from "./types";

/** A placed node, in layout units. */
export interface Box {
  index: number;
  kind: FlowNode["kind"];
  x: number;
  y: number;
  width: number;
  height: number;
}

/** A drawn edge: its path, and where its label (`yes`, `no`, ...) goes. */
export interface Arrow {
  from: number;
  to: number;
  kind: FlowEdge["kind"];
  path: string;
  labelX: number;
  labelY: number;
  /** Which side of the label stands at `labelX`: the text grows away from the curve. */
  labelAnchor: "start" | "end";
}

/** The whole picture. */
export interface Picture {
  boxes: Box[];
  arrows: Arrow[];
  width: number;
  height: number;
}

/** The width of the box of a kind of node. */
function widthOf(kind: FlowNode["kind"]): number {
  if (kind === NODE.decision || kind === NODE.loop) {
    return GEOMETRY.decisionWidth;
  }
  return kind === NODE.start || kind === NODE.end ? GEOMETRY.endWidth : GEOMETRY.boxWidth;
}

/** For every loop head, the nodes that return to it along a `back` edge. */
function tailsOf(edges: readonly FlowEdge[]): Map<number, number[]> {
  const tails = new Map<number, number[]>();
  for (const edge of edges) {
    if (edge.kind === WAY.back) {
      tails.set(edge.to, [...(tails.get(edge.to) ?? []), edge.from]);
    }
  }
  return tails;
}

/** The row the way out of a loop starts from: the lowest row of the loop, so that what follows the
 * loop stands below its body and not beside it. */
function loopEnd(head: number, layer: readonly number[], tails: Map<number, number[]>): number {
  return Math.max(layer[head] ?? 0, ...(tails.get(head) ?? []).map((tail) => layer[tail] ?? 0));
}

/** The row of every node: the longest way from the start along the edges that go on, so that a
 * node lies below everything that leads to it. `back` edges do not count; they return upwards. */
export function layersOf(count: number, edges: readonly FlowEdge[]): number[] {
  const layer: number[] = Array.from({ length: count }, () => 0);
  const forward = edges.filter((edge) => edge.kind !== WAY.back);
  const tails = tailsOf(edges);
  for (let round = 0; round < count * MAX_ROUNDS_FACTOR; round += 1) {
    let changed = false;
    for (const edge of forward) {
      const base =
        edge.kind === WAY.no ? loopEnd(edge.from, layer, tails) : (layer[edge.from] ?? 0);
      const wanted = base + 1;
      if (edge.to !== edge.from && wanted > (layer[edge.to] ?? 0)) {
        layer[edge.to] = wanted;
        changed = true;
      }
    }
    if (!changed) {
      break;
    }
  }
  return layer;
}

/** A point of the picture. */
interface Point {
  x: number;
  y: number;
}

/** What stands in a row: the box of a node (`node`), or the lane of an edge that passes the row
 * on its way to a later one (`via`, the index of the edge). */
interface Slot {
  node?: number;
  via?: number;
}

/** The boxes, and for every edge that skips rows the points where it passes them. */
interface Placement {
  boxes: Box[];
  vias: Map<number, Point[]>;
}

/** On which side of its siblings a node stands: the way out of a loop stands left of its body, so
 * the arrow back from the body does not run through anything. */
function biasOf(index: number, nodes: readonly FlowNode[], edges: readonly FlowEdge[]): number {
  const way = edges.find(
    (edge) => edge.to === index && edge.kind !== WAY.back && nodes[edge.from]?.kind === NODE.loop,
  );
  if (way === undefined) {
    return BIAS.none;
  }
  return way.kind === WAY.no ? BIAS.before : BIAS.none;
}

/** The nodes of every row, in the order of the graph (the exits of loops first). */
function membersOf(
  nodes: readonly FlowNode[],
  layer: readonly number[],
  edges: readonly FlowEdge[],
): Map<number, number[]> {
  const rows = new Map<number, number[]>();
  nodes.forEach((_, index) => {
    const row = layer[index] ?? 0;
    rows.set(row, [...(rows.get(row) ?? []), index]);
  });
  for (const members of rows.values()) {
    members.sort((a, b) => biasOf(a, nodes, edges) - biasOf(b, nodes, edges));
  }
  return rows;
}

/** Whether a long edge goes round the boxes of its row on the left. The way out of a loop passes
 * on the left: the way back runs on the right. */
function passesLeft(
  edge: FlowEdge,
  members: readonly number[],
  tails: ReadonlyMap<number, number[]>,
): boolean {
  return (
    (edge.kind === WAY.no && tails.has(edge.from)) ||
    members.indexOf(edge.from) < (members.length - 1) / HALF
  );
}

/** The slots of every row: the boxes, and a lane at the outer side of each row that an edge
 * passes, so that a long edge goes round the boxes instead of through them. */
function slotsOf(
  rows: Map<number, number[]>,
  layer: readonly number[],
  edges: readonly FlowEdge[],
): Map<number, Slot[]> {
  const slots = new Map<number, Slot[]>();
  for (const [row, members] of rows) {
    slots.set(
      row,
      members.map((node) => ({ node })),
    );
  }
  const tails = tailsOf(edges);
  edges.forEach((edge, via) => {
    if (edge.kind === WAY.back || edge.to === edge.from) {
      return;
    }
    const left = passesLeft(edge, rows.get(layer[edge.from] ?? 0) ?? [], tails);
    for (let row = (layer[edge.from] ?? 0) + 1; row < (layer[edge.to] ?? 0); row += 1) {
      const passing = slots.get(row) ?? [];
      slots.set(row, left ? [{ via }, ...passing] : [...passing, { via }]);
    }
  });
  return slots;
}

/** Places the boxes: a row per layer, the nodes of a row side by side in the order of the graph and
 * centred on the middle. */
function place(
  nodes: readonly FlowNode[],
  layer: readonly number[],
  edges: readonly FlowEdge[],
): Placement {
  const slots = slotsOf(membersOf(nodes, layer, edges), layer, edges);
  const placement: Placement = { boxes: [], vias: new Map() };
  for (const row of [...slots.keys()].sort((a, b) => a - b)) {
    const members = slots.get(row) ?? [];
    const widths = members.map((slot) =>
      slot.node === undefined ? GEOMETRY.laneWidth : widthOf(kindOf(nodes, slot)),
    );
    const total =
      widths.reduce((sum, width) => sum + width, 0) + GEOMETRY.columnGap * (members.length - 1);
    let x = -total / HALF;
    const y = row * (GEOMETRY.boxHeight + GEOMETRY.rowGap);
    members.forEach((slot, position) => {
      const width = widths[position] ?? GEOMETRY.boxWidth;
      put(placement, slot, { x, y, width, kind: kindOf(nodes, slot) });
      x += width + GEOMETRY.columnGap;
    });
  }
  return placement;
}

/** The kind of the node of a slot. */
function kindOf(nodes: readonly FlowNode[], slot: Slot): FlowNode["kind"] {
  return nodes[slot.node ?? 0]?.kind ?? FALLBACK_KIND;
}

/** Puts one slot of a row into the placement. */
function put(
  placement: Placement,
  slot: Slot,
  at: { x: number; y: number; width: number; kind: FlowNode["kind"] },
): void {
  if (slot.node !== undefined) {
    placement.boxes[slot.node] = {
      index: slot.node,
      ...at,
      height: GEOMETRY.boxHeight,
    };
    return;
  }
  const via = slot.via ?? 0;
  const point = { x: at.x + at.width / HALF, y: at.y + GEOMETRY.boxHeight / HALF };
  placement.vias.set(via, [...(placement.vias.get(via) ?? []), point]);
}

/** What is drawn for an edge: its path and where its word stands. */
interface Drawn {
  path: string;
  x: number;
  y: number;
  anchor: "start" | "end";
}

/** The corner points of the right-angled way from `start` (the bottom of a box) through the lanes
 * `passing` (the middle of a row each) to `end` (the top of a box). A sideways step happens only in
 * the gap between two rows, so a line never runs along or through a box. */
function steps(start: Point, passing: readonly Point[], end: Point): Point[] {
  const points = [start, ...passing, end];
  const corners: Point[] = [start];
  points.slice(1).forEach((next, index) => {
    const from = points[index] ?? start;
    const bottom = index === 0 ? from.y : from.y + GEOMETRY.boxHeight / HALF;
    const gap = bottom + GEOMETRY.rowGap / HALF;
    if (next.x !== from.x) {
      corners.push({ x: from.x, y: gap }, { x: next.x, y: gap });
    }
    corners.push(next);
  });
  return corners;
}

/** The path through `corners` with straight lines. */
function polyline(corners: readonly Point[]): string {
  return corners
    .map((point, index) =>
      [`${index === 0 ? PATH_COMMAND.move : PATH_COMMAND.line}${point.x}`, point.y].join(
        PATH_SEPARATOR,
      ),
    )
    .join(PATH_SEPARATOR);
}

/** The path of an edge that goes on: from the bottom of its start to the top of its end in right
 * angles, through the lanes of the rows it passes. The word stands beside the first vertical piece
 * near its start, on the side the edge leans to, so the words of the two edges of a decision never
 * meet. */
function forwardPath(from: Box, to: Box, passing: readonly Point[], shift: number): Drawn {
  const start = { x: from.x + from.width / HALF, y: from.y + from.height };
  const end = { x: to.x + to.width / HALF + shift, y: to.y };
  const next = passing[0] ?? end;
  const left = next.x < start.x;
  const side = left ? -LABEL_SIDE : LABEL_SIDE;
  return {
    path: polyline(steps(start, passing, end)),
    x: start.x + side * GEOMETRY.labelDx,
    y: start.y + GEOMETRY.rowGap * GEOMETRY.labelAt,
    anchor: left ? ANCHOR.end : ANCHOR.start,
  };
}

/** The path of a `back` edge: out of the right side of its start, round the right side of the
 * picture and into the right side of the loop head. A box with another box on its right in the
 * same row (the two ways of a branch) is left through the bottom instead, and the line goes to
 * the lane in the gap below the row, so it never runs through the box beside it. The word of the
 * `order`-th way back stands a step lower than the one before, so two words never overlap. */
function backPath(
  from: Box,
  to: Box,
  way: { lane: number; order: number },
  boxes: readonly Box[],
): Drawn {
  const { lane, order } = way;
  const blocked = hasNeighbour(boxes, from);
  const sx = from.x + from.width;
  const sy = from.y + from.height / HALF;
  const tx = to.x + to.width;
  const ty = to.y + to.height / HALF;
  const out = blocked
    ? [
        { x: from.x + from.width * BACK_EXIT, y: from.y + from.height },
        {
          x: from.x + from.width * BACK_EXIT,
          y: from.y + from.height + GEOMETRY.rowGap * BACK_DROP,
        },
        { x: lane, y: from.y + from.height + GEOMETRY.rowGap * BACK_DROP },
      ]
    : [
        { x: sx, y: sy },
        { x: lane, y: sy },
      ];
  return {
    path: polyline([...out, { x: lane, y: ty }, { x: tx, y: ty }]),
    x: lane + GEOMETRY.labelDx,
    y: (sy + ty) / HALF + order * GEOMETRY.labelStep,
    anchor: ANCHOR.start,
  };
}

/** Where an edge comes from, seen from the box it arrives at: the last point before the end. */
function approachX(from: Box, passing: readonly Point[] | undefined): number {
  const last = passing === undefined ? undefined : passing[passing.length - 1];
  return last?.x ?? from.x + from.width / HALF;
}

/** For every edge that goes on, how far its end moves from the middle of the top of its box. Edges
 * that arrive at the same box get their own points side by side, in the order of where they come
 * from, so two lines never run into the same arrowhead (#1204). */
function arrivalShifts(
  edges: readonly FlowEdge[],
  boxes: readonly Box[],
  vias: ReadonlyMap<number, Point[]>,
): Map<number, number> {
  const arriving = new Map<number, { index: number; x: number }[]>();
  edges.forEach((edge, index) => {
    const from = boxes[edge.from];
    if (edge.kind !== WAY.back && from !== undefined) {
      const list = arriving.get(edge.to) ?? [];
      list.push({ index, x: approachX(from, vias.get(index)) });
      arriving.set(edge.to, list);
    }
  });
  const shifts = new Map<number, number>();
  for (const [target, list] of arriving) {
    const room = (boxes[target]?.width ?? 0) / HALF - GEOMETRY.arrivalMargin;
    const step = Math.min(GEOMETRY.arrivalGap, (HALF * room) / Math.max(1, list.length - 1));
    list
      .sort((a, b) => a.x - b.x)
      .forEach((entry, place) => {
        shifts.set(entry.index, (place - (list.length - 1) / HALF) * step);
      });
  }
  return shifts;
}

/** Moves the picture so that it starts at the margin. */
function moved(placement: Placement): Placement {
  const lanes = [...placement.vias.values()].flat();
  const left = Math.min(
    0,
    ...placement.boxes.map((box) => box.x),
    ...lanes.map((point) => point.x - GEOMETRY.laneWidth),
  );
  const shift = (point: Point): Point => ({
    x: point.x - left + GEOMETRY.margin,
    y: point.y + GEOMETRY.margin,
  });
  return {
    boxes: placement.boxes.map((box) => ({ ...box, ...shift(box) })),
    vias: new Map([...placement.vias].map(([edge, points]) => [edge, points.map(shift)])),
  };
}

/** Gives an edge that passes several rows one lane for all of them: the outermost of the lanes it
 * has, on the side it passes, so that it runs straight down and does not step sideways in every
 * row (the outermost lane of a row is clear of the boxes of every row it passes). */
function straightened(
  edges: readonly FlowEdge[],
  boxes: readonly Box[],
  vias: ReadonlyMap<number, Point[]>,
): Map<number, Point[]> {
  return new Map(
    [...vias].map(([index, points]) => {
      const from = boxes[edges[index]?.from ?? 0];
      const left = from !== undefined && (points[0]?.x ?? 0) < from.x + from.width / HALF;
      const xs = points.map((point) => point.x);
      const x = left ? Math.min(...xs) : Math.max(...xs);
      return [index, points.map((point) => ({ ...point, x }))];
    }),
  );
}

/** The arrow of an edge with what is drawn for it. */
function arrowOf(edge: FlowEdge, drawn: Drawn): Arrow {
  return {
    from: edge.from,
    to: edge.to,
    kind: edge.kind,
    path: drawn.path,
    labelX: drawn.x,
    labelY: drawn.y,
    labelAnchor: drawn.anchor,
  };
}

/** Whether another box stands on the right of `box` in its row. */
function hasNeighbour(boxes: readonly Box[], box: Box): boolean {
  return boxes.some((other) => other.y === box.y && other.x > box.x);
}

/** The rows a loop covers, as the top and the bottom of the way back. */
interface Span {
  top: number;
  bottom: number;
}

/** The place of a way back: its lane, and how many lanes of loops it shares rows with lie inside it. */
interface BackWay {
  lane: number;
  order: number;
  span: Span;
}

/** Whether two spans share a row. */
function overlaps(a: Span, b: Span): boolean {
  return a.top <= b.bottom && b.top <= a.bottom;
}

/** The rightmost point of the boxes and of the lanes of forward edges inside `span`, so the way back
 * of a loop runs next to the loop and not at the right edge of the whole picture. */
function extentOf(span: Span, boxes: readonly Box[], vias: ReadonlyMap<number, Point[]>): number {
  const lanes = [...vias.values()].flat().filter((p) => p.y >= span.top && p.y <= span.bottom);
  return Math.max(
    0,
    ...boxes.filter((b) => b.y >= span.top && b.y <= span.bottom).map((b) => b.x + b.width),
    ...lanes.map((point) => point.x + GEOMETRY.laneWidth),
  );
}

/** The lane of every `back` edge (by the index of the edge): the inner loops first, each lane right
 * of everything that stands in its rows, and right of the lanes of the loops that lie inside it. */
function backWays(
  edges: readonly FlowEdge[],
  boxes: readonly Box[],
  vias: ReadonlyMap<number, Point[]>,
): Map<number, BackWay> {
  const spans = edges.flatMap((edge, index) => {
    const from = boxes[edge.from];
    const to = boxes[edge.to];
    if (edge.kind !== WAY.back || from === undefined || to === undefined) {
      return [];
    }
    return [{ index, span: { top: to.y, bottom: from.y + from.height } }];
  });
  spans.sort(
    (a, b) => a.span.bottom - a.span.top - (b.span.bottom - b.span.top) || a.index - b.index,
  );
  const ways = new Map<number, BackWay>();
  for (const { index, span } of spans) {
    const shared = [...ways.values()].filter((way) => overlaps(way.span, span));
    const lane =
      Math.max(extentOf(span, boxes, vias), ...shared.map((way) => way.lane)) + GEOMETRY.loopLane;
    ways.set(index, { lane, order: shared.length, span });
  }
  return ways;
}

/** Lays the graph out top-down (ADR 0158): rows by the longest way from the start, the boxes of a
 * row side by side, edges as curves that go round the boxes of the rows they pass, `back` edges
 * round the right side. */
export function layoutFlow(nodes: readonly FlowNode[], edges: readonly FlowEdge[]): Picture {
  const placed = moved(place(nodes, layersOf(nodes.length, edges), edges));
  const boxes = placed.boxes;
  const vias = straightened(edges, boxes, placed.vias);
  const right = Math.max(
    0,
    ...boxes.map((box) => box.x + box.width),
    ...[...vias.values()].flat().map((point) => point.x + GEOMETRY.laneWidth),
  );
  const shifts = arrivalShifts(edges, boxes, vias);
  const ways = backWays(edges, boxes, vias);
  const arrows: Arrow[] = [];
  edges.forEach((edge, index) => {
    const from = boxes[edge.from];
    const to = boxes[edge.to];
    if (from === undefined || to === undefined) {
      return;
    }
    const way = ways.get(index);
    const drawn =
      way === undefined
        ? forwardPath(from, to, vias.get(index) ?? [], shifts.get(index) ?? 0)
        : backPath(from, to, way, boxes);
    arrows.push(arrowOf(edge, drawn));
  });
  const outer = Math.max(right, ...[...ways.values()].map((way) => way.lane));
  return {
    boxes,
    arrows,
    width: outer + GEOMETRY.margin,
    height: Math.max(0, ...boxes.map((box) => box.y + box.height)) + GEOMETRY.margin,
  };
}
