import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { COMMAND_JOBS_LIST, JOB_EVENT, JOB_STATUS, ORIGIN_BROWSER } from "./consts";

/** One job of the register: a scan that runs or ran in another program (`jobs.list`, ADR 0120). */
export interface JobInfo {
  id: number;
  kind: string;
  project: number;
  /** `terminal`, `watch` or `mcp`. */
  origin: string;
  mode: string;
  /** `running`, `finished`, `failed`, `cancelled` or `lost`. */
  status: string;
  stage: string | null;
  done: number;
  total: number;
  stage_elapsed_ms: number;
  /** Milliseconds since the Unix epoch. */
  started_ms: number;
  updated_ms: number;
  ended_ms: number | null;
  /** The code of a failure. */
  code: string | null;
  snapshot: number | null;
}

interface JobsAnswer {
  jobs: JobInfo[];
}

const [jobs, setJobs] = createSignal<JobInfo[]>([]);
const [failed, setFailed] = createSignal(false);

/** The jobs of other programs as the server told them last, newest first. */
export const jobList = jobs;

/** Whether the last attempt to read the list failed; the old list stays. */
export const jobListFailed = failed;

/** Reads the list again. A failed call keeps the list that is shown and says so. */
export async function refreshJobs(): Promise<void> {
  try {
    const answer = await runCommand<JobsAnswer>(COMMAND_JOBS_LIST);
    setJobs(answer.jobs);
    setFailed(false);
  } catch {
    setFailed(true);
  }
}

/** The jobs of a project that ran in another program, in the order the server gave them. The
 * app's own scans are not in the register; a row of the channel `browser` would be shown by the
 * history of the scans instead. */
export function jobsOf(project: number): JobInfo[] {
  return jobs().filter((job) => job.project === project && job.origin !== ORIGIN_BROWSER);
}

/** The project of a `job_changed` message, or `null` if the text is no such message. */
export function parseJobEvent(text: string): number | null {
  try {
    const event = JSON.parse(text) as { type?: unknown; project?: unknown } | null;
    return event?.type === JOB_EVENT && typeof event.project === "number" ? event.project : null;
  } catch {
    return null;
  }
}

/** Whether a scan that the list of projects says runs in `origin` runs in another program. */
export function runsElsewhere(origin: string | null | undefined): origin is string {
  return origin !== null && origin !== undefined && origin !== ORIGIN_BROWSER;
}

/** Whether a job still runs. */
export function isRunning(job: JobInfo): boolean {
  return job.status === JOB_STATUS.running;
}

/** Forgets the list; for tests. */
export function resetJobs(): void {
  setJobs([]);
  setFailed(false);
}
