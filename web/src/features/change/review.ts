import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND } from "./consts";
import { ITEM_STATE } from "./reviewConsts";
import { changedAgain, levelIndex, stateInput, type LevelIndex } from "./reviewRows";
import type {
  ReviewAnswer,
  ReviewDone,
  ReviewItem,
  ReviewLevelsAnswer,
  ReviewListAnswer,
} from "./reviewTypes";
import type { Selection } from "./types";

const [reviews, setReviews] = createSignal<readonly ReviewAnswer[] | null>(null);
const [shown, setShown] = createSignal<ReviewAnswer | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [busy, setBusy] = createSignal(false);
const [levels, setLevels] = createSignal<LevelIndex>(new Map());
/** The review the levels were read for. */
let levelsFor: number | null = null;
/** Counts the resets, so that an answer for a project that is no longer shown is dropped. */
let generation = 0;
/** Counts the reads of one review, so that only the newest choice is shown. */
let latestShow = 0;
/** How many commands are running. */
let running = 0;

/** The scope fields of a command: what is not picked is left out, the server then takes the
 * newest scans. */
function selectionInput(picked: Selection): Record<string, unknown> {
  return {
    ...(picked.base === null ? {} : { base: picked.base }),
    ...(picked.target === null ? {} : { target: picked.target }),
    ...(picked.more === undefined || picked.more.length === 0 ? {} : { more_targets: picked.more }),
  };
}

/** The reviews of the project with their progress, or `null` before the first read. */
export const reviewList = reviews;
/** The review whose items are shown, read against the newest snapshot. */
export const reviewShown = shown;
/** Why the last read or change failed. */
export const reviewFailure = failure;
/** Whether a command of the reviews is running. */
export const reviewBusy = busy;
/** The level of attention of the symbols of the review shown, by item key; empty until read. */
export const reviewLevels = levels;

/** Forgets what was read, for another project or a screen that is left. */
export function resetReview(): void {
  generation += 1;
  setReviews(null);
  setShown(null);
  setLevels(new Map());
  levelsFor = null;
  setFailure(null);
}

/** Runs one command and keeps its failure; returns `null` if it failed or if the screen was reset
 * meanwhile, as the answer is then for something that is no longer shown. */
async function attempt<Output>(command: string, input: unknown): Promise<Output | null> {
  const mine = generation;
  running += 1;
  setBusy(true);
  setFailure(null);
  try {
    const output = await runCommand<Output>(command, input);
    return mine === generation ? output : null;
  } catch (error) {
    if (mine === generation) {
      setFailure(failed(error));
    }
    return null;
  } finally {
    running -= 1;
    setBusy(running > 0);
  }
}

/** Reads the reviews of the project and shows the newest one with its items. */
export async function loadReviews(project: number): Promise<void> {
  const list = await attempt<ReviewListAnswer>(COMMAND.reviewList, { project });
  if (list === null) {
    return;
  }
  setReviews(list.reviews);
  const keep = shown();
  const chosen =
    list.reviews.find((review) => review.id === keep?.id) ?? list.reviews[list.reviews.length - 1];
  if (chosen === undefined) {
    latestShow += 1;
    setShown(null);
    return;
  }
  await showReview(project, chosen.id);
}

/** Shows a review with its items. */
export async function showReview(project: number, review: number): Promise<void> {
  latestShow += 1;
  const mine = latestShow;
  const read = await attempt<ReviewAnswer>(COMMAND.reviewGet, { project, review });
  if (read !== null && mine === latestShow) {
    setShown(read);
    if (levelsFor !== review) {
      levelsFor = review;
      setLevels(new Map());
      void loadLevels(project, review);
    }
  }
}

/** Reads the levels of `review` for a screen that shows it without the reviews of this view (the
 * working mode of a work); nothing is read again while they were read for it already. */
export function readReviewLevels(project: number, review: number): void {
  if (levelsFor !== review) {
    levelsFor = review;
    setLevels(new Map());
    void loadLevels(project, review);
  }
}

/** Reads the levels of the review that is shown. They only add to the list, so a failure shows
 * nothing and leaves the list as it is. */
async function loadLevels(project: number, review: number): Promise<void> {
  const before = generation;
  try {
    const read = await runCommand<ReviewLevelsAnswer>(COMMAND.reviewLevels, { project, review });
    if (before === generation && levelsFor === review) {
      setLevels(levelIndex(read.levels));
    }
  } catch {
    if (before === generation && levelsFor === review) {
      setLevels(new Map());
    }
  }
}

/** Gives a review another scope; its ticks stay. The review and its levels are read again.
 * Answers whether the scope was changed. */
export async function changeReviewScope(
  project: number,
  review: number,
  picked: Selection,
): Promise<boolean> {
  const done = await attempt<ReviewAnswer>(COMMAND.reviewChangeScope, {
    project,
    review,
    ...selectionInput(picked),
  });
  if (done === null) {
    return false;
  }
  levelsFor = null;
  await loadReviews(project);
  return true;
}

/** Starts a review of the difference that is picked (the newest two scans if nothing is picked). */
export async function startReview(
  project: number,
  name: string,
  picked: Selection,
): Promise<boolean> {
  const made = await attempt<ReviewAnswer>(COMMAND.reviewCreate, {
    project,
    name,
    ...selectionInput(picked),
  });
  if (made === null) {
    return false;
  }
  await loadReviews(project);
  return true;
}

/** Sets the state of an item and reads the review again, so that the numbers and the item are the
 * server's. Answers whether the state was set. */
export async function setItemState(
  project: number,
  review: ReviewAnswer,
  item: ReviewItem,
  state: string,
): Promise<boolean> {
  const next = state === item.state && !changedAgain(item) ? ITEM_STATE.open : state;
  const done = await attempt<ReviewDone>(
    COMMAND.reviewSetState,
    stateInput(project, review.id, item, next),
  );
  if (done === null) {
    return false;
  }
  await showReview(project, review.id);
  return true;
}

/** Deletes a review and shows the one that is left, if any. */
export async function deleteReview(project: number, review: number): Promise<void> {
  const done = await attempt<ReviewDone>(COMMAND.reviewDelete, { project, review });
  if (done !== null) {
    latestShow += 1;
    setShown(null);
    await loadReviews(project);
  }
}
