import { createMemo, createSignal, Show, For } from "solid-js";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import type { SortState } from "../../shared/table/sort";
import { SortedHead } from "../../shared/table/SortedHead";
import { seconds } from "../projects/format";
import { useNow } from "../projects/useNow";
import {
  JOB_COLUMNS,
  JOB_STATUS,
  JOBS_DEFAULT_SORT,
  JOBS_TABLE_KEY,
  MS_PER_SECOND,
  SECONDS_UNIT,
} from "./consts";
import { isRunning, jobListFailed, jobsOf, type JobInfo } from "./jobs";
import { durationMs, modeOf, originText, progressText, sortJobs, statusText } from "./jobsView";
import { ListHead } from "./ListSection";
import { moment } from "./moment";
import styles from "./Lists.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(
  JOBS_TABLE_KEY,
  JOB_COLUMNS.map((column) => column.id),
);
const [sort, setSort] = createSignal<SortState | null>(JOBS_DEFAULT_SORT);

/** The state of a job; a failed one carries its error code, which explains itself on hover. */
function State(props: { job: JobInfo }) {
  const bad = () => props.job.status === JOB_STATUS.lost || props.job.status === JOB_STATUS.failed;
  return (
    <td classList={{ [styles.bad ?? ""]: bad() }}>
      {statusText(props.job.status)}
      <Show when={props.job.code}>
        {(code) => <span title={errorText(code() as ErrorCode)}> {code()}</span>}
      </Show>
    </td>
  );
}

function Row(props: { job: JobInfo; now: number }) {
  return (
    <tr classList={{ [styles.current ?? ""]: props.job.status === JOB_STATUS.running }}>
      <td>{moment(Math.floor(props.job.started_ms / MS_PER_SECOND))}</td>
      <td>{originText(props.job.origin)}</td>
      <td>{modeOf(props.job.mode)}</td>
      <State job={props.job} />
      <td>{progressText(props.job)}</td>
      <td class={styles.number}>
        {seconds(durationMs(props.job, props.now) / MS_PER_SECOND, currentLanguage())}
        {SECONDS_UNIT}
      </td>
    </tr>
  );
}

/** The table of the scans of other programs, built like the table of the last scans. */
function Table(props: { jobs: readonly JobInfo[]; now: number }) {
  bindSortToAddress(JOBS_TABLE_KEY, sort, setSort, JOBS_DEFAULT_SORT);
  return (
    <div class={styles.wrap}>
      <table
        class={styles.table}
        {...columns.attrs()}
        aria-label={t(I18N_KEYS.SCAN_JOBS_TABLE_LABEL)}
      >
        <SortedHead
          columns={columns}
          heads={JOB_COLUMNS}
          order={{ sort, setSort }}
          numberClass={styles.number}
        />
        <tbody>
          <For each={props.jobs}>{(job) => <Row job={job} now={props.now} />}</For>
        </tbody>
      </table>
    </div>
  );
}

/** The scans of the project that ran or run in another program: a console, its watch mode or an
 * agent (ADR 0120). The list is kept by the server for 24 hours; a scan that stopped reporting is
 * shown as ended without a sign of life. It is drawn like the list of the last scans (ADR 0155). */
export function ExternalJobs(props: { project: number }) {
  const now = useNow(() => jobsOf(props.project).some(isRunning));
  const shown = createMemo(() => sortJobs(jobsOf(props.project), sort(), now()));
  return (
    <section class={styles.history} aria-label={t(I18N_KEYS.SCAN_JOBS_TITLE)}>
      <ListHead
        title={t(I18N_KEYS.SCAN_JOBS_TITLE)}
        count={t(I18N_KEYS.SCAN_JOBS_COUNT, { count: shown().length })}
        hint={t(I18N_KEYS.SCAN_JOBS_HINT)}
      />
      <Show when={jobListFailed()}>
        <div class={styles.note} role="status">
          {t(I18N_KEYS.SCAN_HISTORY_FAILED)}
        </div>
      </Show>
      <Show
        when={shown().length > 0}
        fallback={<div class={styles.note}>{t(I18N_KEYS.SCAN_JOBS_EMPTY)}</div>}
      >
        <Table jobs={shown()} now={now()} />
        <div class={styles.note}>{t(I18N_KEYS.SCAN_JOBS_NOTE)}</div>
      </Show>
    </section>
  );
}
