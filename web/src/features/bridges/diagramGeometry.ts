import {
  BEND,
  FEW_NODES,
  FULL_TURN,
  HALF,
  MARGIN,
  MAX_STROKE,
  MIN_STROKE,
  NODE_HEIGHT,
  NODE_WIDTH,
  PAIR_JOIN,
  VIEW_HEIGHT,
  VIEW_WIDTH,
  CHAR_WIDTH,
  CHIP_PADDING,
  COMMA,
  CURVE,
  MOVE,
  SPACE,
} from "./consts";
import type { Flow } from "./types";

/** A point of the drawing. */
export interface Point {
  x: number;
  y: number;
}

/** One arrow: all links from the sub project `consumer` into the sub project `provider`, with
 * their number per kind of contract. */
export interface Arrow {
  consumer: number;
  provider: number;
  count: number;
  kinds: { kind: string; count: number }[];
}

/** The key of the arrow of a pair of sub projects. */
export function pairKey(pair: { consumer: number; provider: number }): string {
  return [pair.consumer, pair.provider].join(PAIR_JOIN);
}

/** The arrows of the flows, one per pair of sub projects, the lightest first so that the heavier
 * ones lie on top of them and no number is hidden. */
export function arrowsOf(flows: readonly Flow[]): Arrow[] {
  const found = new Map<string, Arrow>();
  for (const flow of flows) {
    const key = pairKey(flow);
    const arrow = found.get(key) ?? {
      consumer: flow.consumer,
      provider: flow.provider,
      count: 0,
      kinds: [],
    };
    arrow.count += flow.count;
    const same = arrow.kinds.find((part) => part.kind === flow.kind);
    if (same) {
      same.count += flow.count;
    } else {
      arrow.kinds.push({ kind: flow.kind, count: flow.count });
    }
    found.set(key, arrow);
  }
  return [...found.values()].sort((left, right) => left.count - right.count);
}

/** The centres of `count` boxes on an ellipse; the first one lies on the left, so two boxes face
 * each other. */
export function centres(count: number): Point[] {
  const middle = { x: VIEW_WIDTH / HALF, y: viewHeight(count) / HALF };
  const rx = VIEW_WIDTH / HALF - NODE_WIDTH / HALF - MARGIN;
  const ry = viewHeight(count) / HALF - NODE_HEIGHT / HALF - MARGIN;
  return Array.from({ length: count }, (_, index) => {
    const angle = Math.PI + (FULL_TURN * index) / Math.max(count, 1);
    return { x: middle.x + rx * Math.cos(angle), y: middle.y + ry * Math.sin(angle) };
  });
}

/** The height of the drawing for `count` boxes. */
export function viewHeight(count: number): number {
  return count > FEW_NODES ? VIEW_HEIGHT * HALF : VIEW_HEIGHT;
}

/** Where the line from the centre of a box towards `target` leaves the box. */
export function onBorder(centre: Point, target: Point): Point {
  const dx = target.x - centre.x;
  const dy = target.y - centre.y;
  const scale = Math.min(
    dx === 0 ? Infinity : NODE_WIDTH / HALF / Math.abs(dx),
    dy === 0 ? Infinity : NODE_HEIGHT / HALF / Math.abs(dy),
  );
  return { x: centre.x + dx * scale, y: centre.y + dy * scale };
}

/** The path of an arrow from `from` to `to` and the middle of it, where the label sits. The bend
 * leans to the right of the direction of travel, so the arrow back leans the other way. */
export function route(from: Point, to: Point): { d: string; middle: Point } {
  const start = onBorder(from, to);
  const end = onBorder(to, from);
  const length = Math.hypot(end.x - start.x, end.y - start.y) || 1;
  const control = {
    x: (start.x + end.x) / HALF - ((end.y - start.y) / length) * BEND,
    y: (start.y + end.y) / HALF + ((end.x - start.x) / length) * BEND,
  };
  const middle = {
    x: (start.x + HALF * control.x + end.x) / (HALF * HALF),
    y: (start.y + HALF * control.y + end.y) / (HALF * HALF),
  };
  return { d: pathOf(start, control, end), middle };
}

/** The thickness of an arrow of `count` links when the heaviest arrow has `max`. */
export function strokeOf(count: number, max: number): number {
  return MIN_STROKE + ((MAX_STROKE - MIN_STROKE) * count) / Math.max(max, 1);
}

/** The path of a curve from `start` over `control` to `end`. */
function pathOf(start: Point, control: Point, end: Point): string {
  const at = (point: Point) => [point.x, point.y].join(COMMA);
  return [MOVE, at(start), CURVE, at(control), at(end)].join(SPACE);
}

/** The `viewBox` of the drawing for `count` boxes. */
export function viewBoxOf(count: number): string {
  return [0, 0, VIEW_WIDTH, viewHeight(count)].join(SPACE);
}

/** The width of the chip behind `label`. */
export function chipWidth(label: string): number {
  return label.length * CHAR_WIDTH + CHIP_PADDING * HALF;
}
