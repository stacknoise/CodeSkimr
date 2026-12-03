import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import type { SortState } from "../../shared/table/sort";

/** Ids of the commands of the screen and the tab (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  list: "mcp_log.list",
  clear: "mcp_log.clear",
  settings: "mcp_log.settings",
  settingsSet: "mcp_log.settings_set",
} as const;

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

/** The key under which the width of the side panel is remembered. */
export const PANEL_PANE_KEY = "mcplog.panel";
