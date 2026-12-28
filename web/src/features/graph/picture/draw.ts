import { GEOMETRY as G, PATH, SIGN, TWICE } from "./consts";

/** A point of the picture. */
export interface Point {
  x: number;
  y: number;
}

/** The corners of an arrow head whose tip is at `(x, y)` and that points up or down. */
export function headVertical(x: number, y: number, down: boolean): string {
  const base = down ? y - G.headLength : y + G.headLength;
  return [
    [x, y],
    [x - G.headHalf, base],
    [x + G.headHalf, base],
  ]
    .map((point) => point.join(PATH.comma))
    .join(PATH.space);
}

/** The corners of an arrow head whose tip is at `(x, y)` and that points to the left or the right. */
export function headHorizontal(x: number, y: number, toRight: boolean): string {
  const base = toRight ? x - G.headLength : x + G.headLength;
  return [
    [x, y],
    [base, y - G.headHalf],
    [base, y + G.headHalf],
  ]
    .map((point) => point.join(PATH.comma))
    .join(PATH.space);
}

/** The corners of an arrow head at the end of the line from `from` to `to`, whatever its slope. */
export function headAlong(from: Point, to: Point): string {
  const length = Math.hypot(to.x - from.x, to.y - from.y) || 1;
  const [dx, dy] = [(to.x - from.x) / length, (to.y - from.y) / length];
  const base = { x: to.x - dx * G.headLength, y: to.y - dy * G.headLength };
  return [
    [to.x, to.y],
    [base.x - dy * G.headHalf, base.y + dx * G.headHalf],
    [base.x + dy * G.headHalf, base.y - dx * G.headHalf],
  ]
    .map((point) => point.join(PATH.comma))
    .join(PATH.space);
}

/** The curve of a dashed link: it leaves and arrives sideways. */
export function curve(from: { x: number; y: number }, to: { x: number; y: number }): string {
  const bend = Math.abs(from.x - to.x) / TWICE;
  const sign = to.x < from.x ? SIGN.left : SIGN.right;
  return [
    PATH.move,
    from.x,
    from.y,
    PATH.curve,
    from.x + sign * bend,
    from.y,
    to.x - sign * bend,
    to.y,
    to.x,
    to.y,
  ].join(PATH.space);
}

/** The last part of a qualified name: what a small box shows of a module. */
export function shortName(name: string, separators: RegExp, limit: number, cut: string): string {
  const last = (() => {
    const parts = name.split(separators);
    return parts[parts.length - 1] ?? name;
  })();
  return last.length > limit ? last.slice(0, limit - 1) + cut : last;
}

/** The path of an arrow that bends: along `points`, the last stretch ending a head's length short
 * of the tip (the last stretch is upright). */
export function bentPath(points: Point[]): string {
  const down = endsDown(points);
  return points
    .map((point, at) => {
      const end = at === points.length - 1;
      const y = end ? (down ? point.y - G.headLength : point.y + G.headLength) : point.y;
      return [at === 0 ? PATH.move : PATH.line, point.x, y].join(PATH.space);
    })
    .join(PATH.space);
}

/** Whether the last stretch of a bent line runs down. */
export function endsDown(points: Point[]): boolean {
  const last = tipOf(points);
  const before = points[points.length - TWICE];
  return last !== undefined && before !== undefined && last.y > before.y;
}

/** The tip of a bent line: its last corner. */
export function tipOf(points: Point[]): Point | undefined {
  return points[points.length - 1];
}
