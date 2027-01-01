import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { activeProject } from "../../shared/project/active";
import { COMMAND, PLAN_CHANGED_CODE, TASK, type PlanDecision, type TaskStatus } from "./consts";
import { openWork } from "./page";

/** The plan of a work (`work.plan`). `text` and `comment` are untrusted text. */
export interface PlanAnswer {
  text: string;
  version: number;
  state: string;
  comment: string | null;
  written: number;
}

/** What the tab "Plan" knows: the work it was read for, the status, the plan (`null` while no agent
 * handed one in), the code of a failure, and what went wrong with the last decision. */
export interface PlanState {
  work: number | null;
  status: TaskStatus;
  plan: PlanAnswer | null;
  code: ErrorCode | null;
  /** The last decision was not saved. */
  failed: boolean;
  /** The plan changed while the person read: the new version is shown and not yet decided on. */
  stale: boolean;
}

const LOADING: PlanState = {
  work: null,
  status: TASK.loading,
  plan: null,
  code: null,
  failed: false,
  stale: false,
};
const [state, setState] = createSignal<PlanState>(LOADING);

/** The plan of the open work, as far as it was read. Take it only where `work` is the open work. */
export const workPlan = state;

/** Reads the plan of the open work. `stale` says the plan changed under a decision. */
export async function loadPlan(stale = false): Promise<void> {
  const project = activeProject();
  const work = openWork();
  if (project === null || work === null) {
    return;
  }
  try {
    const answer = await runCommand<{ plan: PlanAnswer | null }>(COMMAND.plan, { project, work });
    if (work === openWork()) {
      setState({ ...LOADING, work, status: TASK.ready, plan: answer.plan, stale });
    }
  } catch (error) {
    if (work === openWork()) {
      const code = error instanceof ApiError ? error.code : null;
      setState({ ...LOADING, work, status: TASK.failed, code });
    }
  }
}

/** Approves the plan or asks for changes, for the version that is shown. A plan that changed since
 * is read again and shown as not decided on. */
export async function decidePlan(decision: PlanDecision, comment: string): Promise<void> {
  const project = activeProject();
  const work = openWork();
  const shown = state().plan;
  if (project === null || work === null || shown === null) {
    return;
  }
  try {
    const input = { project, work, version: shown.version, decision, comment };
    const answer = await runCommand<{ plan: PlanAnswer | null }>(COMMAND.planDecide, input);
    if (work === openWork()) {
      setState({ ...LOADING, work, status: TASK.ready, plan: answer.plan });
    }
  } catch (error) {
    if (error instanceof ApiError && error.code === PLAN_CHANGED_CODE) {
      await loadPlan(true);
    } else if (work === openWork()) {
      setState({ ...state(), failed: true });
    }
  }
}

/** Forgets what was read; for tests and when the project changes. */
export function resetPlan(): void {
  setState(LOADING);
}
