import { createSignal } from "solid-js";
import { activeProject } from "../../shared/project/active";
import { ApiError } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { runCommand } from "../../shared/api/commands";
import { openWork } from "./page";
import { COMMAND, TASK, type TaskStatus } from "./consts";

/** One scanned state of a work (`work.states`). */
export interface StateRow {
  snapshot: number;
  commit: string | null;
  scanned: number;
  fork: boolean;
  files: number;
  symbols: number;
}

/** What the tab "History" knows: the work it was read for, the status, the states and the code of
 * a failure. */
export interface HistoryState {
  work: number | null;
  status: TaskStatus;
  states: StateRow[];
  code: ErrorCode | null;
}

const LOADING: HistoryState = { work: null, status: TASK.loading, states: [], code: null };
const [state, setState] = createSignal<HistoryState>(LOADING);

/** The states of the open work, as far as they were read. Take them only where `work` is the open
 * work. */
export const workHistory = state;

/** Reads the states of the open work. */
export async function loadHistory(): Promise<void> {
  const project = activeProject();
  const work = openWork();
  if (project === null || work === null) {
    return;
  }
  try {
    const answer = await runCommand<{ states: StateRow[] }>(COMMAND.states, { project, work });
    if (work === openWork()) {
      setState({ work, status: TASK.ready, states: answer.states, code: null });
    }
  } catch (error) {
    if (work === openWork()) {
      const code = error instanceof ApiError ? error.code : null;
      setState({ work, status: TASK.failed, states: [], code });
    }
  }
}

/** Forgets what was read; for tests and when the project changes. */
export function resetHistory(): void {
  setState(LOADING);
}
