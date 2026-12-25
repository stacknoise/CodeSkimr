import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import type { SortState } from "../../shared/table/sort";

/** Ids of the commands of the screen and the tab (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  list: "mcp_log.list",
  answer: "mcp_log.answer",
  clear: "mcp_log.clear",
  settings: "mcp_log.settings",
  settingsSet: "mcp_log.settings_set",
  stats: "mcp_log.stats",
} as const;

/** The values of `answers` of the settings (crates/application/src/consts.rs). */
export const ANSWERS = { keep: "keep", discard: "discard" } as const;

/** Id of the command of the tab "Set up an agent" of the MCP settings (ADR 0248). */
export const AGENT_SETUP_COMMAND = "agent_setup.get";

/** The key under which the column widths of the table of calls are kept. */
export const MCP_LOG_TABLE_KEY = "mcp-log";

/** How many calls one read asks for (the server allows 1000). */
export const READ_LIMIT = 1000;
/** The time between two reads while the log is live (ADR 0131). */
export const POLL_MS = 2000;

/** The columns of the table of calls. */
export const COLUMN = {
  time: "time",
  client: "client",
  version: "version",
  tool: "tool",
  project: "project",
  symbol: "symbol",
  duration: "duration",
  size: "size",
  results: "results",
  status: "status",
} as const;
export type Column = (typeof COLUMN)[keyof typeof COLUMN];
/** The columns in their order. */
export const COLUMNS: readonly Column[] = [
  COLUMN.time,
  COLUMN.client,
  COLUMN.version,
  COLUMN.tool,
  COLUMN.project,
  COLUMN.symbol,
  COLUMN.duration,
  COLUMN.size,
  COLUMN.results,
  COLUMN.status,
];
/** The heads of the table: the column, its text and whether it holds numbers. */
export const COLUMN_HEADS = [
  { id: COLUMN.time, label: I18N_KEYS.MCP_LOG_COL_TIME, number: true },
  { id: COLUMN.client, label: I18N_KEYS.MCP_LOG_COL_CLIENT, number: false },
  { id: COLUMN.version, label: I18N_KEYS.MCP_LOG_COL_VERSION, number: false },
  { id: COLUMN.tool, label: I18N_KEYS.MCP_LOG_COL_TOOL, number: false },
  { id: COLUMN.project, label: I18N_KEYS.MCP_LOG_COL_PROJECT, number: false },
  { id: COLUMN.symbol, label: I18N_KEYS.MCP_LOG_COL_SYMBOL, number: false },
  { id: COLUMN.duration, label: I18N_KEYS.MCP_LOG_COL_DURATION, number: true },
  { id: COLUMN.size, label: I18N_KEYS.MCP_LOG_COL_SIZE, number: true },
  { id: COLUMN.results, label: I18N_KEYS.MCP_LOG_COL_RESULTS, number: true },
  { id: COLUMN.status, label: I18N_KEYS.MCP_LOG_COL_STATUS, number: false },
] as const;
/** The newest call first. */
export const DEFAULT_SORT: SortState | null = null;

/** The text of a client holds name and version in one field, so both columns sort by it. */
export const SORT_COLUMN_OF: Readonly<Record<string, string>> = { [COLUMN.version]: COLUMN.client };
/** What separates the name of a client from its version in the stored text. */
export const CLIENT_SEPARATOR = " ";
/** A version starts with a digit. */
export const VERSION_START = /^\d/;

/** The value of the choice "all" of a filter. */
export const ALL = "";

/** The levels of the log, in the order of the settings (ADR 0131), with their words. */
export const LEVELS = [
  {
    id: "off",
    label: I18N_KEYS.MCP_SETTINGS_LEVEL_OFF,
    hint: I18N_KEYS.MCP_SETTINGS_LEVEL_OFF_HINT,
  },
  {
    id: "metadata",
    label: I18N_KEYS.MCP_SETTINGS_LEVEL_METADATA,
    hint: I18N_KEYS.MCP_SETTINGS_LEVEL_METADATA_HINT,
  },
  {
    id: "params_short",
    label: I18N_KEYS.MCP_SETTINGS_LEVEL_PARAMS_SHORT,
    hint: I18N_KEYS.MCP_SETTINGS_LEVEL_PARAMS_SHORT_HINT,
  },
  {
    id: "params_full",
    label: I18N_KEYS.MCP_SETTINGS_LEVEL_PARAMS_FULL,
    hint: I18N_KEYS.MCP_SETTINGS_LEVEL_PARAMS_FULL_HINT,
  },
] as const;

/** The words of the way a call came. */
export const TRANSPORT_LABELS: Record<string, MessageKey> = {
  stdio: I18N_KEYS.MCP_LOG_TRANSPORT_STDIO,
  http: I18N_KEYS.MCP_LOG_TRANSPORT_HTTP,
};

/** The name of the file of the export and its type. */
export const EXPORT_FILE = "mcp-log.json";
export const EXPORT_TYPE = "application/json";
/** Spaces of one level of the shown and exported JSON. */
export const JSON_INDENT = 2;
/** The name of the file the highlighting takes the language from. */
export const JSON_PATH = "params.json";

/** Milliseconds of a day, to tell the days of the retention. */
export const DAY_MS = 86_400_000;
/** The id of the field of the search. */
export const SEARCH_ID = "mcp-log-search";
/** The element that carries the download of the export. */
export const LINK_TAG = "a";
/** The level that keeps the parameters as they came; choosing it asks first. */
export const LEVEL_FULL = "params_full";

/** The id of the title of the dialog of one call (the dialog points to it). */
export const DETAIL_TITLE_ID = "mcp-log-detail-title";

/** The views of the screen. */
export const VIEW = { calls: "calls", usage: "usage" } as const;
export type View = (typeof VIEW)[keyof typeof VIEW];
/** The two tabs of the MCP settings: setting MCP up and setting an agent up. */
export const MCP_TAB = { mcp: "mcp", agent: "agent", tools: "tools" } as const;
export type McpTab = (typeof MCP_TAB)[keyof typeof MCP_TAB];
/** The prefix of the ids of the buttons of the tabs of the MCP settings. */
export const MCP_TAB_PREFIX = "mcp-settings-tab-";
/** The prefix of the ids of the buttons of the tabs. */
export const VIEW_TAB_PREFIX = "mcp-log-view-";

/** Parts of a thousand that make one percent: the share of failed calls comes in thousandths. */
export const PER_MILLE_PER_PERCENT = 10;
/** How many decimals the share of failed calls has. */
export const PERCENT_DECIMALS = 1;

/** The keys under which the widths of the tables of the usage are kept. */
export const USAGE_TOOLS_TABLE_KEY = "mcp-usage-tools";
export const USAGE_SESSIONS_TABLE_KEY = "mcp-usage-sessions";
/** The keys of the address under which the sorts of the tables of the usage are kept. */
export const USAGE_TOOLS_SORT_KEY = "toolsort";
export const USAGE_SESSIONS_SORT_KEY = "sessionsort";

/** The columns of the table of tools: the id, the text and whether it holds numbers. */
export const USAGE_TOOL_HEADS = [
  { id: "tool", label: I18N_KEYS.MCP_USAGE_COL_TOOL, number: false },
  { id: "calls", label: I18N_KEYS.MCP_USAGE_COL_CALLS, number: true },
  { id: "errors", label: I18N_KEYS.MCP_USAGE_COL_ERRORS, number: true },
  { id: "median_bytes", label: I18N_KEYS.MCP_USAGE_COL_MEDIAN, number: true },
  { id: "high_bytes", label: I18N_KEYS.MCP_USAGE_COL_HIGH, number: true },
  { id: "median_duration_ms", label: I18N_KEYS.MCP_USAGE_COL_DURATION, number: true },
] as const;
/** The columns of the table of sessions. */
export const USAGE_SESSION_HEADS = [
  { id: "client", label: I18N_KEYS.MCP_USAGE_COL_CLIENT, number: false },
  { id: "project", label: I18N_KEYS.MCP_USAGE_COL_PROJECT, number: false },
  { id: "first_ms", label: I18N_KEYS.MCP_USAGE_COL_STARTED, number: true },
  { id: "calls", label: I18N_KEYS.MCP_USAGE_COL_CALLS, number: true },
  { id: "errors", label: I18N_KEYS.MCP_USAGE_COL_ERRORS, number: true },
  { id: "response_bytes", label: I18N_KEYS.MCP_USAGE_COL_SIZE, number: true },
  { id: "tools", label: I18N_KEYS.MCP_USAGE_COL_TOOLS, number: true },
] as const;

/** The id of the column of the projects in the table of sessions. */
export const SESSION_PROJECT_COLUMN = "project";
/** Separates the names of the tools that nobody called. */
export const NAME_SEPARATOR = ", ";
