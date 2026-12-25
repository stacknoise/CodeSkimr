import { createMemo, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { sortedBy } from "../../shared/table/sort";
import { count, duration } from "../projects/format";
import type { ProjectRow } from "../projects/types";
import { COMMAND_SCANS_LIST, RECENT_COLUMNS, RECENT_TABLE_KEY } from "./consts";
import { originText } from "./jobsView";
import { ListSection, type ListTexts } from "./ListSection";
import { createProjectList } from "./listSource";
import { moment, snapshotNumber } from "./moment";
import { modeText, recentOrder, recentValue, sortRecentBy } from "./order";
import type { ScanEntry, ScanHistoryAnswer } from "./types";
import styles from "./Lists.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(
  RECENT_TABLE_KEY,
  RECENT_COLUMNS.map((column) => column.id),
);

/** A duration in milliseconds as "2,4 s", or a dash for a scan stored before it was kept. */
function took(ms: number | null): string {
  return ms === null ? t(I18N_KEYS.SCAN_UNAVAILABLE) : duration(ms, currentLanguage());
}

/** What a scan did: it made a new snapshot or confirmed the one it found. */
function resultText(scan: ScanEntry): string {
  return t(scan.wrote ? I18N_KEYS.SCAN_RECENT_RESULT_NEW : I18N_KEYS.SCAN_RECENT_RESULT_CONFIRMED, {
    snapshot: snapshotNumber(scan.snapshot),
  });
}

/** The cells of one scan. */
function Row(props: { scan: ScanEntry }) {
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
      <td>{resultText(props.scan)}</td>
      <td>{props.scan.program_version ?? t(I18N_KEYS.SCAN_UNAVAILABLE)}</td>
      <td>
        {props.scan.origin === null ? t(I18N_KEYS.SCAN_UNAVAILABLE) : originText(props.scan.origin)}
      </td>
    </tr>
  );
}

/** The table of the last scans. */
function Table(props: { scans: readonly ScanEntry[] }) {
  bindSortToAddress(RECENT_TABLE_KEY, recentOrder, sortRecentBy);
  const sorted = createMemo(() =>
    sortedBy(props.scans, recentOrder(), recentValue, currentLanguage()),
  );
  return (
    <div class={`${styles.wrap} ${styles.scroll}`}>
      <table class={styles.table} {...columns.attrs()}>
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
          <For each={sorted()}>{(scan) => <Row scan={scan} />}</For>
        </tbody>
      </table>
    </div>
  );
}

const RECENT_TEXTS: ListTexts = {
  title: I18N_KEYS.SCAN_RECENT_TITLE,
  count: I18N_KEYS.SCAN_RECENT_COUNT,
  failed: I18N_KEYS.SCAN_HISTORY_FAILED,
  empty: I18N_KEYS.SCAN_HISTORY_EMPTY,
};

/** The last scans of the project, newest first: when, what kind, how long, how many files they
 * changed and what they did to the snapshots (ADR 0155, mock 70 a3). The list is read again when
 * the newest scan changes and whenever the list of projects was read, since a scan without
 * changes alters no value of the row. */
export function RecentScans(props: { row: ProjectRow }) {
  const answer = createProjectList<ScanHistoryAnswer>(() => props.row, COMMAND_SCANS_LIST);
  return (
    <ListSection answer={answer} texts={RECENT_TEXTS} entries={(list) => list.scans.length}>
      {(list) => <Table scans={list().scans} />}
    </ListSection>
  );
}
