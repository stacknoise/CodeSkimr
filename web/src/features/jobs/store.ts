import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { isOpen, isRunning, jobList, refreshJobs } from "../scan/jobs";
import type { JobInfo } from "../scan/jobs";
import { JOB_STATUS } from "../scan/consts";
import { COMMAND_JOBS_CLEAR, TAB, type TabId } from "./consts";

const [shown, setShown] = createSignal(false);
const [tab, setTab] = createSignal<TabId>(TAB.running);
const [seenAt, setSeenAt] = createSignal(0);
const [clearFailed, setClearFailed] = createSignal(false);

/** Whether the panel is shown. */
export const jobsShown = shown;
/** The tab of the panel that is shown. */
export const jobsTab = tab;
export const selectJobsTab = setTab;
/** Whether the last attempt to clear the list failed. */
export const jobsClearFailed = clearFailed;

/** The open jobs: what runs and what waits, newest first. */
export const openJobs = (): JobInfo[] => jobList().filter(isOpen);

/** The jobs that run now. */
export const runningJobs = (): JobInfo[] => jobList().filter(isRunning);

/** The jobs that wait for their turn in the queue (ADR 0223). */
export const waitingJobs = (): JobInfo[] =>
  jobList().filter((job) => job.status === JOB_STATUS.waiting);

/** The closed jobs, newest first. */
export const endedJobs = (): JobInfo[] => jobList().filter((job) => !isOpen(job));

/** Whether a job failed since the panel was opened last: the number of the button is red then. */
export const unseenFailure = (): boolean =>
  jobList().some((job) => job.status === JOB_STATUS.failed && (job.ended_ms ?? 0) > seenAt());

/** Opens the panel on the tab that has something to show, and takes note that the failures that
 * are listed now were seen. */
export function showJobs(): void {
  setSeenAt(Date.now());
  setClearFailed(false);
  if (openJobs().length === 0 && endedJobs().length > 0) {
    setTab(TAB.ended);
  } else if (runningJobs().length === 0 && waitingJobs().length > 0) {
    setTab(TAB.waiting);
  } else {
    setTab(TAB.running);
  }
  setShown(true);
  void refreshJobs();
}

/** Closes the panel; a failure that came while it was open counts as seen. */
export function hideJobs(): void {
  setSeenAt(Date.now());
  setShown(false);
}

/** Forgets the closed jobs on the server and reads the list again. */
export async function clearEnded(): Promise<void> {
  setClearFailed(false);
  try {
    await runCommand(COMMAND_JOBS_CLEAR);
    await refreshJobs();
  } catch {
    setClearFailed(true);
  }
}

/** Closes the panel and forgets what was seen; for tests. */
export function resetJobsPanel(): void {
  setShown(false);
  setTab(TAB.running);
  setSeenAt(0);
  setClearFailed(false);
}
