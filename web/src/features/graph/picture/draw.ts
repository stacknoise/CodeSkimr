import { GEOMETRY as G, PATH, SIGN, TWICE } from "./consts";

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
