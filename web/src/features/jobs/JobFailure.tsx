import { For, Show } from "solid-js";
import { codeText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { OUTCOME } from "../../shared/project/report";
import { ErrorDetails } from "../../shared/ui/ErrorDetails";
import { projects } from "../projects/projects";
import { reportRow, type ReportRow } from "../projects/reportText";
import type { JobInfo } from "../scan/jobs";
import { JOB_STATUS } from "../scan/consts";
import { BareButton } from "../../shared/ui/Button";
import styles from "./JobFailure.module.css";

/** Whether the row of a job has details to open: it failed. */
export function hasFailure(job: JobInfo): boolean {
  return job.status === JOB_STATUS.failed;
}

/** The languages of the last stage 2 run of the project that failed, the one of the job only if
 * the job names a language. */
function failedRows(job: JobInfo): ReportRow[] {
  const lines = projects().find((row) => row.id === job.project)?.report?.level2?.languages ?? [];
  return lines
    .filter((line) => line.outcome === OUTCOME.failed)
    .filter((line) => job.language === null || line.language === job.language)
    .map(reportRow);
}

function Row(props: { row: ReportRow }) {
  return (
    <li class={styles.item}>
      <b>{props.row.language}</b>
      <span>{props.row.text}</span>
      <Show when={props.row.code}>
        {(code) => <ErrorDetails code={code() as ErrorCode} message={props.row.text} />}
      </Show>
      <span class={styles.todo}>{props.row.todo}</span>
    </li>
  );
}

/** What is known about the failure: the failed languages of the stage 2 report with their code,
 * text and the sentence "What to do", else the code of the job, else where to look. */
function Reasons(props: { job: JobInfo }) {
  const rows = () => failedRows(props.job);
  return (
    <Show
      when={rows().length > 0}
      fallback={
        <Show
          when={props.job.code}
          fallback={<p class={styles.none}>{t(I18N_KEYS.JOBS_DETAILS_NONE)}</p>}
        >
          {(code) => <ErrorDetails code={code() as ErrorCode} message={codeText(code())} />}
        </Show>
      }
    >
      <ul class={styles.list}>
        <For each={rows()}>{(row) => <Row row={row} />}</For>
      </ul>
    </Show>
  );
}

/** The button "Details" of a failed job (UI principle: what the terminal tells about a failure is
 * also in the UI). */
export function DetailsButton(props: { open: boolean; onToggle: () => void }) {
  return (
    <BareButton class={styles.toggle} aria-expanded={props.open} onClick={props.onToggle}>
      {props.open ? t(I18N_KEYS.JOBS_DETAILS_HIDE) : t(I18N_KEYS.JOBS_DETAILS)}
    </BareButton>
  );
}

/** The part that opens under the row of a failed job. */
export function JobFailure(props: { job: JobInfo }) {
  return (
    <div class={styles.reasons} data-failure={props.job.id}>
      <Reasons job={props.job} />
    </div>
  );
}
