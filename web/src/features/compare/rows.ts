import { segments, type Segment } from "../explorer/segments";
import { ROW, ROW_SELECTOR } from "./consts";
import type { CompareAnswer, CompareRow, CompareSide } from "./types";

/** A run of rows that differ, between rows that are equal. */
export interface Group {
  /** Index of the first row. */
  start: number;
  /** Number of rows. */
  length: number;
  /** The kind of the first row, which colours the mark in the overview. */
  kind: CompareRow["kind"];
}

/** The runs of rows that are not equal, in the order of the rows. */
export function groupsOf(rows: readonly CompareRow[]): Group[] {
  const groups: Group[] = [];
  rows.forEach((row, index) => {
    if (row.kind === ROW.equal) {
      return;
    }
    const last = groups[groups.length - 1];
    if (last !== undefined && last.start + last.length === index) {
      last.length += 1;
    } else {
      groups.push({ start: index, length: 1, kind: row.kind });
    }
  });
  return groups;
}

/** The pieces of every line of a side, coloured by its tokens; a line is one list of pieces. */
export function linePieces(side: CompareSide): Segment[][] {
  return side.lines.map((line, index) =>
    segments(
      [line],
      [],
      side.tokens.filter((token) => token.line === index).map((token) => ({ ...token, line: 0 })),
    ),
  );
}

/** The rows to lay out: the rows of the answer, or, for a side too long to compare line by line,
 * the lines of both sides one below the other without a mark. */
export function viewRows(answer: CompareAnswer): CompareRow[] {
  if (!answer.rows_skipped) {
    return answer.rows;
  }
  const count = Math.max(answer.left.lines.length, answer.right.lines.length);
  return Array.from({ length: count }, (_, index) => ({
    kind: ROW.equal,
    left: index < answer.left.lines.length ? index : null,
    right: index < answer.right.lines.length ? index : null,
  }));
}

/** The number of the line of a side that a row shows, `null` for a row without a line there. */
export function lineNumber(side: CompareSide, index: number | null): number | null {
  return index === null ? null : side.first_line + index;
}

/** The group that a step from `current` leads to; the groups wrap around. `null` for no groups.
 * Without a current group the first step goes to the first group, a step back to the last. */
export function stepGroup(count: number, current: number | null, back: boolean): number | null {
  if (count === 0) {
    return null;
  }
  if (current === null) {
    return back ? count - 1 : 0;
  }
  return back ? (current + count - 1) % count : (current + 1) % count;
}

/** The selector of the element of the row with this number. */
export function rowSelector(index: number): string {
  return ROW_SELECTOR.start + String(index) + ROW_SELECTOR.end;
}
