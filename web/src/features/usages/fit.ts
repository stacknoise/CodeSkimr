import { FIT_SLACK_PX, HIT_LIST_ATTRIBUTE, HIT_ROW_ATTRIBUTE } from "./consts";

/** The width that shows the longest cell of the column at `index` whole, measured on the rows of the
 * list that `grip` belongs to; `undefined` if there is no row to measure (issue #1363). */
export function widestCell(grip: Element, index: number): number | undefined {
  const rows = grip.closest(`[${HIT_LIST_ATTRIBUTE}]`)?.querySelectorAll(`[${HIT_ROW_ATTRIBUTE}]`);
  const widths = Array.from(rows ?? [], (row) => row.children.item(index)?.scrollWidth ?? 0);
  return widths.length === 0
    ? undefined
    : widths.reduce((most, width) => Math.max(most, width), 0) + FIT_SLACK_PX;
}
