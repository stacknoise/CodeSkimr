import { createSignal } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { SortState } from "../../shared/table/sort";
import { SCAN_MODE } from "../projects/consts";
import { HISTORY_COLUMN_ID } from "./consts";
import type { ScanEntry } from "./types";

const [historySort, setHistorySort] = createSignal<SortState | null>(null);

/** The words that name how a scan ran, in the language shown. */
export function modeText(mode: ScanEntry["mode"]): string {
  return t(
    mode === SCAN_MODE.incremental ? I18N_KEYS.SCAN_MODE_INCREMENTAL : I18N_KEYS.SCAN_MODE_FULL,
  );
}

/** How the list of the last scans is sorted, one state for the lists of all projects (the list of
 * a project opened later keeps it); `null` keeps the order of the answer, newest first. */
export const historyOrder = historySort;
/** Sorts the list of the last scans. */
export const sortHistoryBy = setHistorySort;

/** What a column of the list holds for a scan, as a value to sort by (the mode by the words
 * shown); a scan stored without the figure has none and stays last. */
export function historyValue(scan: ScanEntry, column: string): string | number | null {
  const values: Record<string, string | number | null> = {
    [HISTORY_COLUMN_ID.time]: scan.created,
    [HISTORY_COLUMN_ID.mode]: modeText(scan.mode),
    [HISTORY_COLUMN_ID.version]: scan.program_version,
    [HISTORY_COLUMN_ID.duration]: scan.duration_ms,
    [HISTORY_COLUMN_ID.files]: scan.files,
    [HISTORY_COLUMN_ID.changed]: scan.files_changed,
  };
  return values[column] ?? null;
}
