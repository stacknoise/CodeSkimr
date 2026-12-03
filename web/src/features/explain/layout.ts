import {
  ANCHOR,
  CUBIC_FACTOR,
  CUBIC_POWER,
  CUBIC_SQUARE,
  FALLBACK_KIND,
  GEOMETRY,
  HALF,
  LABEL_SIDE,
  MAX_ROUNDS_FACTOR,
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
  if (kind === "decision" || kind === "loop") {
    return GEOMETRY.decisionWidth;
  }
  return kind === "start" || kind === "end" ? GEOMETRY.endWidth : GEOMETRY.boxWidth;
}

/** The row of every node: the longest way from the start along the edges that go on, so that a
 * node lies below everything that leads to it. `back` edges do not count; they return upwards. */
export function layersOf(count: number, edges: readonly FlowEdge[]): number[] {
  const layer: number[] = Array.from({ length: count }, () => 0);
  const forward = edges.filter((edge) => edge.kind !== "back");
  for (let round = 0; round < count * MAX_ROUNDS_FACTOR; round += 1) {
    let changed = false;
    for (const edge of forward) {
      const wanted = (layer[edge.from] ?? 0) + 1;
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

/** Places the boxes: a row per layer, the nodes of a row side by side in the order of the graph and
 * centred on the middle. */
function place(nodes: readonly FlowNode[], layer: readonly number[]): Box[] {
  const rows = new Map<number, number[]>();
  nodes.forEach((_, index) => {
    const row = layer[index] ?? 0;
    rows.set(row, [...(rows.get(row) ?? []), index]);
  });
  const boxes: Box[] = [];
  for (const [row, members] of rows) {
    const widths = members.map((index) => widthOf(nodes[index]?.kind ?? FALLBACK_KIND));
    const total =
      widths.reduce((sum, width) => sum + width, 0) + GEOMETRY.columnGap * (members.length - 1);
    let x = -total / HALF;
    members.forEach((index, position) => {
      const width = widths[position] ?? GEOMETRY.boxWidth;
      boxes[index] = {
        index,
        kind: nodes[index]?.kind ?? FALLBACK_KIND,
        x,
        y: row * (GEOMETRY.boxHeight + GEOMETRY.rowGap),
        width,
        height: GEOMETRY.boxHeight,
      };
      x += width + GEOMETRY.columnGap;
    });
  }
  return boxes;
}

/** The point of a cubic curve at `t`, along one axis. */
function cubic(points: readonly [number, number, number, number], t: number): number {
  const rest = 1 - t;
  const [p0, p1, p2, p3] = points;
  return (
    rest ** CUBIC_POWER * p0 +
    CUBIC_FACTOR * rest ** CUBIC_SQUARE * t * p1 +
    CUBIC_FACTOR * rest * t ** CUBIC_SQUARE * p2 +
    t ** CUBIC_POWER * p3
  );
}

/** What is drawn for an edge: its path and where its word stands. */
interface Drawn {
  path: string;
  x: number;
  y: number;
  anchor: "start" | "end";
}

/** The path of an edge that goes on: from the bottom of its start to the top of its end. The word
 * stands beside the curve near its start, on the side the curve leans to, so the words of the two
 * edges of a decision never meet. */
function forwardPath(from: Box, to: Box): Drawn {
  const sx = from.x + from.width / HALF;
  const sy = from.y + from.height;
  const tx = to.x + to.width / HALF;
  const ty = to.y;
  const bend = Math.max((ty - sy) / HALF, GEOMETRY.rowGap / HALF);
  const left = tx < sx;
  const side = left ? -LABEL_SIDE : LABEL_SIDE;
  const at = GEOMETRY.labelAt;
  return {
    path: `M${sx} ${sy}C${sx} ${sy + bend} ${tx} ${ty - bend} ${tx} ${ty}`,
    x: cubic([sx, sx, tx, tx], at) + side * GEOMETRY.labelDx,
    y: cubic([sy, sy + bend, ty - bend, ty], at),
    anchor: left ? ANCHOR.end : ANCHOR.start,
  };
}

/** The path of a `back` edge: out of the right side of its start, round the right side of the
 * picture and into the right side of the loop head. */
function backPath(from: Box, to: Box, lane: number): Drawn {
  const sx = from.x + from.width;
  const sy = from.y + from.height / HALF;
  const tx = to.x + to.width;
  const ty = to.y + to.height / HALF;
  return {
    path: `M${sx} ${sy}C${lane} ${sy} ${lane} ${ty} ${tx} ${ty}`,
    x: lane + GEOMETRY.labelDx,
    y: (sy + ty) / HALF,
    anchor: ANCHOR.start,
  };
}

/** Moves the boxes so that the picture starts at the margin. */
function moved(boxes: readonly Box[]): Box[] {
  const left = Math.min(0, ...boxes.map((box) => box.x));
  return boxes.map((box) => ({
    ...box,
    x: box.x - left + GEOMETRY.margin,
    y: box.y + GEOMETRY.margin,
  }));
}

/** Lays the graph out top-down (ADR 0158): rows by the longest way from the start, the boxes of a
 * row side by side, edges as curves, `back` edges round the right side. */
export function layoutFlow(nodes: readonly FlowNode[], edges: readonly FlowEdge[]): Picture {
  const boxes = moved(place(nodes, layersOf(nodes.length, edges)));
  const right = Math.max(0, ...boxes.map((box) => box.x + box.width));
  let lanes = 0;
  const arrows: Arrow[] = [];
  for (const edge of edges) {
    const from = boxes[edge.from];
    const to = boxes[edge.to];
    if (from === undefined || to === undefined) {
      continue;
    }
    lanes += edge.kind === "back" ? 1 : 0;
    const drawn =
      edge.kind === "back"
        ? backPath(from, to, right + GEOMETRY.loopLane * lanes)
        : forwardPath(from, to);
    arrows.push({
      from: edge.from,
      to: edge.to,
      kind: edge.kind,
      path: drawn.path,
      labelX: drawn.x,
      labelY: drawn.y,
      labelAnchor: drawn.anchor,
    });
  }
  return {
    boxes,
    arrows,
    width: right + GEOMETRY.loopLane * lanes + GEOMETRY.margin,
    height: Math.max(0, ...boxes.map((box) => box.y + box.height)) + GEOMETRY.margin,
  };
}
