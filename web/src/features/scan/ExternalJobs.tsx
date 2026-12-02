import { createMemo, createSignal, For, Show } from "solid-js";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import type { SortState } from "../../shared/table/sort";
import { SortHead } from "../../shared/table/SortHead";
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
import { FoldSection } from "./FoldSection";
import { isRunning, jobListFailed, jobsOf, type JobInfo } from "./jobs";
import { durationMs, modeOf, originText, progressText, sortJobs, statusText } from "./jobsView";
import { moment } from "./moment";
import styles from "./ExternalJobs.module.css";

const columns = createTableColumns(
  JOBS_TABLE_KEY,
  JOB_COLUMNS.map((column) => column.id),
);
const [sort, setSort] = createSignal<SortState | null>(JOBS_DEFAULT_SORT);

/** The head row: every column sorts when pressed and has the handle for its width. */
function Heads() {
  return (
    <thead>
      <tr>
        <For each={JOB_COLUMNS}>
          {(column) => (
            <SortHead
              columns={columns}
              id={column.id}
              label={t(column.label)}
              sort={sort()}
              numeric={column.number}
              onSort={setSort}
            />
          )}
        </For>
      </tr>
    </thead>
  );
}

function Row(props: { job: JobInfo; now: number }) {
  const lost = () => props.job.status === JOB_STATUS.lost;
  return (
    <tr classList={{ [styles.running ?? ""]: props.job.status === JOB_STATUS.running }}>
      <td>{moment(Math.floor(props.job.started_ms / MS_PER_SECOND))}</td>
      <td>{originText(props.job.origin)}</td>
      <td>{modeOf(props.job.mode)}</td>
      <td classList={{ [styles.bad ?? ""]: lost() || props.job.status === JOB_STATUS.failed }}>
        {statusText(props.job.status)}
      </td>
      <td class={styles.number}>{progressText(props.job)}</td>
      <td class={styles.number}>
        {seconds(durationMs(props.job, props.now) / MS_PER_SECOND, currentLanguage())}
        {SECONDS_UNIT}
      </td>
      <td class={styles.code}>
        <Show when={props.job.code}>
          {(code) => <span title={errorText(code() as ErrorCode)}>{code()}</span>}
        </Show>
      </td>
    </tr>
  );
}

/** The scans of the project that ran or run in another program: a console, its watch mode or an
 * agent (ADR 0120). The list is kept by the server for 24 hours; a scan that stopped reporting is
 * shown as ended without a sign of life. */
export function ExternalJobs(props: { project: number }) {
  const now = useNow();
  const shown = createMemo(() => sortJobs(jobsOf(props.project), sort(), now()));
  return (
    <FoldSection
      title={t(I18N_KEYS.SCAN_JOBS_TITLE)}
      hint={t(I18N_KEYS.SCAN_JOBS_HINT)}
      count={shown().length}
      wanted={shown().some(isRunning)}
    >
      <div class={styles.jobs}>
        <Show when={jobListFailed()}>
          <div class={styles.note} role="status">
            {t(I18N_KEYS.SCAN_HISTORY_FAILED)}
          </div>
        </Show>
        <Show
          when={shown().length > 0}
          fallback={<div class={styles.note}>{t(I18N_KEYS.SCAN_JOBS_EMPTY)}</div>}
        >
          <div class={styles.wrap}>
            <table
              class={styles.table}
              style={columns.style()}
              aria-label={t(I18N_KEYS.SCAN_JOBS_TABLE_LABEL)}
            >
              <ColumnWidths columns={columns} />
              <Heads />
              <tbody>
                <For each={shown()}>{(job) => <Row job={job} now={now()} />}</For>
              </tbody>
            </table>
          </div>
          <div class={styles.note}>{t(I18N_KEYS.SCAN_JOBS_NOTE)}</div>
        </Show>
      </div>
    </FoldSection>
  );
}
