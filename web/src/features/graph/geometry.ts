import {
  ARROW,
  EDGE,
  EDGE_STYLE,
  LAYER_COLORS,
  LAYER_VAR,
  HALF,
  LOOP_HEIGHT,
  BAND_GAP,
  BAND_KEY,
  BAND_NAME_SEPARATOR,
  LABEL_CLASH,
  LABEL_HALF_WIDTH,
  SHORT_EDGE,
  TRIPLE,
  NO_INSET,
  PATH_CURVE,
  PAIR_SHIFT,
  PATH_MOVE,
  SPACE,
} from "./consts";
import type { LayerBand, LayerBox, LayerLink } from "./types";

/** How an edge is drawn, from the selection and the switches of the toolbar. */
export type EdgeKind = (typeof EDGE)[keyof typeof EDGE];

/** The look of `link`: a break of the layering is always red; an edge in a cycle is red only when it touches the
 * selection (nothing selected: no highlight); the edges of the selection are coloured by direction; all others are weak. */
export function edgeKind(link: LayerLink, selected: string | null): EdgeKind {
  if (link.violates_layering) {
    return EDGE.violation;
  }
  if (link.in_cycle && selected !== null && (link.from === selected || link.to === selected)) {
    return EDGE.cycle;
  }
  if (link.from === selected) {
    return EDGE.out;
  }
  return link.to === selected ? EDGE.in : EDGE.weak;
}

/** The kind that gives an edge its look: a break of the layering is drawn red only when it touches the selection or
 * when only violations are shown; with nothing selected it steps back like the weak edges (like cycles). The legend
 * still counts it as a violation. */
export function lookKind(
  link: LayerLink,
  selected: string | null,
  violationsOnly: boolean,
): EdgeKind {
  const kind = edgeKind(link, selected);
  const touches = selected !== null && (link.from === selected || link.to === selected);
  return kind === EDGE.violation && !touches && !violationsOnly ? EDGE.weak : kind;
}

/** The selected box and every box joined to it by an edge; `null` while nothing is selected. The
 * other boxes are drawn faint. Only edges that are drawn count. */
export function relatedTo(
  selected: string | null,
  links: readonly LayerLink[],
  violationsOnly: boolean,
  isHidden: (kind: string) => boolean = () => false,
): Set<string> | null {
  if (selected === null) {
    return null;
  }
  const names = new Set([selected]);
  for (const link of links) {
    const drawn = shown(link, violationsOnly) && !isHidden(edgeKind(link, selected));
    if (drawn && (link.from === selected || link.to === selected)) {
      names.add(link.from).add(link.to);
    }
  }
  return names;
}

/** Whether a box is drawn faint: something is selected and the box is not among its relatives. */
export function isDimmed(related: Set<string> | null, name: string): boolean {
  return related !== null && !related.has(name);
}

/** Whether a probable edge touches the selected box: only then it is drawn in the warning colour; otherwise it is grey
 * like the other edges that nothing selected. */
export function probableTouches(
  link: { from: string; to: string },
  selected: string | null,
): boolean {
  return selected !== null && (link.from === selected || link.to === selected);
}

/** The opacity of a probable edge: full where it touches the selection; apart from it, it steps back with the other
 * edges when "all connections weak" is on. */
export function probableOpacity(
  link: { from: string; to: string },
  selected: string | null,
  weak: boolean,
): number {
  const apart = selected !== null && !probableTouches(link, selected);
  return apart && weak ? EDGE_STYLE.weak.opacity : 1;
}

/** The opacity of a drawn edge. "All connections weak" steps every edge back that does not touch the selection, also a
 * red violation that "violations only" keeps visible (nothing selected: all of them). */
export function edgeOpacity(
  link: LayerLink,
  selected: string | null,
  violationsOnly: boolean,
  weak: boolean,
): number {
  const kind = lookKind(link, selected, violationsOnly);
  if (kind === EDGE.weak) {
    return weak ? EDGE_STYLE.weak.opacity : 1;
  }
  const touches = selected !== null && (link.from === selected || link.to === selected);
  if (kind === EDGE.violation && violationsOnly && weak && !touches) {
    return EDGE_STYLE.weak.opacity;
  }
  return styleOf(kind).opacity;
}

/** Whether an edge is drawn: with "violations only" every other edge is hidden. */
export function shown(link: LayerLink, violationsOnly: boolean): boolean {
  return link.from !== link.to && (!violationsOnly || link.violates_layering);
}

/** The style of an edge kind. */
export function styleOf(kind: EdgeKind) {
  return EDGE_STYLE[kind];
}

function middleX(box: LayerBox, shift: number = NO_INSET): number {
  return box.x + box.width * HALF + shift;
}

/** How far the line between two boxes is moved sideways, so that the two directions of a pair run side by side: 0 for
 * a link without a counterpart, otherwise a fixed distance, to the right for the link whose `from` sorts first. */
export function pairShift(
  link: { from: string; to: string },
  others: readonly { from: string; to: string }[],
): number {
  const back = others.some((other) => other.from === link.to && other.to === link.from);
  if (!back) {
    return NO_INSET;
  }
  return link.from < link.to ? PAIR_SHIFT : -PAIR_SHIFT;
}

/** `M x y C x1 y1 x2 y2 x y`: a curve from one point to another through two control points. */
function curve(a: Point, b: Point, controlA: Point, controlB: Point): string {
  const parts = [a, controlA, controlB, b].map((point) => point.x + SPACE + point.y);
  return PATH_MOVE + parts[0] + PATH_CURVE + parts.slice(1).join(SPACE);
}

interface Point {
  x: number;
  y: number;
}

/** The four points of a cubic curve: start, end and the two control points. */
type Curve = [Point, Point, Point, Point];

/** The path of an edge: from the bottom of the upper box to the top of the lower one as a
 * curve, and for two boxes in one row a loop above them. Coordinates are layout units. The path
 * stops `inset` short of the target box, so that the line ends on the base of the arrow head and
 * the tip of the head touches the box. */
export function edgePath(
  from: LayerBox,
  to: LayerBox,
  inset: number = NO_INSET,
  shift: number = NO_INSET,
): string {
  const [a, b, controlA, controlB] = curvePoints(from, to, inset, shift);
  return curve(a, b, controlA, controlB);
}

/** The four points of the curve between two boxes: start, end and the two control points. */
function curvePoints(from: LayerBox, to: LayerBox, inset: number, shift: number): Curve {
  const ax = middleX(from, shift);
  const bx = middleX(to, shift);
  if (from.y === to.y) {
    const rise = from.y - LOOP_HEIGHT;
    return [
      { x: ax, y: from.y },
      { x: bx, y: to.y - inset },
      { x: ax, y: rise },
      { x: bx, y: rise },
    ];
  }
  const down = from.y < to.y;
  const startY = down ? from.y + from.height : from.y;
  const endY = down ? to.y : to.y + to.height;
  const middle = (startY + endY) * HALF;
  return [
    { x: ax, y: startY },
    { x: bx, y: down ? endY - inset : endY + inset },
    { x: ax, y: middle },
    { x: bx, y: middle },
  ];
}

/** The point of a cubic curve at the share `t` of its way. */
function pointAt([a, b, controlA, controlB]: Curve, t: number): Point {
  const u = 1 - t;
  const weights = [u * u * u, TRIPLE * u * u * t, TRIPLE * u * t * t, t * t * t];
  const points = [a, controlA, controlB, b];
  const blend = (pick: (point: Point) => number) =>
    points.reduce((sum, point, i) => sum + pick(point) * (weights[i] ?? 0), 0);
  return { x: blend((point) => point.x), y: blend((point) => point.y) };
}

/** Where the number of an edge is written: on the curve `edgePath` draws between the two boxes (moved sideways by
 * `shift` like the curve), in the middle of it or, with `along` other than 0, a share of the curve further on or back,
 * so that numbers of edges with the same middle do not lie on each other. With the `width` of the picture, the number
 * of a short edge that would be cut at the right edge moves to the left of the line instead, and one that would be cut
 * at either edge is kept inside the picture. */
export function edgeLabelAt(
  from: LayerBox,
  to: LayerBox,
  shift: number = NO_INSET,
  along: number = NO_INSET,
  width: number = Number.POSITIVE_INFINITY,
): { x: number; y: number } {
  const curve = curvePoints(from, to, NO_INSET, shift);
  const place = pointAt(curve, HALF + along);
  if (!isShort(curve)) return place;
  return { x: withinPicture(place.x + besideBy(shift, place.x, width), width), y: place.y };
}

/** The `x` of a number kept inside a picture of `width`: where neither side has room, as in a very narrow picture, the
 * number stays at the nearest position that is whole, and in a picture narrower than the number itself at its middle. */
function withinPicture(x: number, width: number): number {
  const least = LABEL_HALF_WIDTH;
  const most = width - LABEL_HALF_WIDTH;
  if (!Number.isFinite(width)) return x;
  return most < least ? width * HALF : Math.min(Math.max(x, least), most);
}

/** Whether the boxes at the ends of a curve are so close that a number on the line would hide it. */
function isShort([a, b]: Curve): boolean {
  return a.y !== b.y && Math.abs(b.y - a.y) < SHORT_EDGE.gap;
}

/** How far a number moves sideways off a short edge: to the side of the sideways `shift` of the pair, else to the
 * right, but to the left where the number would pass the right edge of the picture (`width`). */
function besideBy(shift: number, x: number, width: number): number {
  const toTheRight = shift >= NO_INSET && x + SHORT_EDGE.beside + LABEL_HALF_WIDTH <= width;
  return toTheRight ? SHORT_EDGE.beside : -SHORT_EDGE.beside;
}

/** For each of `places` how far its label moves along its curve (a share of the curve, see `edgeLabelAt`): labels that
 * lie within `LABEL_CLASH` of each other are spread over the curve in a row, the others stay in the middle. */
export function labelOffsets(places: readonly Point[]): number[] {
  return places.map((place, index) => {
    const close = places
      .map((other, i) => ({
        i,
        near:
          Math.abs(other.x - place.x) < LABEL_CLASH.x &&
          Math.abs(other.y - place.y) < LABEL_CLASH.y,
      }))
      .filter((entry) => entry.near)
      .map((entry) => entry.i);
    return (close.indexOf(index) - (close.length - 1) * HALF) * LABEL_CLASH.step;
  });
}

/** How far an edge of this stroke width stops short of its target: the length of its arrow head. */
export function arrowInset(strokeWidth: number): number {
  return ARROW.size * strokeWidth;
}

/** The place of a band as it is drawn: the band of the answer touches its neighbours, so each band gives up half of
 * `BAND_GAP` at the top and at the bottom. */
export function bandPlace(band: { y: number; height: number }): { y: number; height: number } {
  return { y: band.y + BAND_GAP * HALF, height: Math.max(band.height - BAND_GAP, NO_INSET) };
}

/** A stripe as it is drawn: the layers of one row share it, the side lane is one column. */
export interface DrawnBand {
  key: string;
  name: string;
  rank: number;
  y: number;
  height: number;
  lane: boolean;
  /** Left edge and width of the side lane; `null` for a row, which spans the picture. */
  x: number | null;
  width: number | null;
}

/** Joins the layers that stand in one row (ADR 0280) into one stripe with their names. */
export function drawnBands(bands: readonly LayerBand[]): DrawnBand[] {
  const drawn = new Map<string, DrawnBand>();
  for (const band of bands) {
    const lane = band.lane === true;
    const key = `${lane ? BAND_KEY.lane : BAND_KEY.row}${band.rank}`;
    const found = drawn.get(key);
    if (found) {
      found.name = `${found.name}${BAND_NAME_SEPARATOR}${band.name}`;
      continue;
    }
    drawn.set(key, {
      key,
      name: band.name,
      rank: band.rank,
      y: band.y,
      height: band.height,
      lane,
      x: lane ? (band.x ?? NO_INSET) : null,
      width: band.width ? band.width : null,
    });
  }
  return [...drawn.values()];
}

/** The colour variable of a layer box by its row, so that the rows are told apart. */
export function rankColor(rank: number): string {
  return LAYER_VAR + ((rank % LAYER_COLORS) + 1) + ")";
}
