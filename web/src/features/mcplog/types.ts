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
  /** Why the call failed, without any value of the caller (#2249). */
  reason?: string | null;
  /** Whether an answer is stored for the call (ADR 0273). */
  has_answer: boolean;
}

/** The answer of `mcp_log.answer`: the stored text of one call, `null` if it has none. */
export interface McpAnswerOut {
  schema: number;
  id: number;
  text: string | null;
  /** The stored text was cut at the limit. */
  cut: boolean;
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
  /** `keep` if the answers of new calls are stored, else `discard` (ADR 0273). */
  answers: string;
  levels: string[];
  rows: number;
  bytes: number;
  keep_ms: number;
  keep_count: number;
  keep_bytes: number;
}

/** What the filter above the table asks for. */
export interface McpFilter {
  /** The name of the client, without its version. */
  client: string;
  /** The version of the client. */
  version: string;
  tool: string;
  project: string;
  errorsOnly: boolean;
  search: string;
}

/** One tool in the answer of `mcp_log.stats`. */
export interface McpToolUsage {
  tool: string;
  calls: number;
  errors: number;
  response_bytes: number;
  median_bytes: number;
  high_bytes: number;
  median_duration_ms: number;
}

/** One session in the answer of `mcp_log.stats`. */
export interface McpSessionUsage {
  client: string;
  project: number | null;
  first_ms: number;
  last_ms: number;
  calls: number;
  errors: number;
  response_bytes: number;
  tools: number;
}

/** The answer of `mcp_log.stats`: counts and sizes, no symbol, parameter or answer text. */
export interface McpStats {
  schema: number;
  calls: number;
  errors: number;
  error_per_mille: number;
  response_bytes: number;
  approx_tokens: number;
  sessions_total: number;
  median_calls_per_session: number;
  sessions: McpSessionUsage[];
  tools: McpToolUsage[];
  never_called: string[];
  tools_offered: number;
  tool_list_bytes: number;
  tool_list_approx_tokens: number;
}

/** What the filter of the usage asks for. */
export interface UsageFilter {
  client: string;
  tool: string;
  errorsOnly: boolean;
}

/** One text of the answer of `agent_setup.get`: the file it belongs into, its format and the text. */
export interface SetupPart {
  id: string;
  file: string;
  format: string;
  content: string;
}

/** The answer of `agent_setup.get`. */
export interface AgentSetup {
  parts: SetupPart[];
}
