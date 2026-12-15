import { splitName } from "../change/names";
import { compareValues, type SortState } from "../../shared/table/sort";
import { CONSTANT_COLUMN, KEY_COLUMN, MATCH_COLUMN } from "./consts";
import type { ConstantHit, KeyHit, MatchHit } from "./types";

/** Sorts `rows` by a column; without a sort, or for two equal values, the order of the server
 * stays (the sort of the browser is stable). */
function sorted<Row>(
  rows: readonly Row[],
  language: string,
  sort: SortState | null,
  value: (row: Row, column: string) => string | number,
): Row[] {
  if (sort === null) {
    return [...rows];
  }
  return [...rows].sort((a, b) =>
    compareValues(value(a, sort.column), value(b, sort.column), sort.direction, language),
  );
}

/** The constants in the order of a column. */
export function sortConstants(
  rows: readonly ConstantHit[],
  language: string,
  sort: SortState | null,
): ConstantHit[] {
  return sorted(rows, language, sort, (row, column) => {
    if (column === CONSTANT_COLUMN.path) return row.path;
    if (column === CONSTANT_COLUMN.owner) return splitName(row.qualified_name).owner;
    return column === CONSTANT_COLUMN.signature
      ? (row.signature ?? "")
      : splitName(row.qualified_name).short;
  });
}

/** The keys in the order of a column. */
export function sortKeys(
  rows: readonly KeyHit[],
  language: string,
  sort: SortState | null,
): KeyHit[] {
  return sorted(rows, language, sort, (row, column) => {
    if (column === KEY_COLUMN.kind) return row.kind;
    return column === KEY_COLUMN.place ? row.path : row.name;
  });
}

/** The similar functions in the order of a column. */
export function sortMatches(
  rows: readonly MatchHit[],
  language: string,
  sort: SortState | null,
): MatchHit[] {
  return sorted(rows, language, sort, (row, column) => {
    switch (column) {
      case MATCH_COLUMN.similarity:
        return row.similarity_percent;
      case MATCH_COLUMN.path:
        return row.path;
      case MATCH_COLUMN.owner:
        return splitName(row.qualified_name).owner;
      case MATCH_COLUMN.lines:
        return row.end_line - row.line;
      default:
        return splitName(row.qualified_name).short;
    }
  });
}
