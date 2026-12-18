import { I18N_KEYS } from "../../shared/i18n/keys";
import { SORT_DIRECTION } from "../../shared/table/consts";
import type { SortState } from "../../shared/table/sort";

/** The kinds of symbol that have no text of their own: the review sends the files they consist of
 * (ADR 0257 point 3). */
export const UNIT_KINDS: readonly string[] = ["namespace", "module"];

/** What the server says of a file of a unit (`files[].status`). */
export const FILE_STATUS = {
  included: "included",
  generated: "generated",
  leftOut: "left_out",
} as const;

/** Why a file is left out (`files[].reason`): its name or its content looks sensitive. */
export const LEFT_OUT_REASON = { name: "name", content: "content" } as const;

/** The columns of the table of files. */
export const UNIT_COLUMN = { file: "file", lines: "lines", status: "status" } as const;
export const UNIT_HEADS = [
  { id: UNIT_COLUMN.file, label: I18N_KEYS.REVIEW_UNIT_COL_FILE, number: false },
  { id: UNIT_COLUMN.lines, label: I18N_KEYS.REVIEW_UNIT_COL_LINES, number: false },
  { id: UNIT_COLUMN.status, label: I18N_KEYS.REVIEW_UNIT_COL_STATUS, number: false },
] as const;
export const UNIT_COLUMNS: readonly string[] = [
  UNIT_COLUMN.file,
  UNIT_COLUMN.lines,
  UNIT_COLUMN.status,
];
/** The key under which the column widths of the table of files are kept. */
export const UNIT_TABLE_KEY = "review-unit-files";
/** The files are listed by path first. */
export const UNIT_SORT: SortState | null = {
  column: UNIT_COLUMN.file,
  direction: SORT_DIRECTION.ascending,
};

/** Percent, for the bar of the size. */
export const PERCENT = 100;
/** The bar does not grow past the full width. */
export const BAR_FULL = 100;
