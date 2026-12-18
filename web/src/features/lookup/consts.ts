import type { SortState } from "../../shared/table/sort";

/** Ids of the commands of the screen (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = { constants: "search.constants", similar: "search.similar" } as const;

/** The tabs of the screen, in their order. */
export const LOOKUP_TAB = { constants: "constants", similar: "similar" } as const;
export type LookupTab = (typeof LOOKUP_TAB)[keyof typeof LOOKUP_TAB];
/** The tab that is shown first. */
export const DEFAULT_TAB: LookupTab = LOOKUP_TAB.constants;
/** Prefix of the ids of the tab buttons, and the id of the panel they control. */
export const TAB_ID_PREFIX = "lookup-tab-";
export const PANEL_ID = "lookup-panel";
/** The tab stop of a tab button: only the chosen tab is reached with the Tab key. */
export const TAB_STOP = { on: 0, off: -1 } as const;

/** How many functions the list under the field of the function shows at most. */
export const SYMBOL_SUGGEST_LIMIT = 8;

/** Id of the list under the field of the function. */
export const SYMBOL_LIST_ID = "lookup-symbol-list";

/** Prefix of the ids of its entries. */
export const SYMBOL_OPTION_PREFIX = "lookup-symbol-option-";

/** The icon of the button in the field that opens the search of the functions. */
export const ICON_SEARCH = "search" as const;

/** What the tab "Similar code" starts from: a piece of code or a function of the project. */
export const SIMILAR_MODE = { snippet: "snippet", symbol: "symbol" } as const;
export type SimilarMode = (typeof SIMILAR_MODE)[keyof typeof SIMILAR_MODE];

/** The error code of a name that is no function of the project. */
export const UNKNOWN_SYMBOL = "MCP-202";

/** The kinds of keys the server names. */
export const KEY_KIND = { config: "config", i18n: "i18n" } as const;

/** The keys under which the column widths of the tables are kept. */
export const TABLE_KEY = {
  constants: "lookup-constants",
  keys: "lookup-keys",
  similar: "lookup-similar",
} as const;

/** The columns of the table of constants. */
export const CONSTANT_COLUMN = {
  name: "name",
  owner: "owner",
  path: "path",
  signature: "signature",
} as const;
export type ConstantColumn = (typeof CONSTANT_COLUMN)[keyof typeof CONSTANT_COLUMN];
export const CONSTANT_COLUMNS: readonly ConstantColumn[] = [
  CONSTANT_COLUMN.name,
  CONSTANT_COLUMN.owner,
  CONSTANT_COLUMN.path,
  CONSTANT_COLUMN.signature,
];

/** The columns of the table of keys. */
export const KEY_COLUMN = { name: "name", kind: "kind", place: "place" } as const;
export type KeyColumn = (typeof KEY_COLUMN)[keyof typeof KEY_COLUMN];
export const KEY_COLUMNS: readonly KeyColumn[] = [
  KEY_COLUMN.name,
  KEY_COLUMN.kind,
  KEY_COLUMN.place,
];

/** The columns of the table of similar functions. */
export const MATCH_COLUMN = {
  similarity: "similarity",
  name: "name",
  owner: "owner",
  path: "path",
  lines: "lines",
} as const;
export type MatchColumn = (typeof MATCH_COLUMN)[keyof typeof MATCH_COLUMN];
export const MATCH_COLUMNS: readonly MatchColumn[] = [
  MATCH_COLUMN.similarity,
  MATCH_COLUMN.name,
  MATCH_COLUMN.owner,
  MATCH_COLUMN.path,
  MATCH_COLUMN.lines,
];
/** The tables keep the order of the server until a column is pressed. */
export const DEFAULT_SORT: SortState | null = null;

/** Joins the first and the last line of a function, and the file and the line of a key. */
export const LINE_RANGE_SEPARATOR = "-";
export const PLACE_SEPARATOR = ":";

/** From this similarity (percent) a match is shown as a likely duplicate, from the lower one as
 * a close relative; below that it stays plain. */
export const SIMILARITY_BAD_FROM = 90;
export const SIMILARITY_WARN_FROM = 75;
export const NOTICE_LIMIT_PARAM = "limit";

/** The kind of a constant, as the explorer knows it. */
export const CONSTANT_KIND = "constant";
/** Rows of the field for pasted code. */
export const SNIPPET_ROWS = 8;

/** The name of the file the pasted code is coloured as, and what is appended to the coloured copy
 * so that a last empty line takes room like in the field (a space, because a line break would add a line). */
export const FILE_STEM = "snippet";
export const MIRROR_TAIL = " ";
/** A file extension for each language pack, so the colours of the language are chosen. */
export const LANGUAGE_EXTENSION: Record<string, string> = {
  abap: "abap",
  c: "c",
  cpp: "cpp",
  csharp: "cs",
  dart: "dart",
  go: "go",
  java: "java",
  javascript: "js",
  kotlin: "kt",
  php: "php",
  python: "py",
  r: "r",
  ruby: "rb",
  rust: "rs",
  swift: "swift",
  tsx: "tsx",
  typescript: "ts",
};

/** A line break, and how many characters of code the server colours in one piece (a little less
 * than its limit `HIGHLIGHT_MAX_CHARS`). */
export const LINE_BREAK = "\n";
export const HIGHLIGHT_PIECE_CHARS = 580;
