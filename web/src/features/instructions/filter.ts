import { compareValues, type SortState } from "../../shared/table/sort";
import { ALL, COLUMN } from "./consts";
import type { Instruction, InstructionFilter } from "./types";

/** Whether an instruction passes the filter: every given part must match; the search looks for a
 * text in the title, the name of the scope and the author, ignoring case. The text of the
 * instruction is not in the list, so the search does not reach it. */
export function passes(row: Instruction, filter: InstructionFilter): boolean {
  const wanted = filter.search.trim().toLowerCase();
  return (
    (filter.scope === ALL || row.scope.kind === filter.scope) &&
    (filter.status === ALL || row.status === filter.status) &&
    (filter.origin === ALL || row.origin === filter.origin) &&
    (wanted === "" ||
      [row.title, row.scope.name, row.author_name].some((text) =>
        text.toLowerCase().includes(wanted),
      ))
  );
}

/** The value of an instruction in a column. */
function valueOf(row: Instruction, column: string): string | number | null {
  switch (column) {
    case COLUMN.title:
      return row.title;
    case COLUMN.scope:
      return `${row.scope.kind} ${row.scope.name}`;
    case COLUMN.author:
      return row.author_name;
    case COLUMN.status:
      return row.status;
    default:
      return row.updated;
  }
}

/** The instructions in the order of a column; without a sort they keep the order they have. */
export function sortInstructions(
  rows: readonly Instruction[],
  language: string,
  sort: SortState | null,
): Instruction[] {
  if (sort === null) {
    return [...rows];
  }
  return [...rows].sort((a, b) =>
    compareValues(valueOf(a, sort.column), valueOf(b, sort.column), sort.direction, language),
  );
}
