import type { ChangeAnswer } from "../change/types";

/** The groups of the changes of a work, in the order they are listed. */
export const CAUSE = {
  added: "added",
  changed: "changed",
  removed: "removed",
  moved: "moved",
} as const;
export type Cause = (typeof CAUSE)[keyof typeof CAUSE];

/** One changed symbol of a work as the page lists it. */
export interface ChangeRow {
  /** Unique within the list. */
  key: string;
  cause: Cause;
  name: string;
  kind: string;
  path: string;
}

/** The changed symbols of an answer of `work.changes`, group by group: new, changed, removed, moved.
 * The server cuts the lists at `compare.max_symbols`; `isCut` tells whether it did. */
export function changeRows(answer: ChangeAnswer): ChangeRow[] {
  const plain = (cause: Cause, symbols: ChangeAnswer["added"]["items"]) =>
    symbols.map((symbol) => ({
      key: `${cause}:${symbol.id}`,
      cause,
      name: symbol.qualified_name,
      kind: symbol.kind,
      path: symbol.path,
    }));
  const matched = (cause: Cause, pairs: ChangeAnswer["changed"]["items"]) =>
    pairs.map((pair) => ({
      key: `${cause}:${pair.target.id}`,
      cause,
      name: pair.target.qualified_name,
      kind: pair.target.kind,
      path: pair.target.path,
    }));
  return [
    ...plain(CAUSE.added, answer.added.items),
    ...matched(CAUSE.changed, answer.changed.items),
    ...plain(CAUSE.removed, answer.removed.items),
    ...matched(CAUSE.moved, answer.moved.items),
  ];
}

/** Whether any of the lists of the answer was cut. */
export function isCut(answer: ChangeAnswer): boolean {
  return [answer.added, answer.changed, answer.removed, answer.moved].some((list) => list.is_cut);
}

/** How many layer rules the work breaks that its fork point did not: violations and cycles. */
export function layerBreaks(answer: ChangeAnswer): number {
  return answer.layers.new_violations.length + answer.layers.new_cycles.length;
}
