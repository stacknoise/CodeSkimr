import { createMemo, createResource, For, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { sortedBy } from "../../shared/table/sort";
import { count, seconds } from "../projects/format";
import { projectsReadCount } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import {
  COMMAND_SCANS_LIST,
  MS_PER_SECOND,
  RECENT_COLUMNS,
  RECENT_TABLE_KEY,
  SECONDS_UNIT,
} from "./consts";
import { moment, snapshotNumber } from "./moment";
import { modeText, recentOrder, recentValue, sortRecentBy } from "./order";
import type { ScanEntry, ScanHistoryAnswer } from "./types";
import styles from "./Lists.module.css";

const columns = createTableColumns(
  RECENT_TABLE_KEY,
  RECENT_COLUMNS.map((column) => column.id),
);

/** A duration in milliseconds as "2,4 s", or a dash for a scan stored before it was kept. */
function took(ms: number | null): string {
  return ms === null
    ? t(I18N_KEYS.SCAN_UNAVAILABLE)
    : `${seconds(ms / MS_PER_SECOND, currentLanguage())}${SECONDS_UNIT}`;
}

/** The ids of the scans that wrote a snapshot: of the scans that share a snapshot the oldest one
 * wrote it and the others confirmed it (ADR 0093). The log never drops the writer. */
export function writers(scans: readonly ScanEntry[]): ReadonlySet<number> {
  const oldest = new Map<number, number>();
  for (const entry of scans) {
    oldest.set(entry.snapshot, Math.min(oldest.get(entry.snapshot) ?? entry.scan, entry.scan));
  }
  return new Set(oldest.values());
}

/** What a scan did: it made a new snapshot or confirmed the one it found. */
function resultText(scan: ScanEntry, wrote: ReadonlySet<number>): string {
  return t(
    wrote.has(scan.scan)
      ? I18N_KEYS.SCAN_RECENT_RESULT_NEW
      : I18N_KEYS.SCAN_RECENT_RESULT_CONFIRMED,
    { snapshot: snapshotNumber(scan.snapshot) },
  );
}

/** The cells of one scan. */
function Row(props: { scan: ScanEntry; wrote: ReadonlySet<number> }) {
  return (
    <tr>
      <td>{moment(props.scan.created)}</td>
      <td>{modeText(props.scan.mode)}</td>
      <td class={styles.number}>{took(props.scan.duration_ms)}</td>
      <td class={styles.number}>
        {props.scan.files_changed === null
          ? t(I18N_KEYS.SCAN_UNAVAILABLE)
          : count(props.scan.files_changed, currentLanguage())}
      </td>
      <td>{resultText(props.scan, props.wrote)}</td>
    </tr>
  );
}

/** The table of the last scans. */
function Table(props: { scans: readonly ScanEntry[] }) {
  const sorted = createMemo(() =>
    sortedBy(props.scans, recentOrder(), recentValue, currentLanguage()),
  );
  const wrote = createMemo(() => writers(props.scans));
  return (
    <div class={styles.wrap}>
      <table class={styles.table} style={columns.style()}>
        <ColumnWidths columns={columns} />
        <thead>
          <SortHeads
            columns={columns}
            heads={RECENT_COLUMNS}
            sort={recentOrder()}
            onSort={sortRecentBy}
            numberClass={styles.number}
          />
        </thead>
        <tbody>
          <For each={sorted()}>{(scan) => <Row scan={scan} wrote={wrote()} />}</For>
        </tbody>
      </table>
    </div>
  );
}

/** The last scans of the project, newest first: when, what kind, how long, how many files they
 * changed and what they did to the snapshots (ADR 0155, mock 70 a3). The list is read again when
 * the newest scan changes and whenever the list of projects was read, since a scan without
 * changes alters no value of the row. */
export function RecentScans(props: { row: ProjectRow }) {
  const source = createMemo(() => ({
    project: props.row.id,
    snapshot: props.row.scan?.snapshot ?? null,
    created: props.row.scan?.created ?? null,
    running: props.row.running,
    reads: projectsReadCount(),
  }));
  const [answer] = createResource(source, (input) =>
    runCommand<ScanHistoryAnswer>(COMMAND_SCANS_LIST, { project: input.project }),
  );
  return (
    <section class={styles.history} aria-label={t(I18N_KEYS.SCAN_RECENT_TITLE)}>
      <Show when={answer.error}>
        <div class={styles.note} role="status">
          {t(I18N_KEYS.SCAN_HISTORY_FAILED)}
        </div>
      </Show>
      <Show when={answer.error ? undefined : answer.latest}>
        {(list) => (
          <>
            <div class={styles.title}>
              <h3>{t(I18N_KEYS.SCAN_RECENT_TITLE)}</h3>
              <span class={styles.keep}>
                {t(I18N_KEYS.SCAN_RECENT_COUNT, { count: list().scans.length })}
              </span>
            </div>
            <Show
              when={list().scans.length > 0}
              fallback={<div class={styles.note}>{t(I18N_KEYS.SCAN_HISTORY_EMPTY)}</div>}
            >
              <Table scans={list().scans} />
            </Show>
          </>
        )}
      </Show>
    </section>
  );
}
