/** One recorded call (`mcp_log.list`). */
export interface McpCall {
  id: number;
  at_ms: number;
  client: string;
  transport: string;
  tool: string;
  project: number | null;
  symbol: string | null;
  params: unknown;
  duration_ms: number;
  response_bytes: number;
  result_count: number | null;
  snapshot: number | null;
  code: string | null;
}

/** The answer of `mcp_log.list`. */
export interface McpLogOut {
  schema: number;
  /** The calls in the order of the sort, cut at the limit. */
  calls: McpCall[];
  /** How many calls match the filter, before the cut. */
  matching: number;
  /** The clients, tools and projects of the whole log, for the dropdowns of the filter. */
  clients: string[];
  tools: string[];
  projects: number[];
}

/** The values the dropdowns of the filter offer. */
export interface McpChoices {
  clients: readonly string[];
  tools: readonly string[];
  projects: readonly number[];
}

/** The answer of `mcp_log.settings` and `mcp_log.settings_set`. */
export interface McpSettings {
  schema: number;
  enabled: boolean;
  stdio: boolean;
  http: boolean;
  level: string;
  levels: string[];
  rows: number;
  bytes: number;
  keep_ms: number;
  keep_count: number;
  keep_bytes: number;
}

/** What the filter above the table asks for. */
export interface McpFilter {
  client: string;
  tool: string;
  project: string;
  errorsOnly: boolean;
  search: string;
}
