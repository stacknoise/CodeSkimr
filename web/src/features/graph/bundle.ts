import {
  BUNDLE_ANCHOR,
  BUNDLE_ELLIPSIS,
  DEGREES_PER_HALF_TURN,
  BUNDLE_GROUP_GAP,
  BUNDLE_LABEL_OFFSET,
  BUNDLE_CHAR_WIDTH,
  BUNDLE_LABEL_MAX,
  BUNDLE_LABEL_SPACING,
  BUNDLE_MARGIN,
  BUNDLE_RADIUS,
  BUNDLE_STATION,
  BUNDLE_ARC_OFFSET,
  ARC_FLAG,
  FULL_TURN,
  HALF_TURN,
  HALVES,
  PATH,
  QUARTER_TURN,
  SPLINE,
} from "./consts";
import type { MatrixCell, MatrixModel } from "./matrix";

export interface Point {
  x: number;
  y: number;
}

/** A module on the circle: its dot, the place of its name and the side the name is written to. */
export interface Leaf {
  name: string;
  layer: string | null;
  angle: number;
  dot: Point;
  label: Point;
  anchor: (typeof BUNDLE_ANCHOR)[keyof typeof BUNDLE_ANCHOR];
  /** The turn of the name in degrees, from -90 to 90: it lies along the radius, upright on both halves. */
  rotation: number;
}

/** The arc of one layer around its modules, and the station its strands pass. */
export interface Arc {
  layer: string | null;
  path: string;
  station: Point;
}

/** The circle of the modules: grouped by layer, in the order of the matrix. */
export interface Circle {
  /** The radius of the circle: larger than the basic one when many names need room. */
  radius: number;
  leaves: Leaf[];
  arcs: Arc[];
  /** The modules by name, so that a strand finds its ends at once. */
  byName: Map<string, Leaf>;
  /** The station of each layer, by the name of the layer. */
  stations: Map<string | null, Point>;
}

/** A name cut to at most `max` letters, the last of them an ellipsis when it was cut. */
export function cutName(name: string, max: number): string {
  return name.length <= max ? name : name.slice(0, max - 1) + BUNDLE_ELLIPSIS;
}

const polar = (angle: number, radius: number): Point => ({
  x: Math.cos(angle) * radius,
  y: Math.sin(angle) * radius,
});

/** The path of an arc of the circle from one angle to another. */
function arcPath(from: number, to: number, radius: number): string {
  const start = polar(from, radius);
  const end = polar(to, radius);
  const large = to - from > HALF_TURN ? ARC_FLAG.large : ARC_FLAG.small;
  return [
    PATH.move,
    start.x,
    start.y,
    PATH.arc,
    radius,
    radius,
    0,
    large,
    ARC_FLAG.clockwise,
    end.x,
    end.y,
  ].join(PATH.space);
}

/** The view box of the picture of the bundled edges for a circle of `radius`: a square around the
 * point 0, 0 in which the circle and the longest name at it still fit on each side. */
export function bundleViewBox(radius: number): string {
  const size =
    HALVES * (radius + BUNDLE_LABEL_OFFSET + BUNDLE_LABEL_MAX * BUNDLE_CHAR_WIDTH + BUNDLE_MARGIN);
  return [-size / HALVES, -size / HALVES, size, size].join(PATH.space);
}

/** Places the modules of the matrix on a circle, a gap between two layers. */
export function layoutCircle(model: MatrixModel): Circle {
  const count = Math.max(1, model.modules.length);
  const free = FULL_TURN - BUNDLE_GROUP_GAP * model.groups.length;
  const step = free / count;
  const leaves: Leaf[] = [];
  const arcs: Arc[] = [];
  const radius = Math.max(BUNDLE_RADIUS, (count * BUNDLE_LABEL_SPACING) / free);
  let angle = -QUARTER_TURN;
  for (const group of model.groups) {
    const first = angle;
    for (const name of model.modules.slice(group.start, group.start + group.size)) {
      const at = angle + step / HALVES;
      const right = Math.cos(at) >= 0;
      leaves.push({
        name,
        layer: group.layer,
        angle: at,
        dot: polar(at, radius),
        label: polar(at, radius + BUNDLE_LABEL_OFFSET),
        anchor: right ? BUNDLE_ANCHOR.start : BUNDLE_ANCHOR.end,
        rotation: ((at - (right ? 0 : HALF_TURN)) * DEGREES_PER_HALF_TURN) / HALF_TURN,
      });
      angle += step;
    }
    const middle = (first + angle) / HALVES;
    arcs.push({
      layer: group.layer,
      path: arcPath(first, angle, radius + BUNDLE_ARC_OFFSET),
      station: polar(middle, radius * BUNDLE_STATION),
    });
    angle += BUNDLE_GROUP_GAP;
  }
  return {
    radius,
    leaves,
    arcs,
    byName: new Map(leaves.map((leaf) => [leaf.name, leaf])),
    stations: new Map(arcs.map((arc) => [arc.layer, arc.station])),
  };
}

/** The points a strand passes: the module, the station of its layer, the middle, the station of the
 * other layer and the other module; inside one layer only the layer station. */
function route(from: Leaf, to: Leaf, stations: Map<string | null, Point>): Point[] {
  const station = (leaf: Leaf) => stations.get(leaf.layer) ?? leaf.dot;
  if (from.layer === to.layer) {
    return [from.dot, station(from), to.dot];
  }
  return [from.dot, station(from), { x: 0, y: 0 }, station(to), to.dot];
}

/** Pulls the points towards the straight line from the first to the last one by `1 - strength`. */
function straighten(points: readonly Point[], strength: number): Point[] {
  const first = points[0] ?? { x: 0, y: 0 };
  const last = points[points.length - 1] ?? first;
  const parts = Math.max(1, points.length - 1);
  return points.map((point, at) => ({
    x: strength * point.x + (1 - strength) * (first.x + ((last.x - first.x) * at) / parts),
    y: strength * point.y + (1 - strength) * (first.y + ((last.y - first.y) * at) / parts),
  }));
}

const third = (a: number, b: number) => (SPLINE.two * a + b) / SPLINE.three;
const sixth = (a: number, b: number, c: number) => (a + SPLINE.four * b + c) / SPLINE.six;

/** The path of a uniform cubic B-spline through the points (the ends are held, so it starts and ends on them). */
export function splinePath(points: readonly Point[]): string {
  const first = points[0];
  const last = points[points.length - 1];
  if (first === undefined || last === undefined) {
    return "";
  }
  const padded = [first, first, ...points, last, last];
  const parts: (string | number)[] = [PATH.move, first.x, first.y];
  for (let at = 0; at + SPLINE.three < padded.length; at += 1) {
    const [b, c, d] = [padded[at + 1], padded[at + SPLINE.two], padded[at + SPLINE.three]];
    if (b && c && d) {
      parts.push(PATH.curve, third(b.x, c.x), third(b.y, c.y), third(c.x, b.x), third(c.y, b.y));
      parts.push(sixth(b.x, c.x, d.x), sixth(b.y, c.y, d.y));
    }
  }
  return parts.join(PATH.space);
}

/** The path of the strand of one dependency. */
export function strandPath(cell: MatrixCell, circle: Circle, strength: number): string | null {
  const from = circle.byName.get(cell.from);
  const to = circle.byName.get(cell.to);
  if (from === undefined || to === undefined) {
    return null;
  }
  return splinePath(straighten(route(from, to, circle.stations), strength));
}
