import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS, type I18nKey } from "../../shared/i18n/keys";

/** Ids of the commands of the project list (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  list: "projects.list",
  add: "projects.add",
  rescan: "projects.rescan",
  remove: "projects.remove",
  rename: "projects.rename",
  setCredential: "projects.set_credential",
  suggestName: "projects.suggest_name",
  tools: "projects.tools",
} as const;

/** Id of the command that takes the project file of a repository over (ADR 0255). */
export const COMMAND_ADOPT_REPO_FILE = "projects.adopt_repo_file";

/** Ids of the commands of the scope of a project (crates/app/src/ui_commands/consts.rs). */
export const SCOPE_COMMAND = {
  get: "scope.get",
  inspect: "scope.inspect",
  set: "scope.set",
} as const;
/** Separates the parts of the path of a folder in the scope. */
export const SCOPE_PATH_SEPARATOR = "/";
/** Ids of the headings of the scope page, which name their sections. */
export const SCOPE_HEADING_ID = { languages: "scope-languages", folders: "scope-folders" } as const;
/** The id of the heading of the abapGit card (ADR 0113). */
export const ABAPGIT_HEADING_ID = "abapgit-heading";
/** The id of the heading of the card for ABAP files without a recognised layout. */
export const ABAPGIT_MISSED_HEADING_ID = "abapgit-missed-heading";
/** The custom property that carries the depth of a folder in the tree to the style sheet. */
export const SCOPE_DEPTH_VAR = "--scope-depth";
/** The name of the radio group of the hint in the window "New project". */
export const OVERLAP_GROUP = "overlap";

/** Ids of the folder dialog commands (crates/app/src/ui_commands/consts.rs). */
export const FOLDER_DIALOG_COMMAND = {
  info: "projects.folder_dialog",
  pick: "projects.pick_folder",
} as const;

/** The role of a tool that an indexer needs besides itself. */
export const TOOL_ROLE_TOOLCHAIN = "toolchain";

/** Id of the command that lists the indexers of this machine, without a project. */
export const INDEXERS_COMMAND = "tools.indexers";

/** Ids of the credential commands (crates/app/src/ui_commands/consts.rs). */
export const CREDENTIAL_COMMAND = {
  list: "credentials.list",
  set: "credentials.set",
  remove: "credentials.delete",
} as const;
/** The id of the title of the dialog that chooses the login of a project. */
export const CREDENTIAL_DIALOG_TITLE_ID = "credential-dialog-title";
/** Where this browser keeps the names of the credentials it stored. */
export const CREDENTIAL_NAMES_KEY = "codeskimr.credentials.names";

/** A pasted text that is clearly a path of a folder. */
export const FOLDER_PATH = /^(?:[/~\\]|[a-z]:[\\/])/i;
/** A path on the network (`\\server\share` or `//server/share`): looking it up can wait for a
 * remote machine, so no name is suggested while it is typed. */
export const NETWORK_PATH = /^(?:\\\\|\/\/)/;
/** How long the form waits after the last key before it asks for a suggested name. */
export const SUGGEST_DELAY_MS = 300;
/** How long the form waits before it asks again after the server did not answer. */
export const SUGGEST_RETRY_MS = 500;
/** How many times the form asks again for a suggested name before it leaves the field empty. */
export const SUGGEST_RETRIES = 5;
/** A pasted text that is the address of a repository, not a path. */
export const GIT_ADDRESS = /^(?:[a-z][a-z0-9+.-]*:\/\/|git@)/i;

/** What the check found out about one tool, as the server names it. */
export const TOOL_STATE = {
  ready: "ready",
  missing: "missing",
  tooOld: "too_old",
  tooNew: "too_new",
  notTested: "not_tested",
  versionUnknown: "version_unknown",
  notRunnable: "not_runnable",
} as const;

/** Separates the languages in a line about a tool. */
export const TOOL_LANGUAGE_SEPARATOR = ", ";

/** How often the list is read while a scan runs, in milliseconds. */
export const POLL_MS = 1500;
/** How often a relative time ("3 min ago") is renewed, in milliseconds. */
export const NOW_TICK_MS = 5000;

/** Key that sends a field. */
export const ENTER_KEY = "Enter";

/** Branch that the form starts with. */
export const DEFAULT_BRANCH = "main";

/** What a project's source is, as the server names it. */
export const SOURCE_KIND = { folder: "folder", git: "git" } as const;
/** One of the kinds of source. */
export type SourceKind = (typeof SOURCE_KIND)[keyof typeof SOURCE_KIND];

/** How a scan is named by the server. */
export const SCAN_MODE = { full: "full", incremental: "incremental" } as const;

/** Display names of the languages (proper names, not translated). */
export const LANGUAGE_NAMES: Record<string, string> = {
  abap: "ABAP",
  c: "C",
  cpp: "C++",
  csharp: "C#",
  dart: "Dart",
  go: "Go",
  java: "Java",
  javascript: "JavaScript",
  kotlin: "Kotlin",
  php: "PHP",
  python: "Python",
  r: "R",
  ruby: "Ruby",
  rust: "Rust",
  swift: "Swift",
  tsx: "TSX",
  typescript: "TypeScript",
  xaml: "XAML",
};

/** The colour class of a language bar segment; TypeScript and TSX share one colour (same family), every
 * other common language of a mixed project has its own; languages without one share the last. */
export const LANGUAGE_TONE: Record<string, string> = {
  csharp: "tone1",
  typescript: "tone2",
  tsx: "tone2",
  javascript: "tone3",
  kotlin: "tone1",
  python: "tone4",
  java: "tone5",
};
export const LANGUAGE_TONE_OTHER = "tone6";

/** Percent of a whole. */
export const PERCENT = 100;
/** Decimals of a language share: the shares are rounded to hundredths of a percent. */
export const LANGUAGE_SHARE_DECIMALS = 2;
/** Factor that turns a percent into whole hundredths of a percent (10 to the power of the decimals). */
export const LANGUAGE_SHARE_SCALE = 100;
/** Time units in seconds, largest first, for "3 min ago". */
export const TIME_UNITS: readonly [Intl.RelativeTimeFormatUnit, number][] = [
  ["day", 86_400],
  ["hour", 3_600],
  ["minute", 60],
];
/** Milliseconds in a second. */
export const MS_PER_SECOND = 1000;

/** Between the parts of a chip of the stage 2 report. */
export const CHIP_SEPARATOR = " · ";
/** Decimals of a scan duration. */
export const SECONDS_DECIMALS = 1;
/** The unit after a duration of a second or more. */
export const DURATION_SECONDS_UNIT = " s";
/** The unit after a duration below a second. */
export const DURATION_MS_UNIT = " ms";
/** Microseconds in a second, for the parse time. */
export const MICROS_PER_SECOND = 1_000_000;
/** Decimals of the parse time in seconds. */
export const PARSE_TIME_DECIMALS = 2;

/** Prefix of the address of a dropped file or folder. */
export const FILE_SCHEME = "file://";
/** Types of dropped data that may hold a path or an address, best first. */
export const DROP_TYPES = ["text/uri-list", "text/plain"] as const;
/** A drive letter path inside a file address: `/C:/work`. */
export const DRIVE_PATH = /^\/[A-Za-z]:/;
/** Lines of a `text/uri-list` that are comments. */
export const URI_COMMENT = "#";

/** Keys of the screen. */
export const KEY = {
  newProject: "n",
  showScan: "r",
  open: "Enter",
  down: "ArrowDown",
  up: "ArrowUp",
} as const;

/** What a drop carried. */
export const DROP = { text: "text", opaque: "opaque", empty: "empty" } as const;
/** Options of the relative time: "yesterday" instead of "1 day ago". */
export const RELATIVE_OPTIONS: Intl.RelativeTimeFormatOptions = { numeric: "auto" };
/** The unit of times below a minute. */
export const SECOND_UNIT: Intl.RelativeTimeFormatUnit = "second";
/** Splits dropped text into lines. */
export const LINE_BREAK = /\r?\n/;
/** Separates the languages in the text under the bar. */
export const LANGUAGE_SEPARATOR = " · ";

/** Icon of the button that scans a project again. */
export const RESCAN_ICON = "refresh";
/** One step down and up in the list. */
export const STEP_DOWN = 1;
export const STEP_UP = -1;
/** Index of a project that is not in the list. */
export const NOT_FOUND = -1;

/** Elements that act on `Enter` themselves. */
export const PRESSABLE_TAGS = ["BUTTON", "A"] as const;

/** Ids of the commands of the level 2 switch (ADR 0071, decision 4). */
export const LEVEL2_COMMAND = {
  status: "level2.status",
  revoke: "level2.revoke",
} as const;

/** The answers of a scan about stage 2 (ADR 0072, decision 4). */
export const LEVEL2_START = {
  started: "started",
  notStarted: "not_started",
  notRequested: "not_requested",
} as const;

/** The stage labels of the events of a level 2 run. */
export const LEVEL2_STAGE = { running: "level2_running", importing: "level2_importing" } as const;

/** The texts of the reasons why stage 2 did not start. */
export const NOT_STARTED_TEXT: Record<string, MessageKey> = {
  not_permitted: I18N_KEYS.PROJECTS_LEVEL2_NOT_STARTED_NOT_PERMITTED,
  not_confirmed: I18N_KEYS.PROJECTS_LEVEL2_NOT_STARTED_NOT_CONFIRMED,
  busy: I18N_KEYS.PROJECTS_LEVEL2_NOT_STARTED_BUSY,
  paused: I18N_KEYS.PROJECTS_LEVEL2_NOT_STARTED_PAUSED,
};

/** The route that asks the server for the console window of the confirmation; it is not a command
 * of the registry (ADR 0071, decision 4). */
export const CONFIRM_WINDOW_PATH = "/api/v1/level2/confirm-window";

/** What `level2.status` says about a project (ADR 0071, decision 3). */
export const LEVEL2_STATE = {
  on: "on",
  off: "off",
  notEnabled: "not_enabled",
  locked: "locked",
  noLanguage: "no_language",
} as const;

/** How the confirmation can be started on this system: in a console window, or by a command
 * that the user copies. */
export const LAUNCH = { window: "window", copy: "copy" } as const;

/** What the switch of a project is doing besides showing its state. */
export const LEVEL2_PHASE = {
  idle: "idle",
  opening: "opening",
  waiting: "waiting",
  timedOut: "timed_out",
  cancelled: "cancelled",
  askRevoke: "ask_revoke",
  revoking: "revoking",
  revoked: "revoked",
} as const;

/** The command of the terminal that confirms level 2, without the project id. */
export const CONFIRM_COMMAND_PREFIX = "codeskimr level2 confirm ";
/** The start of the commands that change the container choice of a project; the engine is typed
 * after the first (`docker`, `podman` or `none`), the second needs no more (ADR 0138). */
export const CONTAINER_ENGINE_COMMAND_PREFIX = "codeskimr level2 container ";
export const CONTAINER_ROOT_COMMAND_PREFIX = "codeskimr level2 container-root ";
/** The two lines that the user puts into `config.toml` to allow level 2 (blueprint 14). */
export const LEVEL2_CONFIG_SNIPPET = "[level2]\nenabled = true";

/** How often the state is asked while the confirmation is open, in seconds, and for how long at
 * most (`ui.level2_poll_seconds`, `ui.level2_poll_max_seconds`, ADR 0071, decision 3). */
export const LEVEL2_POLL_SECONDS = 2;
export const LEVEL2_POLL_MAX_SECONDS = 300;
/** The pause after a window was opened, in seconds (`level2.confirm_window_cooldown_seconds`). */
export const LEVEL2_COOLDOWN_SECONDS = 30;
/** How long "Copied" stays on the copy button, in milliseconds. */
export const COPIED_MS = 2000;

/** Id of the switch of a project, so that focus can return to it. */
export const LEVEL2_SWITCH_ID_PREFIX = "level2-switch-";
/** Id of the level 2 section of a project, to tell whether the focus is inside it. */
export const LEVEL2_PANEL_ID_PREFIX = "level2-panel-";
/** Id of the scan section of a project. */
export const SCAN_PANEL_ID_PREFIX = "scan-panel-";
/** The error codes that the switch handles itself (ADR 0071, decision 11). */
export const LEVEL2_ERROR = {
  windowFailed: "APP-604",
  switchOff: "CFG-105",
  rateLimited: "API-504",
} as const;
/** Hours and minutes of a time of day. */
export const CLOCK_OPTIONS: Intl.DateTimeFormatOptions = { hour: "2-digit", minute: "2-digit" };
/** Date and time of a moment: day, month, year and the hours, minutes and seconds. */
export const STAMP_OPTIONS: Intl.DateTimeFormatOptions = {
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
  hour: "2-digit",
  minute: "2-digit",
  second: "2-digit",
};

/** The tabs of the project page, in the order they are shown (ADR 0096). */
export const PROJECT_TAB = {
  overview: "overview",
  scan: "scan",
  scope: "scope",
  level2: "level2",
  tools: "tools",
  git: "git",
  mcp: "mcp",
} as const;
/** One tab of the project page. */
export type ProjectTab = (typeof PROJECT_TAB)[keyof typeof PROJECT_TAB];
/** The tabs with their texts. */
export const PROJECT_TABS = [
  { id: PROJECT_TAB.overview, label: I18N_KEYS.PROJECTS_TAB_OVERVIEW },
  { id: PROJECT_TAB.scan, label: I18N_KEYS.PROJECTS_TAB_SCAN },
  { id: PROJECT_TAB.scope, label: I18N_KEYS.PROJECTS_TAB_SCOPE },
  { id: PROJECT_TAB.level2, label: I18N_KEYS.PROJECTS_TAB_LEVEL2 },
  { id: PROJECT_TAB.tools, label: I18N_KEYS.PROJECTS_TAB_TOOLS },
  { id: PROJECT_TAB.git, label: I18N_KEYS.PROJECTS_TAB_GIT },
  { id: PROJECT_TAB.mcp, label: I18N_KEYS.PROJECTS_TAB_MCP },
] as const;

/** Ids of the commands of the Git history of a project (ADR 0263). */
export const GIT_COMMAND = {
  get: "git_history.get",
  set: "git_history.set",
  clear: "git_history.clear",
  import: "git_history.import",
} as const;
/** The kind of the job that reads the Git history (`kind` in the register of jobs). */
export const GIT_IMPORT_JOB = "git_import";
/** The key that adds the pattern typed into the field. */
export const GIT_ADD_KEY = "Enter";
/** How many own ticket patterns a project may have (the limit of the program, PRJ-119). */
export const GIT_TICKET_PATTERNS_MAX = 5;
/** How the user interface shows the authors (`display` of `git_history.get`). */
export const GIT_DISPLAY = {
  off: "off",
  pseudonym: "pseudonym",
  initials: "initials",
  name: "name",
} as const;
/** One way to show the authors. */
export type GitDisplay = (typeof GIT_DISPLAY)[keyof typeof GIT_DISPLAY];
/** The ways to show the authors, with their texts. */
export const GIT_DISPLAYS = [
  { id: GIT_DISPLAY.off, text: I18N_KEYS.PROJECTS_GIT_DISPLAY_OFF },
  { id: GIT_DISPLAY.pseudonym, text: I18N_KEYS.PROJECTS_GIT_DISPLAY_PSEUDONYM },
  { id: GIT_DISPLAY.initials, text: I18N_KEYS.PROJECTS_GIT_DISPLAY_INITIALS },
  { id: GIT_DISPLAY.name, text: I18N_KEYS.PROJECTS_GIT_DISPLAY_NAME },
] as const;
/** The displays that keep no name: choosing one of them erases the stored names. */
export const GIT_DISPLAYS_WITHOUT_NAMES: readonly GitDisplay[] = [
  GIT_DISPLAY.off,
  GIT_DISPLAY.pseudonym,
];
/** The id of the depth "all of the history". */
export const GIT_DEPTH_ALL = "all";
/** The depths in months that the dropdown offers. */
export const GIT_DEPTH_MONTHS = [3, 6, 12, 24, 60] as const;
/** Follows the name of the tab "Scope" while a choice on it is not saved. */
export const UNSAVED_MARK = " •";
/** Separates the parts of the source line of a project and of the list line. */
export const PART_SEPARATOR = " · ";
/** Length of a short commit id. */
export const COMMIT_LENGTH = 7;
/** Joins branch and commit in the source line. */
export const AT_SIGN = " @ ";
/** Units of a size in bytes, and the step between them. */
export const SIZE_UNITS = ["B", "KB", "MB", "GB", "TB"] as const;
export const SIZE_STEP = 1024;
/** Decimals of a size from megabytes up. */
export const SIZE_DECIMALS = 1;
/** The state of a project database as the server names it. */
export const DB_STATE = {
  ok: "ok",
  missing: "missing",
  removing: "removing",
  unreadable: "unreadable",
} as const;

/** Id of the command that lists the room the tables and indexes of the project file take. */
export const COMMAND_DATABASE_SIZES = "projects.database_sizes";
/** The key the widths of the columns of that table are kept under, and the columns by id. */
export const DB_SIZES_TABLE_KEY = "projects-database-sizes";
export const DB_SIZES_COLUMN = {
  name: "name",
  kind: "kind",
  size: "size",
  share: "share",
  unused: "unused",
  cells: "cells",
} as const;
export const DB_SIZES_COLUMNS = [
  { id: DB_SIZES_COLUMN.name, label: I18N_KEYS.PROJECTS_DB_SIZES_COLUMN_NAME, number: false },
  { id: DB_SIZES_COLUMN.kind, label: I18N_KEYS.PROJECTS_DB_SIZES_COLUMN_KIND, number: false },
  { id: DB_SIZES_COLUMN.size, label: I18N_KEYS.PROJECTS_DB_SIZES_COLUMN_SIZE, number: true },
  { id: DB_SIZES_COLUMN.share, label: I18N_KEYS.PROJECTS_DB_SIZES_COLUMN_SHARE, number: true },
  { id: DB_SIZES_COLUMN.unused, label: I18N_KEYS.PROJECTS_DB_SIZES_COLUMN_UNUSED, number: true },
  { id: DB_SIZES_COLUMN.cells, label: I18N_KEYS.PROJECTS_DB_SIZES_COLUMN_CELLS, number: true },
] as const;
/** What the server calls a table and an index. */
export const DB_KIND = { table: "table", index: "index" } as const;
/** Id of the title of the dialog with the breakdown, for `aria-labelledby`. */
export const DB_SIZES_DIALOG_TITLE_ID = "database-sizes-title";
/** How the share of a table in the file is written: a percentage with one decimal at most. */
export const SHARE_OPTIONS = { style: "percent", maximumFractionDigits: 1 } as const;
/** The separator of the columns of the text the dialog copies. */
export const DB_SIZES_COPY_SEPARATOR = "\t";
/** The separator of the lines of that text. */
export const DB_SIZES_COPY_LINE_BREAK = "\n";

/** Icon of the button that renames a project, and its size. */
export const RENAME_ICON = "edit";
export const RENAME_ICON_SIZE = 14;
/** Index of "MB" in `SIZE_UNITS`. */
export const MEGABYTE_UNIT = 2;

/** Id prefixes of the tab buttons and the tab panels, for `aria-controls`. */
export const TAB_ID = "project-tab-";
export const PANEL_ID = "project-panel-";
/** How the arrow keys move between the tabs. */
export const TAB_STEP: Record<string, number> = { ArrowRight: 1, ArrowLeft: -1 };
/** `tabindex` of the selected tab and of the others (the arrow keys reach them). */
export const TAB_IN = 0;
export const TAB_OUT = -1;

/** The signs of the dialog "Remove project": what goes, what stays, and the warning. */
export const REMOVE_MARKS = { goes: "−", stays: "✓", warning: "!" } as const;

/** The id of the title of the dialog "Remove project" and of the window "New project". */
export const REMOVE_DIALOG_TITLE_ID = "remove-title";
export const NEW_PROJECT_TITLE_ID = "new-project-title";
/** The id of the title of the dialog "Choose sub projects" (ADR 0256). */
export const GROUP_DIALOG_TITLE_ID = "group-dialog-title";
/** The custom property that carries the depth of a folder in that dialog to its style sheet. */
export const GROUP_DEPTH_VAR = "--group-depth";

/** The drag events the screen listens to on the window. */
export const DRAG_EVENT = {
  over: "dragover",
  drop: "drop",
  leave: "dragleave",
  start: "dragstart",
  end: "dragend",
} as const;

/** The field that tells a project row from another when the list is read again. */
export const ROW_KEY = "id";

/** The key the widths of the language table of the overview are kept under. */
export const OVERVIEW_LANGUAGE_TABLE_KEY = "overview-languages";
/** The columns of the language table of the overview by id. */
export const OVERVIEW_LANGUAGE_COLUMN = {
  language: "language",
  share: "share",
  accuracy: "accuracy",
  tier: "tier",
  files: "files",
  lines: "lines",
  symbols: "symbols",
} as const;
/** The columns of the language table of the overview with their head texts. */
export const OVERVIEW_LANGUAGE_COLUMNS = [
  { id: OVERVIEW_LANGUAGE_COLUMN.language, label: I18N_KEYS.SCAN_COLUMN_LANGUAGE, number: false },
  { id: OVERVIEW_LANGUAGE_COLUMN.share, label: I18N_KEYS.PROJECTS_COLUMN_SHARE, number: true },
  {
    id: OVERVIEW_LANGUAGE_COLUMN.accuracy,
    label: I18N_KEYS.PROJECTS_COLUMN_ACCURACY,
    number: false,
  },
  { id: OVERVIEW_LANGUAGE_COLUMN.tier, label: I18N_KEYS.SCAN_COLUMN_TIER, number: false },
  { id: OVERVIEW_LANGUAGE_COLUMN.files, label: I18N_KEYS.SCAN_COLUMN_FILES, number: true },
  { id: OVERVIEW_LANGUAGE_COLUMN.lines, label: I18N_KEYS.SCAN_COLUMN_LINES, number: true },
  { id: OVERVIEW_LANGUAGE_COLUMN.symbols, label: I18N_KEYS.SCAN_COLUMN_SYMBOLS, number: true },
] as const;

/** Id of the command that shrinks the file of a project by writing it anew. */
export const COMMAND_COMPACT = "projects.compact";
/** The least share of the file that must be free for shrinking to be worth the time. */
export const COMPACT_MIN_FREE_SHARE = 0.1;
/** The phases of shrinking the file. */
export const COMPACT_PHASE = {
  idle: "idle",
  running: "running",
  done: "done",
  failed: "failed",
} as const;

/** What the page may offer for the ignored project file of a repository (crates/app/src/project_roots.rs). */
export const IGNORED_REPO_FILE = { adoptable: "adoptable", localExists: "local_exists" } as const;

/** The steps of taking over the project file of a repository. */
export const ADOPT_PHASE = { idle: "idle", running: "running", done: "done" } as const;

/** What a table of the database file is: its name and the text that explains it. */
export const DB_ABOUT_TABLES: Readonly<Record<string, I18nKey>> = {
  symbol_references: I18N_KEYS.PROJECTS_DB_ABOUT_SYMBOL_REFERENCES,
  pending_references: I18N_KEYS.PROJECTS_DB_ABOUT_PENDING_REFERENCES,
  fingerprints: I18N_KEYS.PROJECTS_DB_ABOUT_FINGERPRINTS,
  symbol_rows: I18N_KEYS.PROJECTS_DB_ABOUT_SYMBOL_ROWS,
  search_index: I18N_KEYS.PROJECTS_DB_ABOUT_SEARCH_INDEX,
  metric_rows: I18N_KEYS.PROJECTS_DB_ABOUT_METRIC_ROWS,
  symbol_statistics: I18N_KEYS.PROJECTS_DB_ABOUT_SYMBOL_STATISTICS,
  usage_counts: I18N_KEYS.PROJECTS_DB_ABOUT_USAGE_COUNTS,
  coupling_rows: I18N_KEYS.PROJECTS_DB_ABOUT_COUPLING_ROWS,
  files: I18N_KEYS.PROJECTS_DB_ABOUT_FILES,
  type_summary: I18N_KEYS.PROJECTS_DB_ABOUT_TYPE_SUMMARY,
  file_syntax_problems: I18N_KEYS.PROJECTS_DB_ABOUT_FILE_SYNTAX_PROBLEMS,
  statistics_facets: I18N_KEYS.PROJECTS_DB_ABOUT_STATISTICS_FACETS,
  statistics_complexity: I18N_KEYS.PROJECTS_DB_ABOUT_STATISTICS_COMPLEXITY,
  snapshots: I18N_KEYS.PROJECTS_DB_ABOUT_SNAPSHOTS,
  alert: I18N_KEYS.PROJECTS_DB_ABOUT_ALERT,
  annotation: I18N_KEYS.PROJECTS_DB_ABOUT_ANNOTATION,
  annotation_baseline: I18N_KEYS.PROJECTS_DB_ABOUT_ANNOTATION_BASELINE,
  identity: I18N_KEYS.PROJECTS_DB_ABOUT_IDENTITY,
  layer_graph: I18N_KEYS.PROJECTS_DB_ABOUT_LAYER_GRAPH,
  layer_namespaces: I18N_KEYS.PROJECTS_DB_ABOUT_LAYER_NAMESPACES,
  layer_uses: I18N_KEYS.PROJECTS_DB_ABOUT_LAYER_USES,
  layers: I18N_KEYS.PROJECTS_DB_ABOUT_LAYERS,
  level2_consent: I18N_KEYS.PROJECTS_DB_ABOUT_LEVEL2_CONSENT,
  level2_languages: I18N_KEYS.PROJECTS_DB_ABOUT_LEVEL2_LANGUAGES,
  level2_reports: I18N_KEYS.PROJECTS_DB_ABOUT_LEVEL2_REPORTS,
  parse_times: I18N_KEYS.PROJECTS_DB_ABOUT_PARSE_TIMES,
  project_settings: I18N_KEYS.PROJECTS_DB_ABOUT_PROJECT_SETTINGS,
  projects: I18N_KEYS.PROJECTS_DB_ABOUT_PROJECTS,
  scan_log: I18N_KEYS.PROJECTS_DB_ABOUT_SCAN_LOG,
  scan_reports: I18N_KEYS.PROJECTS_DB_ABOUT_SCAN_REPORTS,
  scan_steps: I18N_KEYS.PROJECTS_DB_ABOUT_SCAN_STEPS,
  scope_folders: I18N_KEYS.PROJECTS_DB_ABOUT_SCOPE_FOLDERS,
  scope_languages: I18N_KEYS.PROJECTS_DB_ABOUT_SCOPE_LANGUAGES,
  snapshot_left_out: I18N_KEYS.PROJECTS_DB_ABOUT_SNAPSHOT_LEFT_OUT,
  snapshot_skipped_files: I18N_KEYS.PROJECTS_DB_ABOUT_SNAPSHOT_SKIPPED_FILES,
  snapshot_statistics: I18N_KEYS.PROJECTS_DB_ABOUT_SNAPSHOT_STATISTICS,
  snapshot_warnings: I18N_KEYS.PROJECTS_DB_ABOUT_SNAPSHOT_WARNINGS,
  sqlite_schema: I18N_KEYS.PROJECTS_DB_ABOUT_SQLITE_SCHEMA,
  sqlite_sequence: I18N_KEYS.PROJECTS_DB_ABOUT_SQLITE_SEQUENCE,
  tool_findings: I18N_KEYS.PROJECTS_DB_ABOUT_TOOL_FINDINGS,
  tool_reports: I18N_KEYS.PROJECTS_DB_ABOUT_TOOL_REPORTS,
  crate_roots: I18N_KEYS.PROJECTS_DB_ABOUT_CRATE_ROOTS,
};

/** What an index is that needs its own words; any other index is explained by its table. */
export const DB_ABOUT_INDEXES: Readonly<Record<string, I18nKey>> = {
  references_by_target: I18N_KEYS.PROJECTS_DB_ABOUT_REFERENCES_BY_TARGET,
  references_by_source: I18N_KEYS.PROJECTS_DB_ABOUT_REFERENCES_BY_SOURCE,
  references_by_file: I18N_KEYS.PROJECTS_DB_ABOUT_REFERENCES_BY_FILE,
  references_verified: I18N_KEYS.PROJECTS_DB_ABOUT_REFERENCES_VERIFIED,
  fingerprints_by_hash: I18N_KEYS.PROJECTS_DB_ABOUT_FINGERPRINTS_BY_HASH,
  pending_references_by_file: I18N_KEYS.PROJECTS_DB_ABOUT_PENDING_REFERENCES_BY_FILE,
};

/** The start of the name of an index that SQLite made to keep values unique. */
export const DB_AUTOINDEX_PREFIX = "sqlite_autoindex_";

/** The role of a choice in a group of radio buttons (the kind of source). */
export const RADIO_ROLE = "radio";

/** The name that gives the snippet for `config.toml` the colours of TOML. */
export const LEVEL2_SNIPPET_PATH = "config.toml";

/** The words of the container engine of a project (`level2.status`, ADR 0138). */
export const CONTAINER_ENGINE_TEXT = {
  docker: I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ENGINE_DOCKER,
  podman: I18N_KEYS.PROJECTS_LEVEL2_CONTAINER_ENGINE_PODMAN,
} as const;
/** How many language labels a folder of the tree shows. */
export const GROUP_LANGUAGE_CHIPS = 3;

/** The key the widths of the columns of the table of sub projects are kept under, and its
 * columns by id (the column of the buttons comes after them). */
export const MAIN_TABLE_KEY = "projects-main-subs";
export const MAIN_COLUMN = {
  name: "name",
  folder: "folder",
  languages: "languages",
  lines: "lines",
  scan: "scan",
  state: "state",
} as const;
export const MAIN_COLUMNS = [
  { id: MAIN_COLUMN.name, label: I18N_KEYS.PROJECTS_MAIN_COLUMN_NAME, number: false },
  { id: MAIN_COLUMN.folder, label: I18N_KEYS.PROJECTS_MAIN_COLUMN_FOLDER, number: false },
  { id: MAIN_COLUMN.languages, label: I18N_KEYS.PROJECTS_MAIN_COLUMN_LANGUAGES, number: false },
  { id: MAIN_COLUMN.lines, label: I18N_KEYS.PROJECTS_MAIN_COLUMN_LINES, number: true },
  { id: MAIN_COLUMN.scan, label: I18N_KEYS.PROJECTS_MAIN_COLUMN_SCAN, number: true },
  { id: MAIN_COLUMN.state, label: I18N_KEYS.PROJECTS_MAIN_COLUMN_STATE, number: false },
] as const;
