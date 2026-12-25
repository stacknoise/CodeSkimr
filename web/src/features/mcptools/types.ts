/** One tool in the answer of `mcp_tools.app_get` and `mcp_tools.app_set` (`ToolOut`). */
export interface ToolState {
  name: string;
  on: boolean;
  /** What the tool adds to the list an agent reads, in characters of JSON. */
  chars?: number;
  /** Set where the tool cannot be changed here, for instance because the app switched it off. */
  locked?: boolean;
  /** A writing tool that the project switched on but whose older switch is still off. */
  older_off?: boolean;
}

/** One group of tools (`GroupOut`). */
export interface ToolGroupState {
  group: string;
  writes: boolean;
  tools: ToolState[];
}

/** The answer of the commands of the switches (`McpToolsOut`). */
export interface McpTools {
  groups: ToolGroupState[];
}

/** The answer of the commands of a project (`McpToolsProjectOut`): `own` is `false` while the
 * project follows the app. */
export interface ProjectMcpTools extends McpTools {
  own: boolean;
}
