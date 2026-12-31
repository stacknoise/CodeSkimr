import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { activeProject } from "../../shared/project/active";
import type { ChangeAnswer } from "../change/types";
import { CHANGES, COMMAND, NO_COMPARISON_CODE, TAB, type ChangesStatus, type Tab } from "./consts";

/** What the page knows about the changes of the open work: the status, the answer once it is
 * ready and the code of a failure. */
export interface ChangesState {
  status: ChangesStatus;
  answer: ChangeAnswer | null;
  code: ErrorCode | null;
}

const LOADING: ChangesState = { status: CHANGES.loading, answer: null, code: null };

const [openId, setOpenId] = createSignal<number | null>(null);
const [state, setState] = createSignal<ChangesState>(LOADING);
const [tab, setTab] = createSignal<Tab>(TAB.changes);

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
}

/** Reads the changes of the open work: its fork point against its newest state. While the work
 * has no state of its fork point or no other state yet, the server says so (`CMP-201`): that is
 * no failure, the page waits for the next round of the poller. */
export async function loadChanges(): Promise<void> {
  const project = activeProject();
  const work = openId();
  if (project === null || work === null) {
    return;
  }
  try {
    const answer = await runCommand<ChangeAnswer>(COMMAND.changes, { project, work });
    if (work === openId()) {
      setState({ status: CHANGES.ready, answer, code: null });
    }
  } catch (error) {
    if (work !== openId()) {
      return;
    }
    const code = error instanceof ApiError ? error.code : null;
    const status = code === NO_COMPARISON_CODE ? CHANGES.none : CHANGES.failed;
    setState({ status, answer: null, code });
  }
}

/** Forgets what was chosen and read; for tests. */
export function resetWorkPage(): void {
  setOpenId(null);
  setState(LOADING);
  setTab(TAB.changes);
}
