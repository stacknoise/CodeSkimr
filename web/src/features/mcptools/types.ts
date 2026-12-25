/** One tool in the answer of `mcp_tools.app_get` and `mcp_tools.app_set` (`ToolOut`). */
export interface ToolState {
  name: string;
  on: boolean;
  /** Set where the tool cannot be changed here, for instance because the app switched it off. */
  locked?: boolean;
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
