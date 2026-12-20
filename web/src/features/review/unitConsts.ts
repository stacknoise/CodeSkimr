import { I18N_KEYS } from "../../shared/i18n/keys";
import { SORT_DIRECTION } from "../../shared/table/consts";
import type { SortState } from "../../shared/table/sort";

/** What the server says of a file of a unit (`files[].status`). */
export const FILE_STATUS = {
  included: "included",
  generated: "generated",
  leftOut: "left_out",
} as const;

/** Why a file is left out (`files[].reason`): its name or its content looks sensitive, or it cannot be read. */
export const LEFT_OUT_REASON = {
  name: "name",
  content: "content",
  unreadable: "unreadable",
} as const;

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
