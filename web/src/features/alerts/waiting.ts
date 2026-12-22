import { pollUnanswered } from "../../shared/api/poll";
import { activeProject } from "../../shared/project/active";
import { loadReviews, openReviews, resetReviews } from "../instructions/store";
import { WAITING_POLL_MS } from "./consts";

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

/** Control and direction characters that an agent may put into a title to hide or turn text. */
const HIDDEN_CHARACTERS = /[\p{Cc}\p{Cf}\u2028\u2029]/gu;

/** The title as the drawer shows it: without characters that are not shown or that turn the text
 * around. The title stays an agent's text; the drawer sets it as text, never as markup. */
export function plainTitle(title: string): string {
  return title.replace(HIDDEN_CHARACTERS, "").trim();
}

/** How many decisions wait. */
export const waitingInstructionCount = (): number => openReviews().length;

/** Reads what waits in the project (the list the page of the instructions shows, too). A failed
 * read keeps the last entries; no project has none. */
export async function refreshWaiting(project: number | null): Promise<void> {
  if (project === null) {
    resetReviews();
    return;
  }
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
