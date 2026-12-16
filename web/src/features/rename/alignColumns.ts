import { watchTable } from "../../shared/table/layoutDom";
import {
  RENAME_HEAD_CELLS,
  RENAME_MEASURE_WIDTH,
  RENAME_PIXEL,
  RENAME_TABLE_SELECTOR,
} from "./consts";

/** The head cells of the first head row of every list in the box. */
function headRows(box: HTMLElement): HTMLElement[][] {
  return Array.from(box.querySelectorAll(RENAME_TABLE_SELECTOR)).map((table) =>
    Array.from(table.querySelectorAll<HTMLElement>(RENAME_HEAD_CELLS)),
  );
}

/** The width every list needs for each of its columns when it takes only what its content needs. */
function naturalWidths(box: HTMLElement): number[][] {
  return Array.from(box.querySelectorAll(RENAME_TABLE_SELECTOR)).map((table) => {
    const before = table.style.width;
    table.style.width = RENAME_MEASURE_WIDTH;
    const widths = Array.from(table.querySelectorAll<HTMLElement>(RENAME_HEAD_CELLS)).map(
      (cell) => cell.offsetWidth,
    );
    table.style.width = before;
    return widths;
  });
}

/** Gives the columns of all lists in the box the widest natural width any of them has, so that the
 * columns stand below each other. Only the minimum widths of the head cells change; a width the
 * user has fixed is not touched (the lists share it). */
export function alignColumns(box: HTMLElement): void {
  const heads = headRows(box);
  heads.forEach((cells) => cells.forEach((cell) => (cell.style.minWidth = "")));
  const widths = naturalWidths(box);
  const count = Math.max(0, ...widths.map((row) => row.length));
  for (let column = 0; column < count; column += 1) {
    const widest = Math.max(0, ...widths.map((row) => row[column] ?? 0));
    heads.forEach((cells) => {
      if (cells[column] !== undefined && widest > 0) {
        (cells[column] as HTMLElement).style.minWidth = `${widest}${RENAME_PIXEL}`;
      }
    });
  }
}

/** Keeps the columns of the lists in the box aligned while rows come and go; returns the function
 * that stops it. */
export function keepColumnsAligned(box: HTMLElement): () => void {
  alignColumns(box);
  return watchTable(box, () => alignColumns(box));
}
