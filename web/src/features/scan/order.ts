import { createSignal } from "solid-js";
import type { SortState } from "../../shared/table/sort";
import { HISTORY_COLUMN_ID } from "./consts";
import type { ScanEntry } from "./types";

const [historySort, setHistorySort] = createSignal<SortState | null>(null);

/** How the list of the last scans is sorted; `null` keeps the order of the answer, newest first. */
export const historyOrder = historySort;
/** Sorts the list of the last scans. */
export const sortHistoryBy = setHistorySort;

/** What a column of the list holds for a scan, as a value to sort by; a scan stored without the
 * figure has none and stays last. */
export function historyValue(scan: ScanEntry, column: string): string | number | null {
  const values: Record<string, string | number | null> = {
    [HISTORY_COLUMN_ID.time]: scan.created,
    [HISTORY_COLUMN_ID.mode]: scan.mode,
    [HISTORY_COLUMN_ID.duration]: scan.duration_ms,
    [HISTORY_COLUMN_ID.files]: scan.files,
    [HISTORY_COLUMN_ID.changed]: scan.files_changed,
  };
  return values[column] ?? null;
}
