import { SORT_DIRECTION } from "../../shared/table/consts";
import { compareValues, type SortState } from "../../shared/table/sort";
import { DB_SIZES_COLUMN } from "./consts";
import type { DatabaseSpace } from "./types";

/** The value of a table or index in a column. The share is the size over the whole, so it sorts
 * like the size. */
function valueOf(space: DatabaseSpace, column: string): string | number {
  switch (column) {
    case DB_SIZES_COLUMN.kind:
      return space.kind;
    case DB_SIZES_COLUMN.size:
    case DB_SIZES_COLUMN.share:
      return space.bytes;
    case DB_SIZES_COLUMN.unused:
      return space.unused_bytes;
    case DB_SIZES_COLUMN.cells:
      return space.cells;
    default:
      return space.name;
  }
}

/** The tables and indexes in the order of the sort, equal ones by name; without a sort the one with
 * the most bytes first, the order the server sends them in. */
export function sortSpaces(
  spaces: readonly DatabaseSpace[],
  language: string,
  sort: SortState | null,
): DatabaseSpace[] {
  const byName = (a: DatabaseSpace, b: DatabaseSpace) =>
    compareValues(a.name, b.name, SORT_DIRECTION.ascending, language);
  if (sort === null) {
    return [...spaces];
  }
  return [...spaces].sort(
    (a, b) =>
      compareValues(valueOf(a, sort.column), valueOf(b, sort.column), sort.direction, language) ||
      byName(a, b),
  );
}
