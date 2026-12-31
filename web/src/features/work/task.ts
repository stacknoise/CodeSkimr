import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { activeProject } from "../../shared/project/active";
import { COMMAND, TASK, type TaskStatus } from "./consts";
import { openWork } from "./page";

/** A list of names with the count before the server cut it. */
export interface Names {
  total: number;
  items: string[];
}

/** The changed symbols of the work sorted against its task. */
export interface TaskReport {
  inside: Names;
  beyond: Names;
  unchanged: Names;
}

/** The answer of `work.task`. `text`, `modules` and `symbols` are untrusted text. */
export interface TaskAnswer {
  source: string | null;
  file: string;
  text: string | null;
  modules: string[];
  symbols: string[];
  report: TaskReport | null;
  changes_cut: boolean;
}

/** What the page knows about the task of the work it shows: the work it was read for, the status,
 * the answer once it is ready and the code of a failure. */
export interface TaskState {
  work: number | null;
  status: TaskStatus;
  answer: TaskAnswer | null;
  code: ErrorCode | null;
}

const LOADING: TaskState = { work: null, status: TASK.loading, answer: null, code: null };
const [state, setState] = createSignal<TaskState>(LOADING);

/** The task of the open work, as far as it was read. Take it only where `work` is the open work. */
export const workTask = state;

/** Reads the task of the open work: its file or its text, and the changes sorted against it. */
export async function loadTask(): Promise<void> {
  const project = activeProject();
  const work = openWork();
  if (project === null || work === null) {
    return;
  }
  try {
    const answer = await runCommand<TaskAnswer>(COMMAND.task, { project, work });
    if (work === openWork()) {
      setState({ work, status: TASK.ready, answer, code: null });
    }
  } catch (error) {
    if (work === openWork()) {
      const code = error instanceof ApiError ? error.code : null;
      setState({ work, status: TASK.failed, answer: null, code });
    }
  }
}

/** Forgets what was read; for tests and when the project changes. */
export function resetTask(): void {
  setState(LOADING);
}
