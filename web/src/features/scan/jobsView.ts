import { currentLanguage, t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { compareValues, type SortState } from "../../shared/table/sort";
import { SCAN_MODE } from "../projects/consts";
import {
  JOB_COLUMN,
  JOB_KIND_SCAN,
  JOB_STATUS,
  JOB_STATUS_TEXT,
  ORIGIN_TERMINAL,
  ORIGIN_TEXT,
  STAGE_TEXT,
  STAGES,
  STEP_STAGE,
} from "./consts";
import { isRunning, type JobInfo } from "./jobs";

/** The words for a channel; the channel itself if this version does not know it. */
export function originText(origin: string): string {
  const key = ORIGIN_TEXT[origin];
  return key === undefined ? origin : t(key);
}

/** The words for a state of a job. */
export function statusText(status: string): string {
  const key = JOB_STATUS_TEXT[status];
  return key === undefined ? status : t(key);
}

/** The words for the state of a job. A scan of the console that was lost after its last stage of
 * level 1 had saved the snapshot, so only level 2 is missing, and the words say so. Other
 * channels do not always run level 2, so they keep the plain words. A lost row ends with its last
 * heartbeat, so its duration does not include a level 2 that stopped beating. */
export function stateText(job: JobInfo): string {
  const savedLevel1 =
    job.status === JOB_STATUS.lost &&
    job.kind === JOB_KIND_SCAN &&
    job.origin === ORIGIN_TERMINAL &&
    job.stage === STEP_STAGE &&
    job.total > 0 &&
    job.done >= job.total;
  return savedLevel1 ? t(I18N_KEYS.SCAN_JOBS_STATUS_LOST_LEVEL2) : statusText(job.status);
}

/** The words for a kind of scan. */
export function modeOf(mode: string | null): string {
  return t(
    mode === SCAN_MODE.incremental ? I18N_KEYS.SCAN_MODE_INCREMENTAL : I18N_KEYS.SCAN_MODE_FULL,
  );
}

function stageName(stage: string): string {
  const known = STAGES.find((name) => name === stage);
  return known === undefined ? stage : t(STAGE_TEXT[known].name);
}

/** The stage and the count of a job, or nothing while it has told nothing. */
export function progressText(job: JobInfo): string {
  if (job.stage === null) {
    return "";
  }
  const stage = stageName(job.stage);
  return job.total > 0
    ? t(I18N_KEYS.SCAN_JOBS_PROGRESS, { stage, done: job.done, total: job.total })
    : t(I18N_KEYS.SCAN_JOBS_PROGRESS_UNKNOWN, { stage });
}

/** How long a job ran, in milliseconds; a running one runs until `now`. */
export function durationMs(job: JobInfo, now: number): number {
  const end = job.ended_ms ?? (isRunning(job) ? now : job.updated_ms);
  return Math.max(end - job.started_ms, 0);
}

/** The value of a job in a column, for sorting. */
function valueOf(job: JobInfo, column: string, now: number): string | number {
  switch (column) {
    case JOB_COLUMN.origin:
      return originText(job.origin);
    case JOB_COLUMN.mode:
      return modeOf(job.mode);
    case JOB_COLUMN.status:
      return stateText(job);
    case JOB_COLUMN.progress:
      return job.total > 0 ? job.done / job.total : 0;
    case JOB_COLUMN.duration:
      return durationMs(job, now);
    default:
      return job.started_ms;
  }
}

/** The jobs in the order of a column; without a sort the order of the server stays. */
export function sortJobs(jobs: readonly JobInfo[], sort: SortState | null, now: number): JobInfo[] {
  if (sort === null) {
    return [...jobs];
  }
  const language = currentLanguage();
  return [...jobs].sort((a, b) =>
    compareValues(
      valueOf(a, sort.column, now),
      valueOf(b, sort.column, now),
      sort.direction,
      language,
    ),
  );
}

/** The sentence that tells why a scan cannot start or be stopped here: where it runs. */
export function elsewhereText(key: MessageKey, origin: string): string {
  return t(key, { origin: originText(origin) });
}
