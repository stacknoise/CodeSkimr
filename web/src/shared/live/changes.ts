import { MARK } from "./consts";

/** What a scan did to an item of a list, a tree or a diagram (ADR 0275). */
export type Mark = (typeof MARK)[keyof typeof MARK];

/** The marks that follow from two readings of the same items: an item only in `after` is new, an
 * item only in `before` is removed, an item in both whose `same` test fails is changed. `key` names
 * an item by something that stays the same from scan to scan (a qualified name, never a row
 * number or an id of a snapshot). Equal items get no mark. */
export function diffMarks<T>(
  before: readonly T[],
  after: readonly T[],
  key: (item: T) => string,
  same: (previous: T, next: T) => boolean,
): Map<string, Mark> {
  const marks = new Map<string, Mark>();
  const old = new Map(before.map((item) => [key(item), item] as const));
  for (const item of after) {
    const previous = old.get(key(item));
    if (previous === undefined) {
      marks.set(key(item), MARK.new);
    } else if (!same(previous, item)) {
      marks.set(key(item), MARK.changed);
    }
    old.delete(key(item));
  }
  for (const name of old.keys()) {
    marks.set(name, MARK.removed);
  }
  return marks;
}

/** Whether so many items changed that single ones must not glow: more than `limit` marks, or
 * more than `share` (0 to 1) of the `total` items. */
export function tooMany(marks: ReadonlyMap<string, Mark>, total: number, limits: Limits): boolean {
  return marks.size > limits.rows || (total > 0 && marks.size / total > limits.share);
}

/** Where single marks give way to a mark of the whole screen. */
export interface Limits {
  rows: number;
  share: number;
}
