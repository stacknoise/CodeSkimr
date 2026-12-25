import { createSignal } from "solid-js";
import { MCP_TAB, type McpTab } from "./consts";

const [tab, setTab] = createSignal<McpTab>(MCP_TAB.mcp);

/** The tab of the MCP settings that is shown; shared so that another page can open one. */
export const mcpTab = tab;

/** Shows a tab of the MCP settings. */
export function showMcpTab(next: McpTab): void {
  setTab(next);
}
