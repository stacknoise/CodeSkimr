import {
  ARROW,
  EDGE,
  EDGE_STYLE,
  LAYER_COLORS,
  LAYER_VAR,
  HALF,
  LOOP_HEIGHT,
  LOOP_LABEL,
  NO_INSET,
  PATH_CURVE,
  PAIR_SHIFT,
  PATH_MOVE,
  SPACE,
} from "./consts";
import type { LayerBox, LayerLink } from "./types";

/** How an edge is drawn, from the selection and the switches of the toolbar. */
export type EdgeKind = (typeof EDGE)[keyof typeof EDGE];

/** The look of `link`: a break of the layering is always red; an edge in a cycle is red while nothing is selected or
 * the edge touches the selection; the edges of the selection are coloured by direction; all others are weak. */
export function edgeKind(link: LayerLink, selected: string | null): EdgeKind {
  if (link.violates_layering) {
    return EDGE.violation;
  }
  if (link.in_cycle && (selected === null || link.from === selected || link.to === selected)) {
    return EDGE.cycle;
  }
  if (link.from === selected) {
    return EDGE.out;
  }
  return link.to === selected ? EDGE.in : EDGE.weak;
}

/** The selected box and every box joined to it by an edge; `null` while nothing is selected. The
 * other boxes are drawn faint. Only edges that are drawn count. */
export function relatedTo(
  selected: string | null,
  links: readonly LayerLink[],
  violationsOnly: boolean,
): Set<string> | null {
  if (selected === null) {
    return null;
  }
  const names = new Set([selected]);
  for (const link of links) {
    if (shown(link, violationsOnly) && (link.from === selected || link.to === selected)) {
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
  const ax = middleX(from, shift);
  const bx = middleX(to, shift);
  if (from.y === to.y) {
    const rise = from.y - LOOP_HEIGHT;
    return curve(
      { x: ax, y: from.y },
      { x: bx, y: to.y - inset },
      { x: ax, y: rise },
      { x: bx, y: rise },
    );
  }
  const down = from.y < to.y;
  const startY = down ? from.y + from.height : from.y;
  const endY = down ? to.y : to.y + to.height;
  const middle = (startY + endY) * HALF;
  return curve(
    { x: ax, y: startY },
    { x: bx, y: down ? endY - inset : endY + inset },
    { x: ax, y: middle },
    { x: bx, y: middle },
  );
}

/** Where the number of an edge is written: on the middle of the curve `edgePath` draws (moved sideways by `shift` like the curve) between the two boxes. */
export function edgeLabelAt(
  from: LayerBox,
  to: LayerBox,
  shift: number = NO_INSET,
): { x: number; y: number } {
  const x = (middleX(from, shift) + middleX(to, shift)) * HALF;
  if (from.y === to.y) {
    return { x, y: from.y - LOOP_HEIGHT * LOOP_LABEL };
  }
  const down = from.y < to.y;
  const startY = down ? from.y + from.height : from.y;
  const endY = down ? to.y : to.y + to.height;
  return { x, y: (startY + endY) * HALF };
}

/** How far an edge of this stroke width stops short of its target: the length of its arrow head. */
export function arrowInset(strokeWidth: number): number {
  return ARROW.size * strokeWidth;
}

/** The colour variable of a layer box by its row, so that the rows are told apart. */
export function rankColor(rank: number): string {
  return LAYER_VAR + ((rank % LAYER_COLORS) + 1) + ")";
}
