import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { activeProject } from "../../shared/project/active";
import type { ReviewAnswer, ReviewItem } from "../change/reviewTypes";
import { COMMAND, ITEM, NO_COMPARISON_CODE, REVIEW, type ReviewStatus } from "./consts";
import { openWork } from "./page";

/** What the tab knows about the review of the open work: the work it was read for, the status,
 * the review once it is ready and the code of a failure. */
export interface ReviewState {
  work: number | null;
  status: ReviewStatus;
  review: ReviewAnswer | null;
  code: ErrorCode | null;
}

/** The answer of `review.copy`: the text that is copied, its length and the objections in it. */
export interface CopyAnswer {
  text: string;
  length: number;
  objections: number;
}

const LOADING: ReviewState = { work: null, status: REVIEW.loading, review: null, code: null };
const [state, setState] = createSignal<ReviewState>(LOADING);
const [failed, setFailed] = createSignal(false);
const [copy, setCopy] = createSignal<CopyAnswer | null>(null);

/** The review of the open work, as far as it was read. */
export const workReview = state;
/** Whether the last change of an item failed. */
export const actionFailed = failed;
/** The text for an agent while it is shown, `null` while it is not. */
export const copyShown = copy;

function failureCode(error: unknown): ErrorCode | null {
  return error instanceof ApiError ? error.code : null;
}

/** Notes whether a change of an item made elsewhere (the working mode) worked, and reads the
 * review again. */
export async function noteChange(done: boolean): Promise<void> {
  setFailed(!done);
  await loadReview();
}

/** Starts the review of the open work or brings it up to date, and shows it. */
export async function loadReview(): Promise<void> {
  const project = activeProject();
  const work = openWork();
  if (project === null || work === null) {
    return;
  }
  try {
    const review = await runCommand<ReviewAnswer>(COMMAND.review, { project, work });
    if (work === openWork()) {
      setState({ work, status: REVIEW.ready, review, code: null });
    }
  } catch (error) {
    if (work !== openWork()) {
      return;
    }
    const code = failureCode(error);
    const status = code === NO_COMPARISON_CODE ? REVIEW.none : REVIEW.failed;
    setState({ work, status, review: null, code });
  }
}

/** The fields that name an item in a command: a symbol by kind, name and parameters, a file by path. */
function itemFields(item: ReviewItem): Record<string, unknown> {
  return item.kind === null
    ? { path: item.name }
    : { kind: item.kind, name: item.name, parameters: item.parameters };
}

/** Runs a command on an item of the review, then reads the review again; `failed` tells whether it
 * worked. */
async function changeItem(
  command: string,
  item: ReviewItem,
  extra: Record<string, unknown>,
): Promise<boolean> {
  const project = activeProject();
  const review = state().review;
  if (project === null || review === null) {
    return false;
  }
  try {
    await runCommand(command, { project, review: review.id, ...itemFields(item), ...extra });
    setFailed(false);
  } catch {
    setFailed(true);
  }
  await loadReview();
  if (copy() !== null) {
    await loadCopy();
  }
  return !failed();
}

/** Checks an item, or makes it open again; checking takes an objection away. */
export function tick(item: ReviewItem): Promise<boolean> {
  const checked = item.state === ITEM.checked;
  return changeItem(COMMAND.setState, item, { state: checked ? ITEM.open : ITEM.checked });
}

/** Objects to an item with a kind and a reason. */
export function objectTo(item: ReviewItem, kind: string, reason: string): Promise<boolean> {
  return changeItem(COMMAND.object, item, { objection: kind, reason });
}

/** Takes the objection to an item back. */
export function withdrawFrom(item: ReviewItem): Promise<boolean> {
  return changeItem(COMMAND.withdraw, item, {});
}

/** Builds the text for an agent and shows it. */
export async function loadCopy(): Promise<void> {
  const project = activeProject();
  const review = state().review;
  if (project === null || review === null) {
    return;
  }
  try {
    setCopy(await runCommand<CopyAnswer>(COMMAND.copy, { project, review: review.id }));
  } catch {
    setCopy(null);
  }
}

/** Hides the text for an agent. */
export function hideCopy(): void {
  setCopy(null);
}

/** Forgets what was read; for tests and when the project changes. */
export function resetReview(): void {
  setState(LOADING);
  setFailed(false);
  setCopy(null);
}
