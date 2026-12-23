import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage } from "../../shared/i18n/i18n";
import { COMMAND as EXPLAIN_COMMAND, MODE_CODE } from "../explain/consts";
import type { ExplainAnswer } from "../explain/types";
import { failed, type Failure } from "../explorer/failure";
import { FOCUS, REVIEW_COMMAND, REVIEW_POLL_MS, type ReviewFocus, STATE } from "./consts";
import type { ReviewPreview, ReviewResult } from "./types";
import { resetReviewUnit, reviewUnitChoice, reviewUnitSelection } from "./unit";

/** What this page knows of the review of one symbol. It lives in memory of the page only (ADR 0257
 * point 7): the result is held by the program, this is the shown copy of it. */
export interface ReviewEntry {
  /** The id of the review that runs or ran last, `null` before the first start. */
  id: number | null;
  /** Whether a review of this symbol runs. */
  running: boolean;
  /** Since when the review runs (milliseconds since 1970), `null` if none does. */
  since: number | null;
  /** The last finished result; it stays while a new run is under way or fails. */
  result: ReviewResult | null;
  /** The user asked to run again: the start page is shown, the result stays behind it. */
  again: boolean;
  failure: Failure | null;
}

const EMPTY: ReviewEntry = {
  id: null,
  running: false,
  since: null,
  result: null,
  again: false,
  failure: null,
};

const [entries, setEntries] = createSignal<ReadonlyMap<string, ReviewEntry>>(new Map());
const [preview, setPreview] = createSignal<ReviewPreview | null>(null);
const [previewing, setPreviewing] = createSignal(false);
const [previewFailure, setPreviewFailure] = createSignal<Failure | null>(null);
const [focus, setFocus] = createSignal<ReviewFocus>(FOCUS.general);
const [code, setCode] = createSignal<ExplainAnswer | null>(null);

/** The timers of the looks at the running reviews, by key. */
const timers = new Map<string, ReturnType<typeof setTimeout>>();
/** Counts the previews asked for; the answer of an earlier one is dropped. */
let previewSequence = 0;

const keyOf = (project: number, symbol: number): string => `${project}:${symbol}`;

/** The state of the review of a symbol. */
export function reviewEntry(project: number, symbol: number): ReviewEntry {
  return entries().get(keyOf(project, symbol)) ?? EMPTY;
}

function update(key: string, change: Partial<ReviewEntry>): void {
  setEntries((now) => new Map(now).set(key, { ...(now.get(key) ?? EMPTY), ...change }));
}

/** What would be sent, as the server said last; `null` while it is read. */
export const reviewPreview = preview;
/** Whether the preview is read. */
export const reviewPreviewing = previewing;
/** Why the last preview or start failed, `null` if it did not. */
export const reviewPreviewFailure = previewFailure;
/** The focus of the next review. */
export const reviewFocus = focus;
export const setReviewFocus = setFocus;
/** The code of the symbol with its colours, read for the display of the result. */
export const reviewCode = code;

/** Stops every look at a running review (the page is left). */
export function stopReviewPolling(): void {
  timers.forEach((timer) => clearTimeout(timer));
  timers.clear();
}

/** Forgets everything: the shown results, the preview and the timers (a project is closed). */
export function resetReview(): void {
  stopReviewPolling();
  previewSequence += 1;
  setEntries(new Map());
  setPreview(null);
  setPreviewFailure(null);
  setCode(null);
  setFocus(FOCUS.general);
  resetReviewUnit();
}

/** Reads what would be sent for a symbol; nothing is sent. A review of the symbol that runs from
 * before (another window) is taken up. */
export async function loadReviewPreview(project: number, symbol: number): Promise<void> {
  previewSequence += 1;
  const mine = previewSequence;
  setPreviewing(true);
  setPreviewFailure(null);
  try {
    const files = reviewUnitSelection(symbol);
    const read = await runCommand<ReviewPreview>(REVIEW_COMMAND.preview, {
      project,
      symbol,
      focus: focus(),
      answer_language: currentLanguage(),
      ...(files === null ? {} : { files }),
    });
    if (mine === previewSequence) {
      setPreview(read);
      adoptRunning(project, symbol, read.running_id ?? null);
    }
  } catch (error) {
    if (mine === previewSequence) {
      setPreview(null);
      setPreviewFailure(failed(error));
    }
  } finally {
    if (mine === previewSequence) {
      setPreviewing(false);
    }
  }
}

/** Takes up a review that the server runs and this page does not know. */
function adoptRunning(project: number, symbol: number, id: number | null): void {
  const key = keyOf(project, symbol);
  if (id !== null && !reviewEntry(project, symbol).running) {
    update(key, { id, running: true, since: Date.now(), failure: null });
    watch(project, symbol, id);
  }
}

/** Reads the colours of the code of the symbol for the display of the result. A failure leaves the
 * code plain. */
export async function loadReviewCode(project: number, symbol: number): Promise<void> {
  setCode(null);
  try {
    const read = await runCommand<ExplainAnswer>(EXPLAIN_COMMAND.explain, {
      project,
      symbol,
      mode: MODE_CODE,
    });
    setCode(read.symbol === symbol ? read : null);
  } catch {
    setCode(null);
  }
}

/** Starts the review that the preview named. Only the digest of the preview the user saw goes
 * with it, so the server sends no other text (ADR 0257 point 5). */
export async function startReview(project: number, symbol: number): Promise<void> {
  const shown = preview();
  const key = keyOf(project, symbol);
  if (shown === null || shown.symbol !== symbol) {
    return;
  }
  // Read before the page changes to the running view, which drops the choice of files.
  const unit = reviewUnitChoice();
  update(key, { failure: null, running: true, since: Date.now() });
  try {
    const started = await runCommand<{ id: number }>(REVIEW_COMMAND.start, {
      project,
      symbol,
      focus: focus(),
      answer_language: currentLanguage(),
      digest: shown.digest,
      ...(unit === null ? {} : unit),
    });
    update(key, { id: started.id, running: true });
    watch(project, symbol, started.id);
  } catch (error) {
    update(key, { running: false, failure: failed(error) });
    void loadReviewPreview(project, symbol);
  }
}

/** Looks again in a moment at a review that runs. */
function watch(project: number, symbol: number, id: number): void {
  const key = keyOf(project, symbol);
  clearTimeout(timers.get(key));
  timers.set(
    key,
    setTimeout(() => void look(project, symbol, id), REVIEW_POLL_MS),
  );
}

/** One look at a running review; it is shown when it ended. */
async function look(project: number, symbol: number, id: number): Promise<void> {
  const key = keyOf(project, symbol);
  try {
    const read = await runCommand<ReviewResult>(REVIEW_COMMAND.get, { project, id });
    if (reviewEntry(project, symbol).id !== id) {
      return;
    }
    if (read.state === STATE.running) {
      watch(project, symbol, id);
    } else if (read.state === STATE.done) {
      update(key, { running: false, since: null, result: read, again: false });
    } else {
      update(key, { running: false });
    }
  } catch (error) {
    if (reviewEntry(project, symbol).id === id) {
      update(key, { running: false, failure: failed(error) });
    }
  }
}

/** Ends the request of a running review; the provider still bills what was sent. */
export async function cancelReview(project: number, symbol: number): Promise<void> {
  const key = keyOf(project, symbol);
  const { id } = reviewEntry(project, symbol);
  if (id === null) {
    return;
  }
  clearTimeout(timers.get(key));
  timers.delete(key);
  try {
    await runCommand(REVIEW_COMMAND.cancel, { project, id });
    update(key, { running: false });
  } catch (error) {
    update(key, { failure: failed(error) });
  }
}

/** "Run again": back to the preview; the last result stays in memory until a new one is there. */
export function reviewAgain(project: number, symbol: number): void {
  update(keyOf(project, symbol), { again: true, failure: null });
  // The digest of a preview is good for one start only, so the page needs a new one.
  void loadReviewPreview(project, symbol);
}

/** Back from the preview of a new run to the result that is still there. */
export function reviewBack(project: number, symbol: number): void {
  update(keyOf(project, symbol), { again: false });
}

/** Shows the review with this id, which the program holds: a finished one as the result of its
 * symbol, a running one as running. A failure is shown on the symbol's tab by its next look. */
export async function adoptReview(project: number, id: number): Promise<void> {
  try {
    const read = await runCommand<ReviewResult>(REVIEW_COMMAND.get, { project, id });
    const key = keyOf(project, read.symbol);
    if (read.state === STATE.running) {
      update(key, { id, running: true, since: read.started_ms, failure: null });
      watch(project, read.symbol, id);
    } else if (read.state === STATE.done) {
      update(key, { id, running: false, since: null, result: read, again: false, failure: null });
    }
  } catch {
    // The tab then shows the start page; the message that sent the user here named a review that
    // the program no longer holds (XPL-701).
  }
}
