import { createPaneSize } from "../../shared/layout/paneSize";
import { onExportPage } from "../../shared/ui/exportPage";
import { createColumnLayout } from "../../shared/table/columns";
import { LAYOUT_STORAGE_SUFFIX, TABLE_STORAGE_PREFIX } from "../../shared/table/consts";
import { shownIds } from "../../shared/table/layout";
import {
  COLUMN_JOIN,
  HIT_COLUMN_ID,
  HIT_COLUMN_KEY,
  HIT_COLUMNS,
  HIT_COLUMNS_NAME,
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

/** The ids of the columns of the hit list, in their first order. */
const HIT_COLUMN_IDS = HIT_COLUMNS.map((column) => column.id);

/** Which columns of the hit list are shown and in which order, kept in the browser (mock 104). */
export const hitLayout = createColumnLayout(
  TABLE_STORAGE_PREFIX + HIT_COLUMNS_NAME + LAYOUT_STORAGE_SUFFIX,
  HIT_COLUMN_IDS,
);

/** The columns that the page shows, in the order the user chose: the hidden ones are left out, and
 * an export holds no code lines, so it has no column for them. */
export function shownColumns(): readonly (typeof HIT_COLUMNS)[number][] {
  return shownIds(hitLayout.layout()).flatMap((id) =>
    HIT_COLUMNS.filter(
      (column) => column.id === id && (!onExportPage() || column.id !== HIT_COLUMN_ID.code),
    ),
  );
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
