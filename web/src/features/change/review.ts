import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND } from "./consts";
import { ITEM_STATE } from "./reviewConsts";
import { changedAgain, stateInput } from "./reviewRows";
import type { ReviewAnswer, ReviewDone, ReviewItem, ReviewListAnswer } from "./reviewTypes";
import type { Selection } from "./types";

const [reviews, setReviews] = createSignal<readonly ReviewAnswer[] | null>(null);
const [shown, setShown] = createSignal<ReviewAnswer | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [busy, setBusy] = createSignal(false);

/** The reviews of the project with their progress, or `null` before the first read. */
export const reviewList = reviews;
/** The review whose items are shown, read against the newest snapshot. */
export const reviewShown = shown;
/** Why the last read or change failed. */
export const reviewFailure = failure;
/** Whether a command of the reviews is running. */
export const reviewBusy = busy;

/** Forgets what was read, for another project or a screen that is left. */
export function resetReview(): void {
  setReviews(null);
  setShown(null);
  setFailure(null);
  setBusy(false);
}

/** Runs one command and keeps its failure; returns `null` if it failed. */
async function attempt<Output>(command: string, input: unknown): Promise<Output | null> {
  setBusy(true);
  setFailure(null);
  try {
    return await runCommand<Output>(command, input);
  } catch (error) {
    setFailure(failed(error));
    return null;
  } finally {
    setBusy(false);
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
    setShown(null);
    return;
  }
  await showReview(project, chosen.id);
}

/** Shows a review with its items. */
export async function showReview(project: number, review: number): Promise<void> {
  const read = await attempt<ReviewAnswer>(COMMAND.reviewGet, { project, review });
  if (read !== null) {
    setShown(read);
  }
}

/** Starts a review of the difference that is picked (the newest two scans if nothing is picked). */
export async function startReview(project: number, name: string, picked: Selection): Promise<void> {
  const made = await attempt<ReviewAnswer>(COMMAND.reviewCreate, {
    project,
    name,
    ...(picked.base === null ? {} : { base: picked.base }),
    ...(picked.target === null ? {} : { target: picked.target }),
    ...(picked.more === undefined || picked.more.length === 0 ? {} : { more_targets: picked.more }),
  });
  if (made !== null) {
    await loadReviews(project);
  }
}

/** Sets the state of an item and reads the review again, so that the numbers and the item are the
 * server's. */
export async function setItemState(
  project: number,
  review: ReviewAnswer,
  item: ReviewItem,
  state: string,
): Promise<void> {
  const next = state === item.state && !changedAgain(item) ? ITEM_STATE.open : state;
  const done = await attempt<ReviewDone>(
    COMMAND.reviewSetState,
    stateInput(project, review.id, item, next),
  );
  if (done !== null) {
    await showReview(project, review.id);
  }
}

/** Deletes a review and shows the one that is left, if any. */
export async function deleteReview(project: number, review: number): Promise<void> {
  const done = await attempt<ReviewDone>(COMMAND.reviewDelete, { project, review });
  if (done !== null) {
    setShown(null);
    await loadReviews(project);
  }
}
