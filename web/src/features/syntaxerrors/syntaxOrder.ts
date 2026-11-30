import { SORT_DIRECTION } from "../../shared/table/consts";
import { compareValues, type SortState } from "../../shared/table/sort";
import { languageName } from "../projects/format";
import { nameSortValue } from "../change/names";
import { SYNTAX_COLUMN } from "../scan/consts";
import type { SyntaxErrorFile } from "../scan/types";
import { problemText } from "./problemText";

/** The value of a file in a column: lines are numbers, the rest texts; a file without a symbol has
 * no value in the column "Symbol" and comes last. */
function valueOf(file: SyntaxErrorFile, column: string): string | number | null {
  switch (column) {
    case SYNTAX_COLUMN.language:
      return languageName(file.language);
    case SYNTAX_COLUMN.lines:
      return file.loc;
    case SYNTAX_COLUMN.line:
      return file.problems[0]?.line ?? null;
    case SYNTAX_COLUMN.problem:
      return file.problems[0] === undefined ? null : problemText(file.problems[0]);
    case SYNTAX_COLUMN.code:
      return file.problems[0]?.snippet ?? null;
    case SYNTAX_COLUMN.symbol:
      return file.symbol === null ? null : nameSortValue(file.symbol.name);
    default:
      return file.path;
  }
}

/** The files in the order of the sort, equal ones by path; without a sort by path. */
export function sortSyntaxFiles(
  files: readonly SyntaxErrorFile[],
  language: string,
  sort: SortState | null,
): SyntaxErrorFile[] {
  const byPath = (a: SyntaxErrorFile, b: SyntaxErrorFile) =>
    compareValues(a.path, b.path, SORT_DIRECTION.ascending, language);
  if (sort === null) {
    return [...files].sort(byPath);
  }
  return [...files].sort(
    (a, b) =>
      compareValues(valueOf(a, sort.column), valueOf(b, sort.column), sort.direction, language) ||
      byPath(a, b),
  );
}
