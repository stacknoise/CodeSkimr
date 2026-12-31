import { PHASE, type Filter, FILTER } from "./consts";

/** One work as `work.list` answers it (crates/screens/src/work.rs). */
export interface WorkRow {
  id: number;
  kind: string;
  name: string;
  phase: string;
  created: number;
  updated: number;
  ended: number | null;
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

/** The works a filter tab and a search text let through; the text matches the name without regard
 * to case. */
export function visibleWorks(rows: readonly WorkRow[], filter: Filter, text: string): WorkRow[] {
  const needle = text.trim().toLowerCase();
  return rows.filter(
    (row) =>
      (filter === FILTER.all || isEnded(row) === (filter === FILTER.ended)) &&
      row.name.toLowerCase().includes(needle),
  );
}

/** How many works each tab holds. */
export function countsOf(rows: readonly WorkRow[]): Record<Filter, number> {
  const ended = rows.filter(isEnded).length;
  return {
    [FILTER.all]: rows.length,
    [FILTER.running]: rows.length - ended,
    [FILTER.ended]: ended,
  };
}
