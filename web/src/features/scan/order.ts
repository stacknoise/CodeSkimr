import { createSignal } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { SortState } from "../../shared/table/sort";
import { SCAN_MODE } from "../projects/consts";
import { RECENT_COLUMN_ID, RELEASE_COLUMN_ID, SNAPSHOT_COLUMN_ID } from "./consts";
import { originText } from "./jobsView";
import type { ReleaseEntry, ScanEntry, SnapshotEntry } from "./types";

const [recentSort, setRecentSort] = createSignal<SortState | null>(null);
const [snapshotSort, setSnapshotSort] = createSignal<SortState | null>(null);
const [releaseSort, setReleaseSort] = createSignal<SortState | null>(null);

/** The words that name how a scan ran, in the language shown. */
export function modeText(mode: ScanEntry["mode"]): string {
  return t(
    mode === SCAN_MODE.incremental ? I18N_KEYS.SCAN_MODE_INCREMENTAL : I18N_KEYS.SCAN_MODE_FULL,
  );
}

/** How the list of the last scans is sorted, one state for the lists of all projects (the list of
 * a project opened later keeps it); `null` keeps the order of the answer, newest first. */
export const recentOrder = recentSort;
/** Sorts the list of the last scans. */
export const sortRecentBy = setRecentSort;
/** How the list of the stored snapshots is sorted; `null` keeps the order of the answer. */
export const snapshotOrder = snapshotSort;
/** Sorts the list of the stored snapshots. */
export const sortSnapshotsBy = setSnapshotSort;

/** What a column of the list of scans holds for a scan, as a value to sort by (the mode by the
 * words shown); a scan stored without the figure has none and stays last.  The result is sorted by the id of its snapshot. */
export function recentValue(scan: ScanEntry, column: string): string | number | null {
  const values: Record<string, string | number | null> = {
    [RECENT_COLUMN_ID.time]: scan.created,
    [RECENT_COLUMN_ID.mode]: modeText(scan.mode),
    [RECENT_COLUMN_ID.duration]: scan.duration_ms,
    [RECENT_COLUMN_ID.changed]: scan.files_changed,
    [RECENT_COLUMN_ID.result]: scan.snapshot,
    [RECENT_COLUMN_ID.version]: scan.program_version,
    [RECENT_COLUMN_ID.origin]: scan.origin === null ? null : originText(scan.origin),
  };
  return values[column] ?? null;
}

/** What a column of the list of snapshots holds for a snapshot, as a value to sort by. */
export function snapshotValue(entry: SnapshotEntry, column: string): string | number | null {
  const values: Record<string, string | number | null> = {
    [SNAPSHOT_COLUMN_ID.time]: entry.created,
    [SNAPSHOT_COLUMN_ID.branch]: entry.branch,
    [SNAPSHOT_COLUMN_ID.commit]: entry.commit,
    [SNAPSHOT_COLUMN_ID.tag]: entry.tag,
    [SNAPSHOT_COLUMN_ID.changed]: entry.files_changed,
    [SNAPSHOT_COLUMN_ID.files]: entry.files,
    [SNAPSHOT_COLUMN_ID.symbols]: entry.symbols,
    [SNAPSHOT_COLUMN_ID.scans]: entry.scans.length,
  };
  return values[column] ?? null;
}

/** How the list of the releases is sorted; `null` keeps the order of the answer, newest first. */
export const releaseSortOrder = releaseSort;
/** Sorts the list of the releases. */
export const sortReleasesBy = setReleaseSort;

/** What a column of the list of releases holds for a release, as a value to sort by. */
export function releaseValue(entry: ReleaseEntry, column: string): string | number | null {
  const values: Record<string, string | number | null> = {
    [RELEASE_COLUMN_ID.name]: entry.name,
    [RELEASE_COLUMN_ID.created]: entry.created,
    [RELEASE_COLUMN_ID.origin]: entry.commit,
    [RELEASE_COLUMN_ID.scope]: entry.symbols,
  };
  return values[column] ?? null;
}
