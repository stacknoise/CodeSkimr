import type { SortState } from "../../shared/table/sort";

/** Id of the command of the tab (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = { check: "conventions.check" } as const;

/** The key under which the column widths of the table of findings are kept. */
export const CONVENTIONS_TABLE_KEY = "conventions";

/** The columns of the table of findings. */
export const COLUMN = {
  rule: "rule",
  path: "path",
  line: "line",
  symbol: "symbol",
  measure: "measure",
} as const;
export type Column = (typeof COLUMN)[keyof typeof COLUMN];
/** The columns in their order. */
export const COLUMNS: readonly Column[] = [
  COLUMN.rule,
  COLUMN.symbol,
  COLUMN.path,
  COLUMN.line,
  COLUMN.measure,
];
/** The columns whose values are numbers: they start with the largest. The line is a number too, but
 * not a measure: its first press starts with the smallest line, the order of the file. */
export const NUMBER_COLUMNS: readonly Column[] = [COLUMN.measure];
/** The table keeps the order of the server (by file, then by place) until a column is pressed. */
export const DEFAULT_SORT: SortState | null = null;

/** The value of the choice "all rules" in the filter. */
export const RULE_ALL = "";

/** The codes of the rules whose measure has its own words (docs/conventions.md). */
export const CODE = {
  literals: "CHK-101",
  duplicate: "CHK-102",
  lines: "CHK-104",
  complexity: "CHK-105",
  parameters: "CHK-106",
} as const;

/** Separates the lines of a list of lines. */
export const LINE_LIST_SEPARATOR = ", ";

/** Separates the file from the line in a place. */
export const PLACE_SEPARATOR = ":";
/** The text of the copy: its line break, the bullet of a finding and what joins its parts. */
export const MARKDOWN = { lineBreak: "\n", bullet: "- ", join: " · ", code: "`" } as const;

/** The icon of the button that opens the file of a finding in the editor. */
export const OPEN_ICON = "pen";
