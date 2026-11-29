import { currentLanguage, t } from "../../shared/i18n/i18n";
import { sortedBy, type SortState } from "../../shared/table/sort";
import { REASON_TEXT, STATS_COLUMN } from "./consts";
import type { Row } from "./types";

/** The value of a row in a column: counts and sizes are numbers, the rest the texts the user reads;
 * a row without a figure comes last. */
function valueOf(row: Row, column: string): string | number | null {
  switch (column) {
    case STATS_COLUMN.file:
      return row.path;
    case STATS_COLUMN.usages:
      return row.certain;
    case STATS_COLUMN.assessment:
      return row.assessment;
    case STATS_COLUMN.reason:
      return row.reason === null ? null : t(REASON_TEXT[row.reason]);
    case STATS_COLUMN.complexity:
      return row.complexity;
    case STATS_COLUMN.lines:
      return row.loc;
    case STATS_COLUMN.efferent:
      return row.efferent;
    case STATS_COLUMN.afferent:
      return row.afferent;
    default:
      return row.name;
  }
}

/** The rows of a ranking in the order of the sort; without a sort in the order of the answer. */
export function sortedRows(rows: readonly Row[], sort: SortState | null): Row[] {
  return sortedBy(rows, sort, valueOf, currentLanguage());
}
