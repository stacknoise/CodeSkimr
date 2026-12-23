import { diffMarks, type Mark } from "../../shared/live/changes";
import { MARK } from "../../shared/live/consts";
import type { Row } from "./types";

/** Whether the figures a ranking shows for a symbol are the same. */
const sameFigures = (a: Row, b: Row): boolean =>
  a.certain === b.certain &&
  a.total === b.total &&
  a.complexity === b.complexity &&
  a.loc === b.loc &&
  a.efferent === b.efferent &&
  a.afferent === b.afferent &&
  a.assessment === b.assessment;

/** The marks of a ranking after a scan, by qualified name: rows that are new or whose figures
 * changed. A row that left the ranking is not marked: it is gone from the list, and the list is
 * cut at a limit, so leaving it says nothing about the symbol (ADR 0275). */
export function rowMarks(before: readonly Row[], after: readonly Row[]): Map<string, Mark> {
  const marks = diffMarks(before, after, (row) => row.qualified_name, sameFigures);
  for (const [key, mark] of marks) {
    if (mark === MARK.removed) {
      marks.delete(key);
    }
  }
  return marks;
}
