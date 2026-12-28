import {
  CHIP,
  DEFAULT_SORT,
  GIT_SORT_COLUMN,
  METHOD_KINDS,
  NUMBER_COLUMNS,
  PROPERTY_KINDS,
  PUBLIC,
  SORT_COLUMN,
  SORT_DIRECTION,
  SORT_SIGN,
  TREND_WEIGHT_STEP,
  type ChipId,
  type SortColumn,
  type SortDirection,
} from "./consts";
import { TEXT_COLLATION } from "../../shared/table/consts";
import { pressSort } from "../../shared/table/sort";
import type { ActivityById, MemberActivity } from "./memberHistory";
import type { MemberRow } from "./types";

/** How the member table is sorted. */
export interface MemberSort {
  column: SortColumn;
  direction: SortDirection;
}

/** How busy the symbol was lately: each month counts as often as its place from the oldest, so
 * a change this month weighs most. */
function recentActivity(activity: MemberActivity): number {
  return activity.months.reduce(
    (sum, changes, month) => sum + changes * (month + TREND_WEIGHT_STEP),
    0,
  );
}

/** The value of a row in a column of the Git history; `null` where the history says nothing. */
function gitValue(activity: MemberActivity | undefined, column: SortColumn): number | null {
  switch (column) {
    case GIT_SORT_COLUMN.changed:
      return activity?.last ?? null;
    case GIT_SORT_COLUMN.changes:
      return activity?.changes ?? null;
    default:
      return activity === undefined ? null : recentActivity(activity);
  }
}

/** The value of a row in a column, `null` where the row has none. */
function valueOf(
  row: MemberRow,
  column: SortColumn,
  activity: ActivityById | null,
): string | number | null {
  switch (column) {
    case GIT_SORT_COLUMN.changed:
    case GIT_SORT_COLUMN.changes:
    case GIT_SORT_COLUMN.trend:
      return gitValue(activity?.get(row.id), column);
    case GIT_SORT_COLUMN.author:
      return activity?.get(row.id)?.author?.author ?? null;
    case SORT_COLUMN.signature:
      return row.signature;
    case SORT_COLUMN.access:
      return row.visibility;
    case SORT_COLUMN.complexity:
      return row.complexity;
    case SORT_COLUMN.usages:
      return row.usages;
    case SORT_COLUMN.lines:
      return row.first_line;
    default:
      return row.name;
  }
}

function compare(a: string | number, b: string | number): number {
  return typeof a === "number" && typeof b === "number"
    ? a - b
    : String(a).localeCompare(String(b), undefined, TEXT_COLLATION);
}

/** The rows in the order of `sort`. A row without a value in the column comes last in either
 * direction; equal rows keep to the order of their names, then of their lines. */
export function sortMembers(
  rows: readonly MemberRow[],
  sort: MemberSort | null,
  activity: ActivityById | null = null,
): MemberRow[] {
  if (sort === null) {
    return [...rows].sort((a, b) => a.first_line - b.first_line || compare(a.name, b.name));
  }
  const sign = SORT_SIGN[sort.direction];
  return [...rows].sort((a, b) => {
    const left = valueOf(a, sort.column, activity);
    const right = valueOf(b, sort.column, activity);
    const byValue =
      left === null || right === null
        ? Number(left === null) - Number(right === null)
        : sign * compare(left, right);
    return byValue || compare(a.name, b.name) || a.first_line - b.first_line;
  });
}

/** The sort after a press on the head of `column`: another column starts with its natural
 * direction (numbers largest first); the same column turns around once and the next press
 * removes the sort (`null`, the rows keep to the order of the code). */
export function pressColumn(current: MemberSort | null, column: SortColumn): MemberSort | null {
  return pressSort(current, column, NUMBER_COLUMNS.includes(column)) as MemberSort | null;
}

export const INITIAL_SORT: MemberSort = { ...DEFAULT_SORT };

/** Whether the chip of the member table keeps a row. */
export function keeps(chip: ChipId, row: MemberRow): boolean {
  switch (chip) {
    case CHIP.properties:
      return PROPERTY_KINDS.includes(row.kind);
    case CHIP.methods:
      return METHOD_KINDS.includes(row.kind);
    case CHIP.public:
      return row.visibility === PUBLIC;
    default:
      return true;
  }
}

/** The sort that is left when the history is not there: a sort by a column of the history cannot
 * be shown without its columns, so the rows keep to the order of the code then. */
function sortWithout(sort: MemberSort | null, activity: ActivityById | null): MemberSort | null {
  const byHistory = Object.values<string>(GIT_SORT_COLUMN).includes(sort?.column ?? "");
  return byHistory && activity === null ? null : sort;
}

/** The rows of the member table: those the chip keeps, in the order of the sort (or of the code). */
export function tableRows(
  rows: readonly MemberRow[],
  chip: ChipId,
  sort: MemberSort | null,
  activity: ActivityById | null = null,
): MemberRow[] {
  return sortMembers(
    rows.filter((row) => keeps(chip, row)),
    sortWithout(sort, activity),
    activity,
  );
}
