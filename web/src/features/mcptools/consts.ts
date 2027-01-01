import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";

/** Ids of the commands of the switches of the tools (crates/screens/src/consts.rs). */
export const COMMAND = {
  appGet: "mcp_tools.app_get",
  appSet: "mcp_tools.app_set",
  projectGet: "mcp_tools.project_get",
  projectSet: "mcp_tools.project_set",
  projectReset: "mcp_tools.project_reset",
} as const;

/** The tool that gives an agent the rules of a project; it can never be switched off. */
export const RULES_TOOL = "get_instructions";

/** The group that cannot be switched off as a whole: agents always need to read. */
export const ALWAYS_ON_GROUP = "search_read";

/** The words of the groups, by the word the server uses. */
export const GROUP_LABELS: Readonly<Record<string, MessageKey>> = {
  search_read: I18N_KEYS.MCP_TOOLS_GROUP_SEARCH_READ,
  check_scan: I18N_KEYS.MCP_TOOLS_GROUP_CHECK_SCAN,
  review_changes: I18N_KEYS.MCP_TOOLS_GROUP_REVIEW_CHANGES,
  releases: I18N_KEYS.MCP_TOOLS_GROUP_RELEASES,
  write_architecture: I18N_KEYS.MCP_TOOLS_GROUP_WRITE_ARCHITECTURE,
  write_instructions: I18N_KEYS.MCP_TOOLS_GROUP_WRITE_INSTRUCTIONS,
  write_explanations: I18N_KEYS.MCP_TOOLS_GROUP_WRITE_EXPLANATIONS,
  work: I18N_KEYS.MCP_TOOLS_GROUP_WORK,
};

/** Between the names of tools in a line of the preview. */
export const TOOL_NAME_SEPARATOR = ", ";
