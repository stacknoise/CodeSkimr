import { createPaneSize } from "../../shared/layout/paneSize";
import { onExportPage } from "../../shared/ui/exportPage";
import {
  COLUMN_JOIN,
  HIT_COLUMN_ID,
  HIT_COLUMN_KEY,
  HIT_COLUMNS,
  LEFTOVER_COLUMN_WIDTH,
  PIXEL_UNIT,
} from "./consts";

/** The widths of the columns of the hit list by column id. */
export const columnWidths = Object.fromEntries(
  HIT_COLUMNS.map((column) => [
    column.id,
    createPaneSize(HIT_COLUMN_KEY + column.id, column.bounds),
  ]),
);

/** The columns that the page shows: an export holds no code lines, so it has no column for them. */
export function shownColumns(): readonly (typeof HIT_COLUMNS)[number][] {
  return HIT_COLUMNS.filter((column) => !onExportPage() || column.id !== HIT_COLUMN_ID.code);
}

/** Takes every column back to its first width. */
export function resetColumnWidths(): void {
  Object.values(columnWidths).forEach((width) => width.reset());
}

/** The `grid-template-columns` of the head and of every row of the list: a width for every column and
 * a last track that takes what is left, so that the last column can be widened too. */
export function gridColumns(): string {
  return [
    ...shownColumns().map((column) => `${columnWidths[column.id]?.size() ?? 0}${PIXEL_UNIT}`),
    LEFTOVER_COLUMN_WIDTH,
  ].join(COLUMN_JOIN);
}
