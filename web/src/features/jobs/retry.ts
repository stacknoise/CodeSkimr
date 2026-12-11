import { navigate } from "../../app/router";
import { RULES_ROUTE, STATS_ROUTE } from "../../app/consts";
import { openProject } from "../../shared/project/active";
import { isExporting, exportProject } from "../export/exportHtml";
import { projects, projectsScanning, rescanProject } from "../projects/projects";
import { SCAN_MODE } from "../projects/consts";
import type { JobInfo } from "../scan/jobs";
import { RETRY_STATUSES, KIND } from "./consts";
import { hideJobs } from "./store";

/** Whether a job can be run again: it ended without a result (it failed, was cancelled or got
 * lost). A finished job has nothing to repeat. */
export function canRetry(job: JobInfo): boolean {
  // Shrinking the file runs in the console and is started there again, never as a scan.
  return job.kind !== KIND.compact && RETRY_STATUSES.includes(job.status);
}

/** Whether the same work is already under way, which is the reason to grey the button out. */
export function retryBlocked(job: JobInfo): boolean {
  if (job.kind === KIND.export) {
    return isExporting();
  }
  if (job.kind === KIND.stats || job.kind === KIND.rules) {
    return false;
  }
  return projectsScanning().has(job.project);
}

/** The page that runs a job of the kind again by opening it, `null` for the other kinds. */
function pageOf(job: JobInfo): string | null {
  if (job.kind === KIND.stats) {
    return STATS_ROUTE.path;
  }
  return job.kind === KIND.rules ? RULES_ROUTE.path : null;
}

/** Runs the command again that started the job (ADR 0123): a scan and a run of stage 2 start
 * again, an export is made again, statistics and rules are opened as a page. */
export function retryJob(job: JobInfo): void {
  if (!canRetry(job) || retryBlocked(job)) {
    return;
  }
  const page = pageOf(job);
  if (page !== null) {
    openProject(job.project);
    navigate(page);
    hideJobs();
    return;
  }
  if (job.kind === KIND.export) {
    const name = projects().find((row) => row.id === job.project)?.name ?? String(job.project);
    void exportProject(job.project, name);
    return;
  }
  void rescanProject(
    job.project,
    true,
    job.mode === SCAN_MODE.full,
    job.kind === KIND.level2 && (job.languages?.length ?? 0) <= 1
      ? (job.language ?? undefined)
      : undefined,
  );
}
