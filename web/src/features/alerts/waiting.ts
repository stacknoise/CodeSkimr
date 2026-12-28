import { pollUnanswered } from "../../shared/api/poll";
import { activeProject } from "../../shared/project/active";
import { loadReviews, openReviews, resetReviews } from "../instructions/store";
import { WAITING_POLL_MS } from "./consts";
import { loadDecided } from "./decided";
import { refreshOthers } from "./others";
import { plainTitle } from "./title";

/** One decision that waits: a proposal of an agent for an approved document, or a document that
 * only is a proposal. The title was written by an agent: it is shown as plain text, nothing else
 * of the proposal is kept here. `key` is the key of the proposal on the page of the instructions. */
export interface WaitingEntry {
  key: string;
  title: string;
}

/** The decisions of the open project that wait, one entry each. */
export const waitingInstructions = (): WaitingEntry[] =>
  openReviews().map((review) => ({ key: review.key, title: plainTitle(review.title) }));

/** How many decisions wait. */
export const waitingInstructionCount = (): number => openReviews().length;

/** Reads what waits in the project (the list the page of the instructions shows, too). A failed
 * read keeps the last entries; no project has none. */
export async function refreshWaiting(project: number | null): Promise<void> {
  void refreshOthers();
  if (project === null) {
    resetReviews();
    return;
  }
  void loadDecided(project);
  await loadReviews(project);
}

/** Forgets the entries, for a project that was just opened: those of the one before must not stay
 * on the bell if the first read of the new one fails. */
export function clearWaiting(): void {
  resetReviews();
}

/** Asks for the entries of the open project over and over, but not while the page is hidden;
 * returns the function that stops it. */
export function watchWaiting(): () => void {
  return pollUnanswered(
    () => (document.hidden ? Promise.resolve() : refreshWaiting(activeProject())),
    WAITING_POLL_MS,
  );
}
