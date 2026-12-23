import { MARK, MAX_DIFF_CELLS } from "./consts";
import type { Mark } from "./changes";

/** What a scan did to the lines of a piece of code (ADR 0275). */
export interface LineChanges {
  /** The marks of the lines of the new text, by index counted from 0: new or changed. */
  lines: Map<number, Mark>;
  /** The places where lines were removed, as the index of the new line before which they stood. */
  removedBefore: number[];
}

/** The table of the longest common run of lines, filled from the end: one flat list, `width`
 * cells to a row, so that no cell can be missing. */
class Table {
  private readonly cells: number[];
  constructor(
    readonly rows: number,
    readonly width: number,
  ) {
    this.cells = new Array<number>(rows * width).fill(0);
  }
  get(i: number, j: number): number {
    return this.cells[i * this.width + j] ?? 0;
  }
  set(i: number, j: number, value: number): void {
    this.cells[i * this.width + j] = value;
  }
}

function commonLengths(before: readonly string[], after: readonly string[]): Table {
  const table = new Table(before.length + 1, after.length + 1);
  for (let i = before.length - 1; i >= 0; i -= 1) {
    for (let j = after.length - 1; j >= 0; j -= 1) {
      table.set(
        i,
        j,
        before[i] === after[j]
          ? table.get(i + 1, j + 1) + 1
          : Math.max(table.get(i + 1, j), table.get(i, j + 1)),
      );
    }
  }
  return table;
}

/** Closes a run between two common lines: as many changed lines as there are removed and added
 * ones side by side, the rest of the added ones new, the rest of the removed ones a removal. */
function closeRun(changes: LineChanges, start: number, removed: number, added: number): void {
  const paired = Math.min(removed, added);
  for (let k = 0; k < added; k += 1) {
    changes.lines.set(start + k, k < paired ? MARK.changed : MARK.new);
  }
  if (removed > added) {
    changes.removedBefore.push(start + added);
  }
}

/** Compares two readings of the same code line by line. `null` if the texts are too large for the
 * table, so that the caller marks nothing rather than something wrong. */
export function diffLines(before: readonly string[], after: readonly string[]): LineChanges | null {
  if ((before.length + 1) * (after.length + 1) > MAX_DIFF_CELLS) {
    return null;
  }
  const table = commonLengths(before, after);
  const changes: LineChanges = { lines: new Map(), removedBefore: [] };
  let i = 0;
  let j = 0;
  let runStart = 0;
  let removed = 0;
  let added = 0;
  const close = () => {
    closeRun(changes, runStart, removed, added);
    removed = 0;
    added = 0;
  };
  while (i < before.length || j < after.length) {
    if (i < before.length && j < after.length && before[i] === after[j]) {
      close();
      i += 1;
      j += 1;
      runStart = j;
    } else if (
      j < after.length &&
      (i === before.length || table.get(i, j + 1) >= table.get(i + 1, j))
    ) {
      added += 1;
      j += 1;
    } else {
      removed += 1;
      i += 1;
    }
  }
  close();
  return changes;
}
