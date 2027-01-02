import { PHASE, type Filter, FILTER, SOURCE_ALL } from "./consts";

/** One work as `work.list` answers it (crates/screens/src/work.rs). */
export interface WorkRow {
  id: number;
  kind: string;
  name: string;
  phase: string;
  created: number;
  updated: number;
  ended: number | null;
  /** How far the review is; `null` while there is none. */
  review: ReviewState | null;
  /** What stands out in the newest state; `null` while nothing was counted. */
  notable: NotableState | null;
  fork_approximate: boolean;
}

/** What stands out in a work (`NotableState` in crates/screens/src/work.rs). */
export interface NotableState {
  high: number;
  layer_breaks: number;
  changed_again: number;
}

/** How far the review of a work is (`ReviewState` in crates/screens/src/work.rs). */
export interface ReviewState {
  total: number;
  checked: number;
}

/** The answer of `work.list`. */
export interface WorkList {
  enabled: boolean;
  follow: boolean;
  stopped: boolean;
  works: WorkRow[];
}

/** Whether the work has ended: it is merged or dropped. */
export function isEnded(row: WorkRow): boolean {
  return row.phase === PHASE.done || row.phase === PHASE.dropped;
}

/** Whether the work waits for the person: it is in review and not everything is checked. */
export function isWaiting(row: WorkRow): boolean {
  return (
    row.phase === PHASE.review && (row.review === null || row.review.checked < row.review.total)
  );
}

/** Whether a filter tab lets a work through. */
function inTab(row: WorkRow, filter: Filter): boolean {
  switch (filter) {
    case FILTER.all:
      return true;
    case FILTER.waiting:
      return isWaiting(row);
    case FILTER.running:
      return !isEnded(row);
    default:
      return isEnded(row);
  }
}

/** The works a filter tab, a source and a search text let through; the text matches the name
 * without regard to case. */
export function visibleWorks(
  rows: readonly WorkRow[],
  filter: Filter,
  text: string,
  source: string = SOURCE_ALL,
): WorkRow[] {
  const needle = text.trim().toLowerCase();
  return rows.filter(
    (row) =>
      inTab(row, filter) &&
      (source === SOURCE_ALL || row.kind === source) &&
      row.name.toLowerCase().includes(needle),
  );
}

/** The kinds of source the works have, each once. */
export function sourcesOf(rows: readonly WorkRow[]): string[] {
  return [...new Set(rows.map((row) => row.kind))];
}

/** How many works each tab holds. */
export function countsOf(rows: readonly WorkRow[]): Record<Filter, number> {
  const ended = rows.filter(isEnded).length;
  return {
    [FILTER.all]: rows.length,
    [FILTER.waiting]: rows.filter(isWaiting).length,
    [FILTER.running]: rows.length - ended,
    [FILTER.ended]: ended,
  };
}
