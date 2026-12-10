import { sortedWithTies, type SortState } from "../../shared/table/sort";
import { nameSortValue } from "../change/names";
import { REACH_COLUMN, STATE_ORDER } from "./consts";
import type { ReachRow } from "./types";

function valueOf(row: ReachRow, column: string): string | number | null {
  switch (column) {
    case REACH_COLUMN.symbol:
      return nameSortValue(row.qualified_name);
    case REACH_COLUMN.visibility:
      return row.visibility;
    case REACH_COLUMN.usages:
      return row.usages;
    case REACH_COLUMN.state:
      return STATE_ORDER[row.reach];
    default:
      return row.path;
  }
}

/** The rows in the order of the sort, equal ones by name; without a sort in the order of the
 * answer (the most used first). */
export function sortReachRows(
  rows: readonly ReachRow[],
  language: string,
  sort: SortState | null,
): ReachRow[] {
  return sortedWithTies(
    rows,
    sort,
    { valueOf, tie: (row) => row.qualified_name, keepOrder: true },
    language,
  );
}
