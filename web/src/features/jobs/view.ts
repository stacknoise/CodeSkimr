import { codeText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { reasonKey } from "../../shared/project/report";
import { projects } from "../projects/projects";
import { SCAN_MODE } from "../projects/consts";
import { JOB_STATUS, ORIGIN_BROWSER, STAGE_TEXT, STAGES } from "../scan/consts";
import type { JobInfo } from "../scan/jobs";
import { isOpen } from "../scan/jobs";
import { originText } from "../scan/jobsView";
import { KIND, KIND_TEXT, LANGUAGE_SEPARATOR, META_SEPARATOR, SPAN, SPAN_DECIMALS } from "./consts";

/** The languages of a stage 2 run, one indexer run for all of them, as one text. */
function languagesOf(job: JobInfo): string {
  const all = job.languages ?? [];
  return all.length > 0 ? all.join(LANGUAGE_SEPARATOR) : (job.language ?? "");
}

/** The words for what a job does: a scan says whether it is full, stage 2 says its language. */
export function titleOf(job: JobInfo): string {
  if (job.kind === KIND.scan && job.mode !== null) {
    return t(
      job.mode === SCAN_MODE.incremental
        ? I18N_KEYS.JOBS_KIND_SCAN_INCREMENTAL
        : I18N_KEYS.JOBS_KIND_SCAN_FULL,
    );
  }
  const languages = languagesOf(job);
  if (job.kind === KIND.level2 && languages !== "") {
    return t(I18N_KEYS.JOBS_KIND_LEVEL2_LANGUAGE, { language: languages });
  }
  const key = KIND_TEXT[job.kind];
  return key === undefined ? job.kind : t(key);
}

/** The name of the project of a job; its number while the list of projects does not know it. */
export function projectName(job: JobInfo): string {
  return projects().find((project) => project.id === job.project)?.name ?? String(job.project);
}

function stageName(stage: string): string {
  const known = STAGES.find((name) => name === stage);
  return known === undefined ? stage : t(STAGE_TEXT[known].name);
}

/** The line under the title: the project and what the job does now, or why it failed. */
export function detailOf(job: JobInfo): string {
  const project = t(I18N_KEYS.JOBS_PROJECT, { project: projectName(job) });
  const parts: string[] = [project];
  const skipped = reasonKey(job.skip);
  if (skipped !== null) {
    parts.push(t(skipped));
  } else if (job.code !== null) {
    parts.push(`${job.code} ${codeText(job.code)}`.trim());
  } else if (isOpen(job) && job.stage !== null) {
    parts.push(stageName(job.stage));
  }
  if (job.origin !== ORIGIN_BROWSER && job.kind === KIND.scan) {
    parts.push(originText(job.origin));
  }
  return parts.join(META_SEPARATOR);
}

/** A length of time in the largest fitting unit: `3,1 s`, `34 s`, `4 min`, `2 h`. */
export function spanText(ms: number, language: string): string {
  if (ms < SPAN.decimalBelow) {
    const value = new Intl.NumberFormat(language, {
      minimumFractionDigits: SPAN_DECIMALS,
      maximumFractionDigits: SPAN_DECIMALS,
    }).format(ms / SPAN.second);
    return t(I18N_KEYS.JOBS_SPAN_SECONDS, { value });
  }
  if (ms < SPAN.minute) {
    return t(I18N_KEYS.JOBS_SPAN_SECONDS, { value: Math.floor(ms / SPAN.second) });
  }
  if (ms < SPAN.hour) {
    return t(I18N_KEYS.JOBS_SPAN_MINUTES, { value: Math.floor(ms / SPAN.minute) });
  }
  return t(I18N_KEYS.JOBS_SPAN_HOURS, { value: Math.floor(ms / SPAN.hour) });
}

/** The amount a job has done, or that it is not known. */
export function countText(job: JobInfo): string {
  return job.total > 0
    ? t(I18N_KEYS.JOBS_COUNT, { done: job.done, total: job.total })
    : t(I18N_KEYS.JOBS_COUNT_UNKNOWN);
}

/** The last line of a row: how long an open job runs and how far it is; when a closed one ended
 * and how long it took. */
export function metaOf(job: JobInfo, now: number, language: string): string {
  if (job.ended_ms === null) {
    const since = t(I18N_KEYS.JOBS_SINCE, {
      time: spanText(Math.max(now - job.started_ms, 0), language),
    });
    return job.status === JOB_STATUS.waiting ? since : [since, countText(job)].join(META_SEPARATOR);
  }
  const ago = t(I18N_KEYS.JOBS_AGO, { time: spanText(Math.max(now - job.ended_ms, 0), language) });
  const took = t(I18N_KEYS.JOBS_AFTER, {
    time: spanText(Math.max(job.ended_ms - job.started_ms, 0), language),
  });
  return [ago, took].join(META_SEPARATOR);
}
