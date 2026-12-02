import {
  SORT_ADDRESS_SEPARATOR,
  SORT_DIRECTION,
  SORT_SIGN,
  TEXT_COLLATION,
  type SortDirection,
} from "./consts";

/** How a table is sorted: by the column with this id, in this direction. */
export interface SortState {
  column: string;
  direction: SortDirection;
}

function opposite(direction: SortDirection): SortDirection {
  return direction === SORT_DIRECTION.ascending
    ? SORT_DIRECTION.descending
    : SORT_DIRECTION.ascending;
}

/** The sort after a press on a column head: another column starts with its natural direction
 * (texts from A, numbers largest first); the same column turns around once and the next press
 * removes the sort (`null`, the table keeps its own order). */
export function pressSort(
  current: SortState | null,
  column: string,
  numeric: boolean,
): SortState | null {
  const first = numeric ? SORT_DIRECTION.descending : SORT_DIRECTION.ascending;
  if (current?.column !== column) {
    return { column, direction: first };
  }
  return current.direction === first ? { column, direction: opposite(first) } : null;
}

/** Compares two values of a column: numbers by size, texts the way the language sorts them. A
 * missing value (`null`) comes last in either direction. */
export function compareValues(
  a: string | number | null,
  b: string | number | null,
  direction: SortDirection,
  language: string,
): number {
  if (a === null || b === null) {
    return Number(a === null) - Number(b === null);
  }
  const order =
    typeof a === "number" && typeof b === "number"
      ? a - b
      : String(a).localeCompare(String(b), language, TEXT_COLLATION);
  return order * SORT_SIGN[direction];
}

/** Sorts rows by the value of the column of the sort; rows that are equal, and all rows without a
 * sort, keep the order they have. */
export function sortedBy<Row>(
  rows: readonly Row[],
  sort: SortState | null,
  valueOf: (row: Row, column: string) => string | number | null,
  language: string,
): Row[] {
  if (sort === null) {
    return [...rows];
  }
  return [...rows].sort((a, b) =>
    compareValues(valueOf(a, sort.column), valueOf(b, sort.column), sort.direction, language),
  );
}

/** How `sortedWithTies` reads a row. */
export interface TieSort<Row> {
  /** The value of a row in a column of the sort. */
  valueOf: (row: Row, column: string) => string | number | null;
  /** The text that decides between rows that are equal in the column. */
  tie: (row: Row) => string;
  /** Without a sort the rows keep their order (the order the server sends them in); by default
   * they go by `tie`. */
  keepOrder?: boolean;
}

/** Sorts rows by the value of the column of the sort, rows that are equal by their `tie` text.
 * Without a sort the rows go by `tie`, or keep their order for `keepOrder`. */
export function sortedWithTies<Row>(
  rows: readonly Row[],
  sort: SortState | null,
  by: TieSort<Row>,
  language: string,
): Row[] {
  const byTie = (a: Row, b: Row) =>
    compareValues(by.tie(a), by.tie(b), SORT_DIRECTION.ascending, language);
  if (sort === null) {
    return by.keepOrder === true ? [...rows] : [...rows].sort(byTie);
  }
  return [...rows].sort(
    (a, b) =>
      compareValues(
        by.valueOf(a, sort.column),
        by.valueOf(b, sort.column),
        sort.direction,
        language,
      ) || byTie(a, b),
  );
}

/** The sort as the address writes it, `null` for no sort. */
export function sortText(sort: SortState | null): string | null {
  return sort === null ? null : `${sort.column}${SORT_ADDRESS_SEPARATOR}${sort.direction}`;
}

/** The sort of an address text; anything that is not a sort of a known direction is no sort. */
export function sortOf(text: string | null): SortState | null {
  const at = text?.lastIndexOf(SORT_ADDRESS_SEPARATOR);
  if (text === null || at === undefined || at <= 0) {
    return null;
  }
  const direction = text.slice(at + 1);
  const known = Object.values(SORT_DIRECTION).find((each) => each === direction);
  return known === undefined
    ? null
    : { column: text.slice(0, at), direction: known as SortDirection };
}
