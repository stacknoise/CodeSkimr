import { shownIds, type ColumnLayout } from "./layout";
import {
  CELL_TAGS,
  COLUMN_ATTRIBUTE,
  HEAD_ROW_SELECTOR,
  HIDDEN_ATTRIBUTE,
  HOME_ATTRIBUTE,
  ROW_SELECTORS,
} from "./consts";

const isCell = (node: Element): boolean => (CELL_TAGS as readonly string[]).includes(node.tagName);

/** The cells of a row that hold the columns, in the order they have now, or `null` for a row that
 * does not have one cell for every column (a row with a joined cell, a row that is still being
 * built) and is left alone. */
function columnCells(row: Element, count: number): HTMLElement[] | null {
  const cells = Array.from(row.children).filter(isCell) as HTMLElement[];
  const own = cells.slice(0, count);
  const joined = own.some((cell) => (cell as HTMLTableCellElement).colSpan > 1);
  return own.length < count || joined ? null : own;
}

/** The cells in the order the screen built them. The first time a row is seen its order is the one
 * of the screen, and each cell is marked with its place; later the marks give it back. */
function inHomeOrder(cells: HTMLElement[]): HTMLElement[] | null {
  const marked = cells.filter((cell) => cell.hasAttribute(HOME_ATTRIBUTE));
  if (marked.length === 0) {
    cells.forEach((cell, at) => cell.setAttribute(HOME_ATTRIBUTE, String(at)));
    return cells;
  }
  if (marked.length !== cells.length) {
    return null;
  }
  return [...cells].sort(
    (left, right) =>
      Number(left.getAttribute(HOME_ATTRIBUTE)) - Number(right.getAttribute(HOME_ATTRIBUTE)),
  );
}

/** Puts the cells in `wanted` order into the place the first of them had, leaving everything else
 * of the row (a column of buttons behind, markers of the framework) where it is. */
function arrange(row: Element, current: HTMLElement[], wanted: HTMLElement[]): void {
  if (wanted.every((cell, at) => cell === current[at])) {
    return;
  }
  const last = current.reduce((latest, cell) =>
    latest.compareDocumentPosition(cell) & Node.DOCUMENT_POSITION_FOLLOWING ? cell : latest,
  );
  const anchor = last.nextSibling;
  wanted.forEach((cell) => row.insertBefore(cell, anchor));
}

/** Whether the head row of the table has the columns `ids` in this order, which is what the rest
 * relies on. A table whose cells do not follow its ids (a screen that builds its head differently)
 * is left as it is. */
function headFollows(table: HTMLElement, ids: readonly string[]): boolean {
  const row = table.querySelector(HEAD_ROW_SELECTOR);
  const cells = row === null ? null : columnCells(row, ids.length);
  const home = cells === null ? null : inHomeOrder(cells);
  return home !== null && home.every((cell, at) => cell.getAttribute(COLUMN_ATTRIBUTE) === ids[at]);
}

/** Shows the columns of a table as the layout says: hides the cells of the columns that are not
 * shown and puts the others in the order of the layout. A cell is found by its place among the
 * first cells of its row, so any table that is built column by column works without knowing
 * about it. Running it again changes nothing. Gives back whether the table could be treated so. */
export function applyLayout(
  table: HTMLElement,
  ids: readonly string[],
  layout: ColumnLayout,
): boolean {
  if (!headFollows(table, ids)) {
    return false;
  }
  const shown = new Set(shownIds(layout));
  table.querySelectorAll(ROW_SELECTORS).forEach((row) => {
    const current = columnCells(row, ids.length);
    const home = current === null ? null : inHomeOrder(current);
    if (current === null || home === null) {
      return;
    }
    const byId = new Map(ids.map((id, at) => [id, home[at]] as const));
    const wanted = layout.order.flatMap((id) => byId.get(id) ?? []);
    arrange(row, current, wanted);
    byId.forEach((cell, id) => cell?.toggleAttribute(HIDDEN_ATTRIBUTE, !shown.has(id)));
  });
  return true;
}

/** Calls `run` (once, after the changes of the moment) whenever rows or cells of the table come or
 * go; returns the function that stops it. */
export function watchTable(table: HTMLElement, run: () => void): () => void {
  let queued = false;
  const observer = new MutationObserver(() => {
    if (!queued) {
      queued = true;
      queueMicrotask(() => {
        queued = false;
        run();
      });
    }
  });
  observer.observe(table, { childList: true, subtree: true });
  return () => observer.disconnect();
}
