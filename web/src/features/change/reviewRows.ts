import { PERCENT } from "./consts";
import {
  FRESHNESS,
  ITEM_KIND,
  ITEM_STATE,
  KEY_JOIN,
  PARAMETER_JOIN,
  REVIEW_FILTER,
} from "./reviewConsts";
import type { ReviewItem, ReviewProgress } from "./reviewTypes";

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

/** The key of an item: what the server needs to find it again (kind, name and parameters, or the
 * path of a file). */
export function itemKey(item: ReviewItem): string {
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
  return item.item === ITEM_KIND.file
    ? { project, review, state, path: item.name }
    : { project, review, state, kind: item.kind, name: item.name, parameters: item.parameters };
}

/** The share of the items that are checked and have not changed again, in whole percent. */
export function donePercent(progress: ReviewProgress): number {
  return progress.total === 0
    ? 0
    : Math.floor(((progress.checked - progress.changed_again) / progress.total) * PERCENT);
}
