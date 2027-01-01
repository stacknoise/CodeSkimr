import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { activeProject } from "../../shared/project/active";
import type { ChangeAnswer } from "../change/types";
import {
  BASE,
  CHANGES,
  COMMAND,
  NO_COMPARISON_CODE,
  SINCE,
  TAB,
  type Base,
  type ChangesStatus,
  type Tab,
} from "./consts";

/** What the page knows about the changes of the open work: the status, the answer once it is
 * ready and the code of a failure. */
export interface ChangesState {
  status: ChangesStatus;
  answer: ChangeAnswer | null;
  code: ErrorCode | null;
  /** The status of `work.since` when it has no changes to show, else `null`. */
  note: string | null;
}

/** The answer of `work.since`. */
interface SinceAnswer {
  status: string;
  comparison: ChangeAnswer | null;
}

const LOADING: ChangesState = { status: CHANGES.loading, answer: null, code: null, note: null };

const [openId, setOpenId] = createSignal<number | null>(null);
const [state, setState] = createSignal<ChangesState>(LOADING);
const [tab, setTab] = createSignal<Tab>(TAB.changes);
const [base, setBase] = createSignal<Base>(BASE.fork);
const [marked, setMarked] = createSignal<boolean | null>(null);
/** The commit of the newest state the page showed; `null` before an answer held one. */
const [shown, setShown] = createSignal<string | null>(null);

/** What the changes are held against. */
export const changesBase = base;
/** Whether the last try to mark a state as seen worked; `null` before one was made. */
export const markedSeen = marked;

/** The tab of the page that is shown. */
export const pageTab = tab;
/** Shows another tab of the page. */
export const showPageTab = setTab;

/** The id of the work whose page is open, `null` if none was chosen. */
export const openWork = openId;
/** The changes of the open work. */
export const workChanges = state;

/** Chooses the work whose page opens next. */
export function chooseWork(work: number): void {
  setOpenId(work);
  setState(LOADING);
  setTab(TAB.changes);
  setBase(BASE.fork);
  setMarked(null);
  setShown(null);
}

/** The answer of the server for the chosen base as a state of the page. */
async function readChanges(project: number, work: number): Promise<ChangesState> {
  if (base() === BASE.since) {
    const since = await runCommand<SinceAnswer>(COMMAND.since, { project, work });
    if (since.status === SINCE.changes && since.comparison !== null) {
      return { status: CHANGES.ready, answer: since.comparison, code: null, note: null };
    }
    return { status: CHANGES.note, answer: null, code: null, note: since.status };
  }
  const answer = await runCommand<ChangeAnswer>(COMMAND.changes, { project, work });
  return { status: CHANGES.ready, answer, code: null, note: null };
}

/** Reads the changes of the open work: its fork point, or the state the person marked as seen,
 * against its newest state. While the work has no state of its fork point or no other state yet,
 * the server says so (`CMP-201`): that is no failure, the page waits for the next round of the
 * poller. */
export async function loadChanges(): Promise<void> {
  const project = activeProject();
  const work = openId();
  if (project === null || work === null) {
    return;
  }
  const chosen = base();
  try {
    const next = await readChanges(project, work);
    if (work === openId() && chosen === base()) {
      setState(next);
      noteShown(next.answer?.target.commit ?? null);
    }
  } catch (error) {
    if (work !== openId() || chosen !== base()) {
      return;
    }
    const code = error instanceof ApiError ? error.code : null;
    const status = code === NO_COMPARISON_CODE ? CHANGES.none : CHANGES.failed;
    setState({ status, answer: null, code, note: null });
  }
}

/** Remembers the commit of the state the page shows; a newer one ends the note about the mark,
 * because that mark was not made for this state. */
function noteShown(commit: string | null): void {
  if (commit === null || commit === shown()) {
    return;
  }
  setShown(commit);
  setMarked(null);
}

/** Holds the changes against another base and reads them. */
export function showBase(next: Base): void {
  setMarked(null);
  setBase(next);
  setState(LOADING);
  void loadChanges();
}

/** Marks the state the page shows as seen (the newest one while it shows none); the view "since I
 * last looked" then shows only what comes after it. */
export async function markSeen(): Promise<void> {
  const project = activeProject();
  const work = openId();
  if (project === null || work === null) {
    return;
  }
  try {
    const answer = await runCommand<{ marked: boolean }>(COMMAND.seen, {
      project,
      work,
      ...(shown() === null ? {} : { shown: shown() }),
    });
    setMarked(answer.marked);
  } catch {
    setMarked(false);
    return;
  }
  if (base() === BASE.since) {
    await loadChanges();
  }
}

/** Forgets what was chosen and read; for tests. */
export function resetWorkPage(): void {
  setOpenId(null);
  setState(LOADING);
  setTab(TAB.changes);
  setBase(BASE.fork);
  setMarked(null);
  setShown(null);
}
