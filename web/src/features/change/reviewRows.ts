import { PERCENT, RISK_LEVEL } from "./consts";
import {
  FRESHNESS,
  ITEM_KIND,
  ITEM_STATE,
  KEY_JOIN,
  PARAMETER_JOIN,
  REVIEW_FILTER,
  REVIEW_STAND,
  type ReviewStand,
} from "./reviewConsts";
import type { ReviewItem, ReviewLevel, ReviewProgress } from "./reviewTypes";

/** Whether an item changed again since it was checked, or is gone. */
export function changedAgain(item: ReviewItem): boolean {
  return item.freshness !== FRESHNESS.current;
}

/** Whether an item still needs a look: it is not checked, or it changed since it was. */
export function isLeft(item: ReviewItem): boolean {
  return item.state !== ITEM_STATE.checked || changedAgain(item);
}

/** The items a filter lets through, in the order of the review, and only those whose name or path
 * holds the text (without regard to case). */
export function visibleItems(
  items: readonly ReviewItem[],
  filter: string,
  text: string,
): ReviewItem[] {
  const needle = text.trim().toLowerCase();
  return items.filter((item) => {
    const byState =
      filter === REVIEW_FILTER.all ||
      (filter === REVIEW_FILTER.left && isLeft(item)) ||
      (filter === REVIEW_FILTER.later && item.state === ITEM_STATE.later) ||
      (filter === REVIEW_FILTER.checked && item.state === ITEM_STATE.checked);
    return byState && (needle === "" || item.name.toLowerCase().includes(needle));
  });
}

/** What names an item. */
type ItemKeyParts = Pick<ReviewItem, "item" | "kind" | "name" | "parameters">;

/** The key of an item: what the server needs to find it again (kind, name and parameters, or the
 * path of a file). */
export function itemKey(item: ItemKeyParts): string {
  return [item.item, item.kind ?? "", item.name, item.parameters.join(PARAMETER_JOIN)].join(
    KEY_JOIN,
  );
}

/** The input of `review.set_state` for an item and the state it should get. */
export function stateInput(
  project: number,
  review: number,
  item: ReviewItem,
  state: string,
): Record<string, unknown> {
  return { project, review, state, ...itemInput(item) };
}

/** The fields that name an item in the input of a command: a path, or kind, name and parameters. */
export function itemInput(item: ReviewItem): Record<string, unknown> {
  return item.item === ITEM_KIND.file
    ? { path: item.name }
    : { kind: item.kind, name: item.name, parameters: item.parameters };
}

/** How far a review is: with items that changed again, finished, or still open. */
export function standOf(progress: ReviewProgress): ReviewStand {
  if (progress.changed_again > 0) {
    return REVIEW_STAND.again;
  }
  return progress.total > 0 && progress.checked === progress.total
    ? REVIEW_STAND.done
    : REVIEW_STAND.open;
}

/** The share of the items that are checked and have not changed again, in whole percent. */
export function donePercent(progress: ReviewProgress): number {
  return progress.total === 0
    ? 0
    : Math.floor(((progress.checked - progress.changed_again) / progress.total) * PERCENT);
}

/** The levels of a review by the key of the item they belong to. */
export type LevelIndex = ReadonlyMap<string, ReviewLevel>;

/** The levels by item key; empty before they are read. */
export function levelIndex(levels: readonly ReviewLevel[]): LevelIndex {
  const key = (level: ReviewLevel) =>
    itemKey({
      item: ITEM_KIND.symbol,
      kind: level.kind,
      name: level.name,
      parameters: level.parameters,
    });
  return new Map(levels.map((level) => [key(level), level]));
}

/** How far a review is on one level: the items of the level that are checked, and all of them. */
export interface LevelProgress {
  level: string;
  checked: number;
  total: number;
}

/** The progress on each level, from the highest, for the levels that have items. An item without a
 * level (a file, or a symbol the comparison does not list any more) is on no level. */
export function levelProgress(items: readonly ReviewItem[], levels: LevelIndex): LevelProgress[] {
  return [RISK_LEVEL.high, RISK_LEVEL.medium, RISK_LEVEL.routine]
    .map((level) => {
      const own = items.filter((item) => levels.get(itemKey(item))?.level === level);
      return { level, total: own.length, checked: own.filter((item) => !isLeft(item)).length };
    })
    .filter((one) => one.total > 0);
}
