import { createSignal } from "solid-js";
import { withMember } from "../../shared/collections/toggled";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { projects } from "../projects/projects";
import { MS_PER_SECOND } from "./consts";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND } from "./consts";
import { resetFindings } from "./findingsWindow";
import type { BaselineWritten, ConventionsOut } from "./types";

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

/** Whether the newest scan of the shown project is newer than the last check: the files may have
 * changed since, and the check is not run again by itself because it is expensive (ADR 0275). */
export function checkedBeforeLastScan(): boolean {
  const at = conventionsCheckedAt();
  const project = activeProject();
  const scan = project === null ? undefined : projects().find((row) => row.id === project)?.scan;
  return (
    at !== null &&
    scan !== undefined &&
    scan !== null &&
    scan.created * MS_PER_SECOND > at.getTime()
  );
}

function remember(project: number, outcome: Outcome): void {
  setOutcomes((all) => new Map(all).set(project, outcome));
}

function setRunning(project: number, running: boolean): void {
  setRunningProjects((all) => withMember(all, project, running));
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
  resetFindings();
}

/** How many findings are new: all of them but the ones of the baseline. */
export const newTotal = (answer: ConventionsOut): number => answer.total - answer.known;
/** How many entries of the baseline no finding matches any more: the debts that were paid. */
export const droppedEntries = (answer: ConventionsOut): number =>
  Math.max(0, answer.baseline_entries - answer.known);

const [knownShown, setKnownShown] = createSignal(false);
/** Whether the table lists the known findings too; it is kept while other screens are visited. */
export const showKnown = knownShown;
/** Lists the known findings in the table, or leaves them out. */
export const setShowKnown = (shown: boolean): void => {
  setKnownShown(shown);
};

const [baselineFailure, setBaselineFailure] = createSignal<Failure | null>(null);
/** Why the last attempt to write the baseline failed; `null` if it did not. */
export const baselineWriteFailure = baselineFailure;
/** Forgets the failure of an earlier attempt. */
export const clearBaselineFailure = (): void => {
  setBaselineFailure(null);
};

/** Writes the baseline of the project from a check of the whole folder and then checks again, so
 * the screen shows what the file now holds. Tells whether it worked. */
export async function writeBaseline(project: number): Promise<boolean> {
  setBaselineFailure(null);
  try {
    await runCommand<BaselineWritten>(COMMAND.baseline, { project });
  } catch (error) {
    setBaselineFailure(failed(error));
    return false;
  }
  await runConventionsCheck(project);
  return true;
}
