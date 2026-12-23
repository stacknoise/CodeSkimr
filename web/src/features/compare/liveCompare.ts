import type { Mark } from "../../shared/live/changes";
import { MARK } from "../../shared/live/consts";
import { diffLines } from "../../shared/live/lineDiff";
import { FIGURE_PART, KEY_PART } from "./consts";
import type { CompareAnswer, CompareSide } from "./types";

/** The two sides of an answer, as the keys of the marks name them. */
export const SIDE = { left: "left", right: "right" } as const;
export const SIDES = [SIDE.left, SIDE.right] as const;
export type Side = (typeof SIDE)[keyof typeof SIDE];

/** The key of a line of a side in the marks. */
export const lineKey = (side: Side, index: number): string => [side, index].join(KEY_PART);
/** The key of a figure of a side in the marks. */
export const figureKey = (kind: string, side: Side): string =>
  [FIGURE_PART, kind, side].join(KEY_PART);

/** The lines of a side that the new scan changed or added; a side that moved to another file has
 * no lines to compare. */
function lineMarks(side: Side, before: CompareSide, after: CompareSide): Map<string, Mark> {
  const marks = new Map<string, Mark>();
  const changes = before.path === after.path ? diffLines(before.lines, after.lines) : null;
  for (const [index, mark] of changes?.lines ?? []) {
    marks.set(lineKey(side, index), mark);
  }
  return marks;
}

/** The figures of a side whose value is not the one shown before. */
function figureMarks(side: Side, before: CompareSide, after: CompareSide): Map<string, Mark> {
  const marks = new Map<string, Mark>();
  const old = new Map(before.metrics.map((figure) => [figure.kind, figure.value] as const));
  for (const figure of after.metrics) {
    if (old.get(figure.kind) !== figure.value) {
      marks.set(figureKey(figure.kind, side), MARK.changed);
    }
  }
  return marks;
}

/** What a scan did to a comparison that is shown: the lines and the figures that differ from the
 * answer shown before (ADR 0275). */
export function compareMarks(before: CompareAnswer, after: CompareAnswer): Map<string, Mark> {
  const marks = new Map<string, Mark>();
  for (const side of SIDES) {
    for (const part of [lineMarks, figureMarks]) {
      part(side, before[side], after[side]).forEach((mark, key) => marks.set(key, mark));
    }
  }
  return marks;
}

/** How many lines the two sides have together: what a share of marks is measured against. */
export function lineTotal(answer: CompareAnswer): number {
  return answer.left.lines.length + answer.right.lines.length;
}
