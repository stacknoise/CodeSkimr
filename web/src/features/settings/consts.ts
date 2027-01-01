import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { ThemeName } from "../../shared/theme/tokens";
import { AI_PROVIDER } from "../explain/consts";

/** Name and one-line description of every theme, as message keys. A theme that is added to
 * `design/tokens.toml` needs an entry here and texts in `locales/`; the compiler asks for both. */
export const THEME_TEXTS: Record<ThemeName, { name: MessageKey; note: MessageKey }> = {
  hell: {
    name: I18N_KEYS.SETTINGS_THEME_NAME_HELL,
    note: I18N_KEYS.SETTINGS_THEME_NOTE_HELL,
  },
  petrol: {
    name: I18N_KEYS.SETTINGS_THEME_NAME_PETROL,
    note: I18N_KEYS.SETTINGS_THEME_NOTE_PETROL,
  },
  dunkel: {
    name: I18N_KEYS.SETTINGS_THEME_NAME_DUNKEL,
    note: I18N_KEYS.SETTINGS_THEME_NOTE_DUNKEL,
  },
};

/** Tokens shown as swatches under each preview, in the order of the mock. */
export const SWATCH_TOKENS = ["bg", "surface", "ink", "accent", "good", "warn", "bad"] as const;

/** Language names are shown in their own language. */
export const LANGUAGE_NAME_KEYS = {
  de: I18N_KEYS.SETTINGS_LANGUAGE_NAME_DE,
  en: I18N_KEYS.SETTINGS_LANGUAGE_NAME_EN,
} as const;

/** The projects of the miniature in the preview (sample data, as in the mock). */
export const PREVIEW_NEW_FILES = 12;

/** Ids that tie a label to its field. */
export const FOLLOW_SYSTEM_ID = "follow-system";
export const LANGUAGE_FIELD_ID = "language";
/** Name of the second sample project in the preview. */
export const PREVIEW_OTHER_PROJECT = "haac-bridge";

/** What the table of indexers shows where a value is missing. */
export const NO_VALUE = "–";
/** How long "Copied" stays on the button, in milliseconds. */
export const COPIED_MS = 2000;

/** The columns of the indexer table by id, with their head texts, and the key the widths are kept under. */
export const INDEXER_TABLE_KEY = "indexers";
export const INDEXER_COLUMN = {
  tool: "tool",
  state: "state",
  version: "version",
  path: "path",
} as const;
export const INDEXER_COLUMNS = [
  { id: INDEXER_COLUMN.tool, label: I18N_KEYS.SETTINGS_INDEXERS_COLUMN_TOOL },
  { id: INDEXER_COLUMN.state, label: I18N_KEYS.SETTINGS_INDEXERS_COLUMN_STATE },
  { id: INDEXER_COLUMN.version, label: I18N_KEYS.SETTINGS_INDEXERS_COLUMN_VERSION },
  { id: INDEXER_COLUMN.path, label: I18N_KEYS.SETTINGS_INDEXERS_COLUMN_PATH },
] as const;

/** How many grey placeholder rows the indexer box shows while the first check runs. */
export const PENDING_ROWS = [0, 1, 2, 3] as const;

/** Id of the command that lists the settings in effect. */
export const EFFECTIVE_COMMAND = "settings.effective";

/** Where a setting got its value; the names are those of the answer of `settings.effective`. */
export const ORIGIN = {
  default: "default",
  user: "user",
  ui: "ui",
  project: "project",
  cli: "cli",
} as const;

/** The pill of each origin: a value from a file or a flag stands out from a default. */
export const ORIGIN_TEXTS = {
  default: I18N_KEYS.SETTINGS_EFFECTIVE_ORIGIN_DEFAULT,
  user: I18N_KEYS.SETTINGS_EFFECTIVE_ORIGIN_USER,
  ui: I18N_KEYS.SETTINGS_EFFECTIVE_ORIGIN_UI,
  project: I18N_KEYS.SETTINGS_EFFECTIVE_ORIGIN_PROJECT,
  cli: I18N_KEYS.SETTINGS_EFFECTIVE_ORIGIN_CLI,
} as const;

/** The columns of the table of effective settings and the key their widths are kept under. */
export const EFFECTIVE_TABLE_KEY = "effective-settings";
export const EFFECTIVE_COLUMN = {
  key: "key",
  value: "value",
  origin: "origin",
  actions: "actions",
} as const;
export const EFFECTIVE_COLUMNS = [
  { id: EFFECTIVE_COLUMN.key, label: I18N_KEYS.SETTINGS_EFFECTIVE_COLUMN_KEY },
  { id: EFFECTIVE_COLUMN.value, label: I18N_KEYS.SETTINGS_EFFECTIVE_COLUMN_VALUE },
  { id: EFFECTIVE_COLUMN.origin, label: I18N_KEYS.SETTINGS_EFFECTIVE_COLUMN_ORIGIN },
  { id: EFFECTIVE_COLUMN.actions, label: I18N_KEYS.SETTINGS_EFFECTIVE_COLUMN_ACTIONS },
] as const;

/** The command that saves or forgets one number or switch (ADR 0118). */
export const SET_VALUE_COMMAND = "ui_settings.set_value";

/** Whether and how a setting can be changed, as `settings.effective` says: `scan`, `start` and `now` can
 * be changed (the value counts from the next scan, the next start or at once), `cli` is set with a flag
 * and `locked` is for the configuration file only. */
export const EDIT = {
  scan: "scan",
  start: "start",
  now: "now",
  cli: "cli",
  locked: "locked",
} as const;

/** The kinds of value the dialog edits. */
export const VALUE_KIND = {
  switch: "switch",
  int: "int",
  float: "float",
  list: "list",
  choice: "choice",
} as const;
/** The words of the settings that hold one of a fixed set, by key, with the text the dialog shows for
 * each; they are the words the server accepts (`UI_EDIT_CHOICE_KEYS` in `crates/app/src/consts.rs`). */
export const CHOICE_OPTIONS: Record<string, readonly { value: string; label: MessageKey }[]> = {
  "scan.header_language": [
    { value: "auto", label: I18N_KEYS.SETTINGS_SETTING_CHOICE_AUTO },
    { value: "c", label: I18N_KEYS.SETTINGS_SETTING_CHOICE_C },
    { value: "cpp", label: I18N_KEYS.SETTINGS_SETTING_CHOICE_CPP },
  ],
};
/** Rows of the field of a list. */
export const LIST_FIELD_ROWS = 8;
/** A default written as a TOML list starts with this. */
export const LIST_OPEN = "[";
/** The entries of a list in the field: one per line. */
export const LIST_LINE_BREAK = "\n";
/** How the empty text stands in the field of a list, since an empty line is no entry (ADR 0246). */
export const EMPTY_TEXT_LINE = '""';
/** The command that says which files the entries of a list match (mock 67). */
export const LIST_PREVIEW_COMMAND = "settings.list_preview";
/** The lists the dialog can preview: their entries match files of a scan. */
export const PREVIEW_KEYS: readonly string[] = [
  "conventions.test_folders",
  "conventions.test_patterns",
];
/** How long the field must rest before the preview asks the server, in milliseconds. */
export const PREVIEW_DELAY_MS = 300;
/** Between the entry and its number of files in the preview. */
export const PREVIEW_SEPARATOR = " · ";
/** Test id of the preview next to the field of a list. */
export const PREVIEW_TEST_ID = "list-preview";
/** The words of a switch value in the answer. */
export const SWITCH_ON = "true";
export const SWITCH_OFF = "false";
/** A whole number, and a number with an optional fraction, as the field may hold them. */
export const INT_PATTERN = /^-?\d+$/;
export const FLOAT_PATTERN = /^-?\d+(\.\d+)?$/;
/** Ids that tie the dialog to its title and its field. */
export const SETTING_DIALOG_TITLE_ID = "setting-dialog-title";
export const SETTING_DIALOG_FIELD_ID = "setting-dialog-field";
/** The key that confirms the field and the key that closes the dialog. */
export const SETTING_SUBMIT_KEY = "Enter";
/** The headings of the tables of `config/default.toml`; a table that is not listed here is shown
 * under its own name. The screen sorts the tables alphabetically by the heading, not in this order. */
export const GROUP_TEXTS: Record<string, MessageKey> = {
  scan: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_SCAN,
  level2: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_LEVEL2,
  server: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_SERVER,
  ui: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_UI,
  editor: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_EDITOR,
  export: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_EXPORT,
  layers: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_LAYERS,
  metrics: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_METRICS,
  budgets: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_BUDGETS,
  conventions: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_CONVENTIONS,
  similarity: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_SIMILARITY,
  keys: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_KEYS,
  mcp: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_MCP,
  mcp_log: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_MCP_LOG,
  snapshots: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_SNAPSHOTS,
  watcher: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_WATCHER,
  annotations: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_ANNOTATIONS,
  graph: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_GRAPH,
  scans: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_SCANS,
  unused: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_UNUSED,
  rules: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_RULES,
  bridges: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_BRIDGES,
  explain: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_EXPLAIN,
  compare: I18N_KEYS.SETTINGS_EFFECTIVE_GROUP_COMPARE,
};

/** The pill and the note of the dialog when a saved value counts from the next scan. */
export const APPLIES_SCAN_TEXTS = {
  title: I18N_KEYS.SETTINGS_SETTING_APPLIES_SCAN,
  note: I18N_KEYS.SETTINGS_SETTING_APPLIES_SCAN_NOTE,
};

/** The pill and the note of the dialog for each other way a saved value counts. */
export const APPLIES_TEXTS: Record<string, { title: MessageKey; note: MessageKey }> = {
  [EDIT.start]: {
    title: I18N_KEYS.SETTINGS_SETTING_APPLIES_START,
    note: I18N_KEYS.SETTINGS_SETTING_APPLIES_START_NOTE,
  },
  [EDIT.now]: {
    title: I18N_KEYS.SETTINGS_SETTING_APPLIES_NOW,
    note: I18N_KEYS.SETTINGS_SETTING_APPLIES_NOW_NOTE,
  },
};

/** The unit that the end of a key name tells, with the text that puts the value in front of it. */
export const UNIT_SUFFIXES: [string, MessageKey][] = [
  ["_ms", I18N_KEYS.SETTINGS_EFFECTIVE_UNIT_MS],
  ["_seconds", I18N_KEYS.SETTINGS_EFFECTIVE_UNIT_SECONDS],
  ["_days", I18N_KEYS.SETTINGS_EFFECTIVE_UNIT_DAYS],
  ["_mb", I18N_KEYS.SETTINGS_EFFECTIVE_UNIT_MB],
  ["_kb", I18N_KEYS.SETTINGS_EFFECTIVE_UNIT_KB],
  ["_bytes", I18N_KEYS.SETTINGS_EFFECTIVE_UNIT_BYTES],
  ["_percent", I18N_KEYS.SETTINGS_EFFECTIVE_UNIT_PERCENT],
  ["_chars", I18N_KEYS.SETTINGS_EFFECTIVE_UNIT_CHARS],
];

/** How a list is written in the value column. */
export const LIST_SEPARATOR = ", ";
/** The separator of a dotted key path. */
export const KEY_SEPARATOR = ".";

/** Ids that tie a label to its field in the table of effective settings. */
export const EFFECTIVE_ONLY_CHANGED_ID = "effective-only-changed";

/** The tabs of the settings screen (ADR 0098), in the order of the tab bar. */
export const SETTINGS_TAB = {
  appearance: "appearance",
  analysis: "analysis",
  access: "access",
  ai: "ai",
  mcp: "mcp",
  editors: "editors",
  effective: "effective",
  info: "info",
  thirdParty: "thirdParty",
  diagnosis: "diagnosis",
} as const;
/** One tab of the settings screen. */
export type SettingsTab = (typeof SETTINGS_TAB)[keyof typeof SETTINGS_TAB];
/** The tabs with their texts. */
export const SETTINGS_TABS = [
  { id: SETTINGS_TAB.appearance, label: I18N_KEYS.SETTINGS_TAB_APPEARANCE },
  { id: SETTINGS_TAB.analysis, label: I18N_KEYS.SETTINGS_TAB_ANALYSIS },
  { id: SETTINGS_TAB.access, label: I18N_KEYS.SETTINGS_TAB_ACCESS },
  { id: SETTINGS_TAB.ai, label: I18N_KEYS.SETTINGS_TAB_AI },
  { id: SETTINGS_TAB.mcp, label: I18N_KEYS.SETTINGS_TAB_MCP },
  { id: SETTINGS_TAB.editors, label: I18N_KEYS.SETTINGS_TAB_EDITORS },
  { id: SETTINGS_TAB.effective, label: I18N_KEYS.SETTINGS_TAB_EFFECTIVE },
  { id: SETTINGS_TAB.info, label: I18N_KEYS.SETTINGS_TAB_INFO },
  { id: SETTINGS_TAB.thirdParty, label: I18N_KEYS.SETTINGS_TAB_THIRD_PARTY },
  { id: SETTINGS_TAB.diagnosis, label: I18N_KEYS.SETTINGS_TAB_DIAGNOSIS },
] as const;
/** Id prefix of the tab buttons and the id of the tab panel. */
export const SETTINGS_TAB_ID_PREFIX = "settings-tab-";
export const SETTINGS_PANEL_ID = "settings-panel";
/** Id of the search field in the tab bar. */
export const SETTINGS_SEARCH_ID = "settings-search";
/** `tabindex` of the selected tab and of the others (the arrow keys reach them). */
export const SETTINGS_TAB_STOP = { on: 0, off: -1 } as const;

/** The commands of the saved settings (ADR 0103). */
export const UI_SETTINGS_COMMAND = "ui_settings.get";
export const SET_INDEXER_MEMORY_COMMAND = "ui_settings.set_indexer_memory";
/** The key of the memory limit of one indexer in the effective settings, before its name. */
export const INDEXER_MEMORY_PREFIX = "level2.indexer_memory_mb.";
/** The general memory limit of an indexer in MB, which `0` follows. */
export const GENERAL_MEMORY_KEY = "level2.max_memory_mb";
/** The most MB the server accepts for one indexer (`MAX_INDEXER_MEMORY_MB`). */
export const INDEXER_MEMORY_MAX = 1_048_576;
/** Ids that tie the input of an indexer to its note. */
export const INDEXER_MEMORY_ID_PREFIX = "indexer-memory-";

/** The commands of the start with the login (ADR 0271). */
export const AUTOSTART_STATUS_COMMAND = "autostart.status";
export const AUTOSTART_SET_COMMAND = "autostart.set";

/** The commands of the log (ADR 0115). */
export const LOG_STATUS_COMMAND = "log.status";
export const LOG_SET_LEVEL_COMMAND = "log.set_level";
export const LOG_TAIL_COMMAND = "log.tail";
export const LOG_CLEAR_COMMAND = "log.clear";
export const LOG_OPEN_FOLDER_COMMAND = "log.open_folder";
/** How many of the last lines the panel shows, and how many "Copy log" copies. */
export const LOG_SHOWN_LINES = 8;
export const LOG_COPIED_LINES = 2000;
/** How often the last lines are read again while the tab is open, in milliseconds. */
export const LOG_REFRESH_MS = 3000;
/** The texts of the levels by their wire word. */
export const LOG_LEVEL_TEXTS: Record<string, MessageKey> = {
  off: I18N_KEYS.SETTINGS_LOG_LEVEL_OFF,
  warn: I18N_KEYS.SETTINGS_LOG_LEVEL_WARN,
  info: I18N_KEYS.SETTINGS_LOG_LEVEL_INFO,
  debug: I18N_KEYS.SETTINGS_LOG_LEVEL_DEBUG,
  trace: I18N_KEYS.SETTINGS_LOG_LEVEL_TRACE,
};
/** Seconds in a minute and in an hour, to say how long a level lasts. */
export const SECONDS_PER_MINUTE = 60;
export const MINUTES_PER_HOUR = 60;
/** The line break of the copied log. */
export const LOG_LINE_BREAK = "\n";

/** The code of a refused value (a key or kind the server does not accept). */
export const VALUE_REFUSED_CODE = "API-101";
/** What stands between the kind of a value and its default in the hint under the field. */
export const HINT_SEPARATOR = " · ";

/** The explanation of every parameter the dialog can change, by dotted key (ADR 0118). A test on the server checks that each editable key has a text. */
export const PARAMETER_TEXTS: Record<string, MessageKey> = {
  "scan.parse_timeout_ms": I18N_KEYS.PARAMETER_SCAN_PARSE_TIMEOUT_MS,
  "scan.max_workers": I18N_KEYS.PARAMETER_SCAN_MAX_WORKERS,
  "scan.max_source_mb": I18N_KEYS.PARAMETER_SCAN_MAX_SOURCE_MB,
  "scan.max_signature_chars": I18N_KEYS.PARAMETER_SCAN_MAX_SIGNATURE_CHARS,
  "scan.max_candidates": I18N_KEYS.PARAMETER_SCAN_MAX_CANDIDATES,
  "scan.max_memory_mb": I18N_KEYS.PARAMETER_SCAN_MAX_MEMORY_MB,
  "scan.max_left_out_listed": I18N_KEYS.PARAMETER_SCAN_MAX_LEFT_OUT_LISTED,
  "scan.max_scope_entries": I18N_KEYS.PARAMETER_SCAN_MAX_SCOPE_ENTRIES,
  "scan.max_tsconfig_depth": I18N_KEYS.PARAMETER_SCAN_MAX_TSCONFIG_DEPTH,
  "scan.overview_depth": I18N_KEYS.PARAMETER_SCAN_OVERVIEW_DEPTH,
  "scan.overview_max_folders": I18N_KEYS.PARAMETER_SCAN_OVERVIEW_MAX_FOLDERS,
  "conventions.max_function_lines": I18N_KEYS.PARAMETER_CONVENTIONS_MAX_FUNCTION_LINES,
  "conventions.test_folders": I18N_KEYS.PARAMETER_CONVENTIONS_TEST_FOLDERS,
  "conventions.test_patterns": I18N_KEYS.PARAMETER_CONVENTIONS_TEST_PATTERNS,
  "conventions.exempt_calls": I18N_KEYS.PARAMETER_CONVENTIONS_EXEMPT_CALLS,
  "conventions.allowed_numbers": I18N_KEYS.PARAMETER_CONVENTIONS_ALLOWED_NUMBERS,
  "conventions.allowed_strings": I18N_KEYS.PARAMETER_CONVENTIONS_ALLOWED_STRINGS,
  "conventions.max_cognitive_complexity": I18N_KEYS.PARAMETER_CONVENTIONS_MAX_COGNITIVE_COMPLEXITY,
  "conventions.max_parameters": I18N_KEYS.PARAMETER_CONVENTIONS_MAX_PARAMETERS,
  "conventions.max_constructor_parameters":
    I18N_KEYS.PARAMETER_CONVENTIONS_MAX_CONSTRUCTOR_PARAMETERS,
  "conventions.duplicate_similarity_percent":
    I18N_KEYS.PARAMETER_CONVENTIONS_DUPLICATE_SIMILARITY_PERCENT,
  "conventions.duplicate_min_lines": I18N_KEYS.PARAMETER_CONVENTIONS_DUPLICATE_MIN_LINES,
  "conventions.duplicate_max_owners": I18N_KEYS.PARAMETER_CONVENTIONS_DUPLICATE_MAX_OWNERS,
  "similarity.ngram_size": I18N_KEYS.PARAMETER_SIMILARITY_NGRAM_SIZE,
  "similarity.window_size": I18N_KEYS.PARAMETER_SIMILARITY_WINDOW_SIZE,
  "similarity.min_tokens": I18N_KEYS.PARAMETER_SIMILARITY_MIN_TOKENS,
  "export.max_references": I18N_KEYS.PARAMETER_EXPORT_MAX_REFERENCES,
  "metrics.cyclomatic_good_max": I18N_KEYS.PARAMETER_METRICS_CYCLOMATIC_GOOD_MAX,
  "metrics.cyclomatic_medium_max": I18N_KEYS.PARAMETER_METRICS_CYCLOMATIC_MEDIUM_MAX,
  "metrics.maintainability_good_min": I18N_KEYS.PARAMETER_METRICS_MAINTAINABILITY_GOOD_MIN,
  "metrics.maintainability_medium_min": I18N_KEYS.PARAMETER_METRICS_MAINTAINABILITY_MEDIUM_MIN,
  "metrics.instability_stable_max": I18N_KEYS.PARAMETER_METRICS_INSTABILITY_STABLE_MAX,
  "metrics.instability_medium_max": I18N_KEYS.PARAMETER_METRICS_INSTABILITY_MEDIUM_MAX,
  "mcp.default_limit": I18N_KEYS.PARAMETER_MCP_DEFAULT_LIMIT,
  "mcp.max_limit": I18N_KEYS.PARAMETER_MCP_MAX_LIMIT,
  "mcp.default_depth": I18N_KEYS.PARAMETER_MCP_DEFAULT_DEPTH,
  "mcp.max_depth": I18N_KEYS.PARAMETER_MCP_MAX_DEPTH,
  "mcp.default_similarity_percent": I18N_KEYS.PARAMETER_MCP_DEFAULT_SIMILARITY_PERCENT,
  "mcp.max_snippet_bytes": I18N_KEYS.PARAMETER_MCP_MAX_SNIPPET_BYTES,
  "mcp.context_items_short": I18N_KEYS.PARAMETER_MCP_CONTEXT_ITEMS_SHORT,
  "mcp.context_items_medium": I18N_KEYS.PARAMETER_MCP_CONTEXT_ITEMS_MEDIUM,
  "mcp.context_items_long": I18N_KEYS.PARAMETER_MCP_CONTEXT_ITEMS_LONG,
  "mcp_log.keep_days": I18N_KEYS.PARAMETER_MCP_LOG_KEEP_DAYS,
  "mcp_log.keep_count": I18N_KEYS.PARAMETER_MCP_LOG_KEEP_COUNT,
  "mcp_log.keep_mb": I18N_KEYS.PARAMETER_MCP_LOG_KEEP_MB,
  "scans.recent_count": I18N_KEYS.PARAMETER_SCANS_RECENT_COUNT,
  "scans.recent_max": I18N_KEYS.PARAMETER_SCANS_RECENT_MAX,
  "snapshots.warn_size_mb": I18N_KEYS.PARAMETER_SNAPSHOTS_WARN_SIZE_MB,
  "projects.stale_hint": I18N_KEYS.PARAMETER_PROJECTS_STALE_HINT,
  "watcher.debounce_ms": I18N_KEYS.PARAMETER_WATCHER_DEBOUNCE_MS,
  "watcher.max_wait_ms": I18N_KEYS.PARAMETER_WATCHER_MAX_WAIT_MS,
  "annotations.max_text_chars": I18N_KEYS.PARAMETER_ANNOTATIONS_MAX_TEXT_CHARS,
  "annotations.max_title_chars": I18N_KEYS.PARAMETER_ANNOTATIONS_MAX_TITLE_CHARS,
  "annotations.max_assignee_chars": I18N_KEYS.PARAMETER_ANNOTATIONS_MAX_ASSIGNEE_CHARS,
  "annotations.max_name_chars": I18N_KEYS.PARAMETER_ANNOTATIONS_MAX_NAME_CHARS,
  "annotations.max_parameter_chars": I18N_KEYS.PARAMETER_ANNOTATIONS_MAX_PARAMETER_CHARS,
  "annotations.max_parameters": I18N_KEYS.PARAMETER_ANNOTATIONS_MAX_PARAMETERS,
  "annotations.default_page_size": I18N_KEYS.PARAMETER_ANNOTATIONS_DEFAULT_PAGE_SIZE,
  "annotations.max_page_size": I18N_KEYS.PARAMETER_ANNOTATIONS_MAX_PAGE_SIZE,
  "graph.node_width": I18N_KEYS.PARAMETER_GRAPH_NODE_WIDTH,
  "graph.node_height": I18N_KEYS.PARAMETER_GRAPH_NODE_HEIGHT,
  "graph.rank_gap": I18N_KEYS.PARAMETER_GRAPH_RANK_GAP,
  "graph.node_gap": I18N_KEYS.PARAMETER_GRAPH_NODE_GAP,
  "graph.sweeps": I18N_KEYS.PARAMETER_GRAPH_SWEEPS,
  "graph.placement_passes": I18N_KEYS.PARAMETER_GRAPH_PLACEMENT_PASSES,
  "graph.row_boxes": I18N_KEYS.PARAMETER_GRAPH_ROW_BOXES,
  "graph.risk_min_incoming": I18N_KEYS.PARAMETER_GRAPH_RISK_MIN_INCOMING,
  "graph.risk_instability_gap": I18N_KEYS.PARAMETER_GRAPH_RISK_INSTABILITY_GAP,
  "graph.risk_max": I18N_KEYS.PARAMETER_GRAPH_RISK_MAX,
  "graph.max_modules": I18N_KEYS.PARAMETER_GRAPH_MAX_MODULES,
  "graph.max_files": I18N_KEYS.PARAMETER_GRAPH_MAX_FILES,
  "graph.suggest_max_layers": I18N_KEYS.PARAMETER_GRAPH_SUGGEST_MAX_LAYERS,
  "graph.max_places": I18N_KEYS.PARAMETER_GRAPH_MAX_PLACES,
  "compare.max_symbols": I18N_KEYS.PARAMETER_COMPARE_MAX_SYMBOLS,
  "compare.max_lines": I18N_KEYS.PARAMETER_COMPARE_MAX_LINES,
  "level2.timeout_seconds": I18N_KEYS.PARAMETER_LEVEL2_TIMEOUT_SECONDS,
  "level2.max_memory_mb": I18N_KEYS.PARAMETER_LEVEL2_MAX_MEMORY_MB,
  "level2.max_output_bytes": I18N_KEYS.PARAMETER_LEVEL2_MAX_OUTPUT_BYTES,
  "level2.max_index_bytes": I18N_KEYS.PARAMETER_LEVEL2_MAX_INDEX_BYTES,
  "level2.min_mapped": I18N_KEYS.PARAMETER_LEVEL2_MIN_MAPPED,
  "level2.min_project_uses": I18N_KEYS.PARAMETER_LEVEL2_MIN_PROJECT_USES,
  "level2.min_language_share": I18N_KEYS.PARAMETER_LEVEL2_MIN_LANGUAGE_SHARE,
  "level2.max_created_symbols": I18N_KEYS.PARAMETER_LEVEL2_MAX_CREATED_SYMBOLS,
  "level2.max_parallel_runs": I18N_KEYS.PARAMETER_LEVEL2_MAX_PARALLEL_RUNS,
  "budgets.cold_start_ms": I18N_KEYS.PARAMETER_BUDGETS_COLD_START_MS,
  "budgets.search_keystroke_ms": I18N_KEYS.PARAMETER_BUDGETS_SEARCH_KEYSTROKE_MS,
  "budgets.explorer_switch_ms": I18N_KEYS.PARAMETER_BUDGETS_EXPLORER_SWITCH_MS,
  "budgets.usages_query_ms": I18N_KEYS.PARAMETER_BUDGETS_USAGES_QUERY_MS,
  "budgets.graph_layout_ms": I18N_KEYS.PARAMETER_BUDGETS_GRAPH_LAYOUT_MS,
  "budgets.full_scan_100k_loc_ms": I18N_KEYS.PARAMETER_BUDGETS_FULL_SCAN_100K_LOC_MS,
  "budgets.incremental_rescan_ms": I18N_KEYS.PARAMETER_BUDGETS_INCREMENTAL_RESCAN_MS,
  "budgets.pack_load_ms": I18N_KEYS.PARAMETER_BUDGETS_PACK_LOAD_MS,
  "budgets.statistics_overview_ms": I18N_KEYS.PARAMETER_BUDGETS_STATISTICS_OVERVIEW_MS,
  "budgets.scan_compare_ms": I18N_KEYS.PARAMETER_BUDGETS_SCAN_COMPARE_MS,
  "budgets.patterns_find_ms": I18N_KEYS.PARAMETER_BUDGETS_PATTERNS_FIND_MS,
  "budgets.conventions_check_ms": I18N_KEYS.PARAMETER_BUDGETS_CONVENTIONS_CHECK_MS,
  "budgets.idle_cpu_percent": I18N_KEYS.PARAMETER_BUDGETS_IDLE_CPU_PERCENT,
  "budgets.memory_1m_loc_mb": I18N_KEYS.PARAMETER_BUDGETS_MEMORY_1M_LOC_MB,
  "budgets.regression_tolerance_percent": I18N_KEYS.PARAMETER_BUDGETS_REGRESSION_TOLERANCE_PERCENT,
  "explain.flow.max_nodes": I18N_KEYS.PARAMETER_EXPLAIN_FLOW_MAX_NODES,
  "compare.max_usages": I18N_KEYS.PARAMETER_COMPARE_MAX_USAGES,
  "compare.risk_many_callers": I18N_KEYS.PARAMETER_COMPARE_RISK_MANY_CALLERS,
  "compare.risk_soft_for_medium": I18N_KEYS.PARAMETER_COMPARE_RISK_SOFT_FOR_MEDIUM,
  "compare.metric_min_cc": I18N_KEYS.PARAMETER_COMPARE_METRIC_MIN_CC,
  "compare.metric_min_mi": I18N_KEYS.PARAMETER_COMPARE_METRIC_MIN_MI,
  "compare.metric_min_ce": I18N_KEYS.PARAMETER_COMPARE_METRIC_MIN_CE,
  "compare.metric_min_instability": I18N_KEYS.PARAMETER_COMPARE_METRIC_MIN_INSTABILITY,
  "compare.metric_loc_growth": I18N_KEYS.PARAMETER_COMPARE_METRIC_LOC_GROWTH,
  "compare.base_scan_max_files": I18N_KEYS.PARAMETER_COMPARE_BASE_SCAN_MAX_FILES,
  "compare.base_scan_max_entries": I18N_KEYS.PARAMETER_COMPARE_BASE_SCAN_MAX_ENTRIES,
  "compare.base_scan_max_bytes": I18N_KEYS.PARAMETER_COMPARE_BASE_SCAN_MAX_BYTES,
  "compare.base_scan_max_file_bytes": I18N_KEYS.PARAMETER_COMPARE_BASE_SCAN_MAX_FILE_BYTES,
  "compare.base_scan_max_depth": I18N_KEYS.PARAMETER_COMPARE_BASE_SCAN_MAX_DEPTH,
  "compare.base_scan_max_seconds": I18N_KEYS.PARAMETER_COMPARE_BASE_SCAN_MAX_SECONDS,
  "compare.base_scan_per_hour": I18N_KEYS.PARAMETER_COMPARE_BASE_SCAN_PER_HOUR,
  "compare.base_fetch_seconds": I18N_KEYS.PARAMETER_COMPARE_BASE_FETCH_SECONDS,
  "compare.base_fetch_max_bytes": I18N_KEYS.PARAMETER_COMPARE_BASE_FETCH_MAX_BYTES,
  "compare.base_snapshots_kept": I18N_KEYS.PARAMETER_COMPARE_BASE_SNAPSHOTS_KEPT,
  "work.enabled": I18N_KEYS.PARAMETER_WORK_ENABLED,
  "work.poll_seconds": I18N_KEYS.PARAMETER_WORK_POLL_SECONDS,
  "work.max_refs": I18N_KEYS.PARAMETER_WORK_MAX_REFS,
  "work.max_ref_list_bytes": I18N_KEYS.PARAMETER_WORK_MAX_REF_LIST_BYTES,
  "work.fetch_depth": I18N_KEYS.PARAMETER_WORK_FETCH_DEPTH,
  "work.fetch_max_bytes": I18N_KEYS.PARAMETER_WORK_FETCH_MAX_BYTES,
  "work.fetch_seconds": I18N_KEYS.PARAMETER_WORK_FETCH_SECONDS,
  "work.max_branches": I18N_KEYS.PARAMETER_WORK_MAX_BRANCHES,
  "work.scans_per_hour": I18N_KEYS.PARAMETER_WORK_SCANS_PER_HOUR,
  "work.machine_polls_parallel": I18N_KEYS.PARAMETER_WORK_MACHINE_POLLS_PARALLEL,
  "work.machine_scans_per_hour": I18N_KEYS.PARAMETER_WORK_MACHINE_SCANS_PER_HOUR,
  "work.states_kept": I18N_KEYS.PARAMETER_WORK_STATES_KEPT,
  "work.keep_days_after_merge": I18N_KEYS.PARAMETER_WORK_KEEP_DAYS_AFTER_MERGE,
  "work.copy_name_chars": I18N_KEYS.PARAMETER_WORK_COPY_NAME_CHARS,
  "work.copy_items": I18N_KEYS.PARAMETER_WORK_COPY_ITEMS,
  "work.copy_chars": I18N_KEYS.PARAMETER_WORK_COPY_CHARS,
  "work.env_depth": I18N_KEYS.PARAMETER_WORK_ENV_DEPTH,
  "work.plan_chars": I18N_KEYS.PARAMETER_WORK_PLAN_CHARS,
  "work.plan_writes_per_hour": I18N_KEYS.PARAMETER_WORK_PLAN_WRITES_PER_HOUR,
  "work.task_file_bytes": I18N_KEYS.PARAMETER_WORK_TASK_FILE_BYTES,
  "work.folder_roots": I18N_KEYS.PARAMETER_WORK_FOLDER_ROOTS,
  "keys.max_files": I18N_KEYS.PARAMETER_KEYS_MAX_FILES,
  "keys.max_file_kb": I18N_KEYS.PARAMETER_KEYS_MAX_FILE_KB,
  "keys.max_depth": I18N_KEYS.PARAMETER_KEYS_MAX_DEPTH,
};

/** Ids of the commands of the sign-in with a device code (crates/app/src/ui_commands/consts.rs). */
export const LOGIN_COMMAND = {
  start: "credentials.login_start",
  list: "credentials.login_list",
  cancel: "credentials.login_cancel",
} as const;
/** How often the page asks where the waiting sign-ins stand. */
export const LOGIN_POLL_MS = 2000;
/** How often the countdown of a code is redrawn. */
export const LOGIN_TICK_MS = 1000;
/** The platforms of the sign-in, as the command names them. */
export const LOGIN_PROVIDER = { github: "github", gitlab: "gitlab" } as const;
/** The states of a sign-in, as the command names them. */
export const LOGIN_STATE = {
  waiting: "waiting",
  done: "done",
  failed: "failed",
  cancelled: "cancelled",
} as const;
/** The page of a code is only offered as a link if it is an HTTPS address. */
export const LOGIN_LINK_PREFIX = "https://";
export const LOGIN_DIALOG_TITLE_ID = "login-dialog-title";
export const LOGIN_NAME_FIELD_ID = "login-name";
export const LOGIN_CLIENT_FIELD_ID = "login-client-id";
export const LOGIN_HOST_FIELD_ID = "login-host";
/** Milliseconds in a second, for the countdown of a code. */
export const MS_PER_SECOND = 1000;
/** The width of the seconds in the countdown of a code. */
export const COUNTDOWN_PAD = 2;

/** The parts of the address that hold the sort of the two tables, each its own (ADR 0157). */
export const SORT_KEY = {
  parameters: "sort-parameters",
  indexers: "sort-indexers",
  editors: "sort-editors",
} as const;

/** The role of a tab in the tab bar of the settings. */
export const TAB_ROLE = "tab";

/** A text of digits only: a whole number of megabytes. */
export const WHOLE_NUMBER = /^\d+$/;

/** The settings that are a number of megabytes of memory; the dialog warns about a value above the
 * installed memory (#1212). */
export const MEMORY_LIMIT_KEYS: readonly string[] = ["scan.max_memory_mb", GENERAL_MEMORY_KEY];

/** The name of the radio group of the providers of the AI explanation. */
/** The hosts that count as this computer in the address of a local model (as the server checks). */
export const LOOPBACK_HOST = /^(localhost|127(\.\d{1,3}){3}|\[::1\])$/i;
/** The shortest and the longest wait for the answer of the AI that the server takes (seconds). */
export const AI_TIMEOUT_MIN = 5;
export const AI_TIMEOUT_MAX = 3600;
export const AI_TOKENS_MIN = 256;
export const AI_TOKENS_MAX = 32000;
/** The providers that can be chosen, with their texts. */
export const AI_PROVIDERS = [
  {
    provider: AI_PROVIDER.anthropic,
    title: I18N_KEYS.SETTINGS_AI_ANTHROPIC,
    note: I18N_KEYS.SETTINGS_AI_ANTHROPIC_NOTE,
  },
  {
    provider: AI_PROVIDER.local,
    title: I18N_KEYS.SETTINGS_AI_LOCAL,
    note: I18N_KEYS.SETTINGS_AI_LOCAL_NOTE,
  },
] as const;

/** The type of the field that picks a colour. */
export const COLOR_FIELD_TYPE = "color";
/** What the colour field shows for a language that has no chosen colour yet. */
export const DEFAULT_COLOR_SWATCH = "#6b7280";

/** The commands of the connected editors (ADR 0261, decision 4). */
export const EDITORS_LIST_COMMAND = "editors.list";
export const EDITORS_PAIRING_COMMAND = "editors.pairing_start";
export const EDITORS_REVOKE_COMMAND = "editors.revoke";
/** How often the list is read again while a pairing code is shown, in milliseconds, so a newly
 * paired editor appears without a reload. */
export const EDITORS_POLL_MS = 3000;
/** The code is shown in two groups of this many characters, joined by `CODE_JOINER`. */
export const CODE_GROUP = 4;
export const CODE_JOINER = "-";
/** The countdown ticks once a second; the pad character of the seconds. */
export const COUNTDOWN_TICK_MS = 1000;
export const DIGIT_PAD = "0";
/** The columns of the table of connected editors and the key their widths are kept under. */
export const EDITORS_TABLE_KEY = "editors";
export const EDITOR_COLUMN = {
  name: "name",
  host: "host",
  created: "created",
  lastUsed: "last-used",
} as const;
export const EDITOR_COLUMNS = [
  { id: EDITOR_COLUMN.name, label: I18N_KEYS.SETTINGS_EDITORS_COLUMN_EDITOR },
  { id: EDITOR_COLUMN.host, label: I18N_KEYS.SETTINGS_EDITORS_COLUMN_HOST },
  { id: EDITOR_COLUMN.created, label: I18N_KEYS.SETTINGS_EDITORS_COLUMN_CREATED },
  { id: EDITOR_COLUMN.lastUsed, label: I18N_KEYS.SETTINGS_EDITORS_COLUMN_LAST_USED },
] as const;
/** Id that ties the dialog of the question to its heading. */
export const EDITOR_REVOKE_TITLE_ID = "editor-revoke-title";

/** The licence texts of the packages inside the program (ADR 0264): a file of the UI folder. */
export const THIRD_PARTY_URL = "/third-party/licenses.json";
/** The version of that file that this screen reads. */
export const THIRD_PARTY_SCHEMA = 1;
/** Name of the file that "Save as file" offers. */
export const THIRD_PARTY_FILE_NAME = "THIRD-PARTY-NOTICES.txt";
/** The id of the search field of that tab. */
export const THIRD_PARTY_SEARCH_ID = "third-party-search";
/** The media type of that file, the tag of the link that starts its download, and the width of the line between two texts. */
export const NOTICE_MEDIA_TYPE = "text/plain;charset=utf-8";
export const ANCHOR_TAG = "a";
export const NOTICE_RULE = "=".repeat(72);
/** Line break, blank line, the separator of names and the line that names a holder, for the notices file. */
export const LINE_BREAK = "\n";
export const PARAGRAPH_BREAK = "\n\n";
export const NAME_SEPARATOR = ", ";
export const COPYRIGHT_LINE = /copyright/i;
/** How long the address of the download stays valid, so that the browser can start it. */
export const REVOKE_DELAY_MS = 1000;
