import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed as failureOf, type Failure } from "../projects/projects";
import {
  COMMAND_JOBS_CANCEL,
  COMMAND_JOBS_LIST,
  JOB_EVENT,
  JOB_PROGRESS_EVENT,
  JOB_STATUS,
  ORIGIN_BROWSER,
} from "./consts";

/** One job of the register: a scan that runs or ran in another program (`jobs.list`, ADR 0120). */
export interface JobInfo {
  /** `r<n>` for a row of the register, `s<n>` for a job of the server (ADR 0123). */
  id: string;
  /** `scan`, `level2`, `stats` or `export`. */
  kind: string;
  project: number;
  /** `terminal`, `watch` or `mcp`. */
  origin: string;
  mode: string | null;
  /** `running`, `finished`, `failed`, `cancelled` or `lost`. */
  status: string;
  stage: string | null;
  language: string | null;
  /** All languages of the indexer run of a stage 2 job; empty for other jobs. */
  languages?: string[];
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
  /** Whether the server can stop the job. */
  cancelable: boolean;
  /** Why a stage 2 run did not start (`paused`, `busy`, `not_confirmed` …). */
  skip?: string | null;
  /** Only for an `ai_review` job (ADR 0257): the id of the review, which `symbols.review_ai_get`
   * takes, the symbol it is about (qualified name and kind label) and, once it is done, how many
   * findings it has. */
  review?: number | null;
  symbol?: string | null;
  symbol_kind?: string | null;
  findings?: number | null;
}

interface JobsAnswer {
  jobs: JobInfo[];
}

const [jobs, setJobs] = createSignal<JobInfo[]>([]);
const [clock, setClock] = createSignal(Date.now());

/** When the list was last read or changed, in milliseconds: the "now" of the elapsed times, so that
 * they change when something happened and not on a timer. */
export const jobsClock = clock;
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
    setClock(Date.now());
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

/** The running scan of a project in another program that can be asked to stop: an agent's scan
 * cannot (`cancelable` is false), so none is given for it. */
export function stoppableJobOf(project: number): JobInfo | null {
  return jobsOf(project).find((job) => isRunning(job) && job.cancelable) ?? null;
}

const [asked, setAsked] = createSignal<ReadonlySet<string>>(new Set());
const [stopFailure, setStopFailure] = createSignal<Failure | null>(null);

/** Whether a stop was asked for `job` and the scan has not ended yet. A new run of a watch mode is
 * another job, so it is never shown as asked. */
export function stopAsked(job: string): boolean {
  return asked().has(job);
}

/** Why the last attempt to stop a scan failed; `null` after a success or before the first try. */
export const stopFailed = stopFailure;

/** Forgets the failure of the last attempt, for example because another project is shown. */
export function clearStopFailure(): void {
  setStopFailure(null);
}

/** Asks the program that runs `job` to stop it. It ends at its next safe point and the list shows
 * that; until then the job counts as asked. A refusal or a failed call is kept for the screen. */
export async function cancelJob(job: string): Promise<void> {
  setStopFailure(null);
  setAsked((was) => new Set(was).add(job));
  try {
    await runCommand(COMMAND_JOBS_CANCEL, { job });
  } catch (error) {
    setAsked((was) => new Set<string>([...was].filter((id) => id !== job)));
    setStopFailure(failureOf(error));
  }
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

/** The job and the numbers of a `job_progressed` message, or `null` if the text is no such message. */
export function parseProgressEvent(
  text: string,
): { job: string; done: number; total: number } | null {
  try {
    const event = JSON.parse(text) as Record<string, unknown> | null;
    if (
      event?.type === JOB_PROGRESS_EVENT &&
      typeof event.job === "string" &&
      typeof event.done === "number" &&
      typeof event.total === "number"
    ) {
      return { job: event.job, done: event.done, total: event.total };
    }
  } catch {
    // Not JSON: not a message of this kind.
  }
  return null;
}

/** Puts the progress of a job of the server into the list without reading it again. */
export function applyJobProgress(text: string): boolean {
  const progress = parseProgressEvent(text);
  if (progress === null) {
    return false;
  }
  setJobs((was) =>
    was.map((job) =>
      job.id === progress.job ? { ...job, done: progress.done, total: progress.total } : job,
    ),
  );
  setClock(Date.now());
  return true;
}

/** Whether a job is open: it runs or waits for a place. */
export function isOpen(job: JobInfo): boolean {
  return job.status === JOB_STATUS.running || job.status === JOB_STATUS.waiting;
}

/** Whether a job still runs. */
export function isRunning(job: JobInfo): boolean {
  return job.status === JOB_STATUS.running;
}

/** Moves the "now" of the elapsed times on; the panel calls it on a timer while it is open and a job
 * runs. */
export function tickJobsClock(): void {
  setClock(Date.now());
}

/** Forgets the list; for tests. */
export function resetJobs(): void {
  setAsked(new Set<string>());
  setStopFailure(null);
  setJobs([]);
  setFailed(false);
}
