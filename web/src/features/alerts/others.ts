import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { WAITING_COMMAND } from "./consts";

/** A project other than the open one with instructions that wait for a decision. The name is the
 * name the person gave the project; the number is all that is known of the proposals. */
export interface OtherProject {
  project: number;
  name: string;
  waiting: number;
}

interface WaitingOut {
  projects: OtherProject[];
}

const [all, setAll] = createSignal<readonly OtherProject[]>([]);

/** The projects, the open one left out, with decisions that wait. */
export const otherProjectsWaiting = (): readonly OtherProject[] =>
  all().filter((entry) => entry.project !== activeProject());

/** How many decisions wait in the other projects together. */
export const otherWaitingCount = (): number =>
  otherProjectsWaiting().reduce((sum, entry) => sum + entry.waiting, 0);

/** Reads the numbers of all projects with one call. A failed read keeps the last numbers. */
export async function refreshOthers(): Promise<void> {
  try {
    const answer = await runCommand<WaitingOut>(WAITING_COMMAND, {});
    setAll(Array.isArray(answer.projects) ? answer.projects : []);
  } catch {
    // The last numbers stay: the next ask corrects them.
  }
}

/** Forgets the numbers; for tests. */
export function resetOthers(): void {
  setAll([]);
}
