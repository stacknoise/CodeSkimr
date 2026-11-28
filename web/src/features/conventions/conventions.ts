import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND } from "./consts";
import type { ConventionsOut } from "./types";

/** What the last check of one project left: its answer or its failure, and when it was done. */
interface Outcome {
  answer: ConventionsOut | null;
  failure: Failure | null;
  at: Date;
}

/** The outcome per project. It lives in the memory of the app only (nothing is stored): it stays
 * while the user visits other screens and is gone when the app is reloaded. */
const [outcomes, setOutcomes] = createSignal<ReadonlyMap<number, Outcome>>(
  new Map<number, Outcome>(),
);
/** The projects whose check runs now. */
const [runningProjects, setRunningProjects] = createSignal<ReadonlySet<number>>(new Set<number>());

const shown = (): Outcome | undefined => {
  const project = activeProject();
  return project === null ? undefined : outcomes().get(project);
};

/** What the last check of the project that is shown found; `null` until one ran for it. */
export const conventionsAnswer = (): ConventionsOut | null => shown()?.answer ?? null;
/** The failure of the last check of the project that is shown; `null` if it worked. */
export const conventionsFailure = (): Failure | null => shown()?.failure ?? null;
/** Whether a check of the project that is shown is running. */
export const conventionsRunning = (): boolean => {
  const project = activeProject();
  return project !== null && runningProjects().has(project);
};
/** When the last check of the project that is shown was done. */
export const conventionsCheckedAt = (): Date | null => shown()?.at ?? null;

function remember(project: number, outcome: Outcome): void {
  setOutcomes((all) => new Map(all).set(project, outcome));
}

function setRunning(project: number, running: boolean): void {
  setRunningProjects((all) => {
    const next = new Set(all);
    if (running) next.add(project);
    else next.delete(project);
    return next;
  });
}

/** Checks the files of a project folder against the code rules. */
export async function runConventionsCheck(project: number): Promise<void> {
  setRunning(project, true);
  try {
    const answer = await runCommand<ConventionsOut>(COMMAND.check, { project });
    remember(project, { answer, failure: null, at: new Date() });
  } catch (error) {
    remember(project, { answer: null, failure: failed(error), at: new Date() });
  } finally {
    setRunning(project, false);
  }
}

/** Forgets what was found for all projects. */
export function resetConventions(): void {
  setOutcomes(new Map<number, Outcome>());
  setRunningProjects(new Set<number>());
}
