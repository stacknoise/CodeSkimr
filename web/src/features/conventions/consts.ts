import type { SortState } from "../../shared/table/sort";

/** Id of the command of the tab (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  check: "conventions.check",
  findings: "conventions.findings",
  rules: "conventions.rules",
  set: "conventions.set",
  preview: "conventions.preview",
  baseline: "conventions.baseline",
  baselineEntries: "conventions.baseline_entries",
  baselineEdit: "conventions.baseline_edit",
  heldEntries: "rules.baseline_entries",
  heldEdit: "rules.baseline_edit",
  markdown: "conventions.markdown",
  sarif: "conventions.sarif",
} as const;

/** The file the button "Save as SARIF" hands to the browser, and its media type. */
export const SARIF_FILE = "codeskimr-check.sarif";
export const SARIF_TYPE = "application/sarif+json";
export const LINK_TAG = "a";

/** The key under which the column widths of the table of findings are kept. */
export const CONVENTIONS_TABLE_KEY = "conventions";

/** The columns of the table of findings. */
export const COLUMN = {
  rule: "rule",
  path: "path",
  line: "line",
  symbol: "symbol",
  owner: "owner",
  measure: "measure",
  targetOwner: "target_owner",
  targetPath: "target_path",
  targetLine: "target_line",
} as const;
export type Column = (typeof COLUMN)[keyof typeof COLUMN];
/** The columns in their order. */
export const COLUMNS: readonly Column[] = [
  COLUMN.rule,
  COLUMN.symbol,
  COLUMN.owner,
  COLUMN.path,
  COLUMN.line,
  COLUMN.measure,
  COLUMN.targetOwner,
  COLUMN.targetPath,
  COLUMN.targetLine,
];
/** The columns whose values are numbers: they start with the largest. The line is a number too, but
 * not a measure: its first press starts with the smallest line, the order of the file. */
export const NUMBER_COLUMNS: readonly Column[] = [COLUMN.measure];
/** The table keeps the order of the server (by file, then by place) until a column is pressed. */
export const DEFAULT_SORT: SortState | null = null;

/** The two tabs of the screen: the result of the check and the rules with their limits. */
export const TAB = { check: "check", rules: "rules" } as const;
/** One tab of the screen. */
export type Tab = (typeof TAB)[keyof typeof TAB];

/** Id prefix of the tab buttons. */
export const TAB_ID_PREFIX = "conventions-tab-";

/** The value of the choice "all rules" in the filter. */
export const RULE_ALL = "";
/** The value of the filter by severity that lets every severity pass. */
export const SEVERITY_ALL = "";

/** The codes of the rules whose measure has its own words (docs/conventions.md). */
export const CODE = {
  literals: "CHK-101",
  duplicate: "CHK-102",
  lines: "CHK-104",
  complexity: "CHK-105",
  parameters: "CHK-106",
  constructor: "CHK-106.constructor",
} as const;

/** What stands between two chips in a row. */
export const CHIP_GAP = " ";
/** The text of the copy: its line break, the bullet of a finding and what joins its parts. */

/** The icon of the button that opens the file of a finding in the editor. */
export const OPEN_ICON = "pen";
/** The icon of the button that compares the two places of a finding of duplicated code. */
export const COMPARE_ICON = "compare";

/** The key under which the column widths of the table of rules are kept. */
export const RULES_TABLE_KEY = "conventions-rules";

/** The columns of the table of rules. */
export const RULE_COLUMN = {
  on: "on",
  rule: "rule",
  meaning: "meaning",
  limit: "limit",
  severity: "severity",
} as const;
export type RuleColumn = (typeof RULE_COLUMN)[keyof typeof RULE_COLUMN];
/** The columns of the table of rules in their order. */
export const RULE_COLUMNS: readonly RuleColumn[] = [
  RULE_COLUMN.on,
  RULE_COLUMN.rule,
  RULE_COLUMN.meaning,
  RULE_COLUMN.limit,
  RULE_COLUMN.severity,
];
/** The columns that hold numbers: they start with the largest. */
export const RULE_NUMBER_COLUMNS: readonly RuleColumn[] = [RULE_COLUMN.limit];
/** What a limit counts (crates/app/src/ui_commands/conventions_rules.rs). */
export const LIMIT_UNIT = {
  none: "none",
  lines: "lines",
  percent: "percent",
  count: "count",
} as const;

/** Waits this long after the last key before the limit is tried on the files. */
export const PREVIEW_DELAY_MS = 600;
/** The smallest limit a person can set. */
export const LIMIT_MIN = 1;
/** What the buttons of the stepper add or take away. */
export const LIMIT_STEP = 1;
/** The id of the title of the dialog, which names it for screen readers. */
export const LIMIT_DIALOG_TITLE_ID = "conventions-limit-title";
/** Id of the title of the dialog of the allowed numbers and texts (ADR 0246). */
export const LITERALS_DIALOG_TITLE_ID = "conventions-literals-title";
/** An entry of the list of allowed numbers: digits with an optional point, and an optional minus. */
export const NUMBER_ENTRY = /^-?\d+(\.\d+)?$/;
/** How the empty text is written in the field of the texts, since an empty line is no entry. */
export const EMPTY_TEXT_MARK = '""';
/** The separator of the entries in the fields of that dialog. */
export const ENTRY_SEPARATOR = "\n";
/** Joins the wrong entries in the message about them. */
export const LIST_JOIN = ", ";
/** Rows of the fields of that dialog. */
export const LITERAL_FIELD_ROWS = 6;
/** Id of the title of the dialog "Update baseline", which names it for screen readers. */
export const BASELINE_DIALOG_TITLE_ID = "conventions-baseline-title";
/** The pattern of a whole number in the field of the limit. */
export const WHOLE_NUMBER = /^\d+$/;
/** The code of the rule that follows the layers. */
export const LAYER_RULE_CODE = "CHK-103";

/** The parts of the query of the address of the screen (ADR 0157); a part that has its default
 * value is left out. */
export const ADDRESS = {
  tab: "tab",
  text: "q",
  rule: "rule",
  severity: "severity",
  language: "language",
  sort: "sort",
  rulesSort: "rsort",
} as const;

/** The key under which the column widths of the table of baseline entries are kept (ADR 0176). */
export const ENTRIES_TABLE_KEY = "conventions-baseline";
/** Id of the title of the dialog "View entries". */
export const ENTRIES_TITLE_ID = "conventions-entries-title";
/** The columns of the table of baseline entries. */
export const ENTRY_COLUMN = {
  rule: "rule",
  symbol: "symbol",
  owner: "owner",
  path: "path",
  state: "state",
  note: "note",
} as const;
export type EntryColumn = (typeof ENTRY_COLUMN)[keyof typeof ENTRY_COLUMN];
/** The columns in their order. */
export const ENTRY_COLUMNS: readonly EntryColumn[] = [
  ENTRY_COLUMN.rule,
  ENTRY_COLUMN.symbol,
  ENTRY_COLUMN.owner,
  ENTRY_COLUMN.path,
  ENTRY_COLUMN.state,
  ENTRY_COLUMN.note,
];
/** Whether the finding of an entry is still there. */
export const ENTRY_STATE = { all: "", open: "open", done: "done" } as const;
export type EntryState = (typeof ENTRY_STATE)[keyof typeof ENTRY_STATE];
/** The tabs of the dialog: the rules come with a later step. */
export const ENTRIES_TAB = { conventions: "conventions", rules: "rules" } as const;
export type EntriesTab = (typeof ENTRIES_TAB)[keyof typeof ENTRIES_TAB];
/** Id prefix of the tab buttons of the dialog. */
export const ENTRIES_TAB_PREFIX = "conventions-entries-tab-";
/** Separates rule, path and symbol in the key of an entry. */
export const ENTRY_KEY_SEPARATOR = "\u0000";
/** The longest note, as the server accepts it. */
export const NOTE_LIMIT = 500;
/** The icon of the button that marks an entry of the baseline for removal. */
export const REMOVE_ICON = "bin";
/** The keys of the note field. */
export const KEY = { enter: "Enter" } as const;

/** The key under which the column widths of the table of held violations are kept. */
export const HELD_TABLE_KEY = "conventions-held";
/** The columns of the table of held violations. */
export const HELD_COLUMN = { rule: "rule", from: "from", to: "to", state: "state" } as const;
export type HeldColumn = (typeof HELD_COLUMN)[keyof typeof HELD_COLUMN];
/** The columns in their order. */
export const HELD_COLUMNS: readonly HeldColumn[] = [
  HELD_COLUMN.rule,
  HELD_COLUMN.from,
  HELD_COLUMN.to,
  HELD_COLUMN.state,
];

/** How long the search text rests before the screen asks the server for another window, in
 * milliseconds: a search is not sent for every letter (ADR 0244). */
export const FINDINGS_SEARCH_PAUSE_MS = 250;
/** How many findings one window holds. */
export const FINDINGS_WINDOW_SIZE = 100;

/** Milliseconds in a second: the scan time comes in seconds. */
export const MS_PER_SECOND = 1000;
