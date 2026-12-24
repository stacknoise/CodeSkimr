//! The group of every MCP tool (ADR 0295). A tool without a group does not build: the test
//! compares this table with the tool list.

use codeskimr_application::mcp_tools::GroupedTool;
use codeskimr_domain::ToolGroup;

use crate::consts::{
    TOOL_CHECK_CONVENTIONS, TOOL_CHECK_RULES, TOOL_EDIT_ARCHITECTURE, TOOL_FIND_CONSTANTS,
    TOOL_FIND_COUPLING, TOOL_FIND_PATH, TOOL_FIND_PATTERNS, TOOL_FIND_REACHABLE,
    TOOL_FIND_SIMILAR_CODE, TOOL_FIND_SYNTAX_ERRORS, TOOL_FIND_TESTS, TOOL_FIND_UNUSED,
    TOOL_FIND_USAGES, TOOL_GET_ALERTS, TOOL_GET_ARCHITECTURE, TOOL_GET_BRIDGES, TOOL_GET_CONTEXT,
    TOOL_GET_DEPENDENCIES, TOOL_GET_DRIFT, TOOL_GET_HOTSPOTS, TOOL_GET_INSTRUCTION,
    TOOL_GET_INSTRUCTIONS, TOOL_GET_PROJECT, TOOL_GET_SYMBOL, TOOL_IMPACT_OF_CHANGE,
    TOOL_IMPACT_OF_DIFF, TOOL_LIST_ANNOTATIONS, TOOL_LIST_INSTRUCTIONS, TOOL_LIST_SNAPSHOTS,
    TOOL_PREVIEW_RENAME, TOOL_RESCAN, TOOL_SEARCH_SYMBOLS, TOOL_SYNC_EXPLANATIONS,
    TOOL_VERIFY_CHANGE, TOOL_WRITE_INSTRUCTION,
};

/// Every tool with its group. A new tool belongs here, in exactly one group.
pub const GROUPED_TOOLS: [GroupedTool; 35] = [
    GroupedTool {
        name: TOOL_SEARCH_SYMBOLS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_SYMBOL,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_PROJECT,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_CONTEXT,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_FIND_USAGES,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_FIND_PATH,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_FIND_SIMILAR_CODE,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_FIND_CONSTANTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_FIND_PATTERNS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_FIND_REACHABLE,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_FIND_TESTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_FIND_UNUSED,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_IMPACT_OF_CHANGE,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_IMPACT_OF_DIFF,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_PREVIEW_RENAME,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_LIST_SNAPSHOTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_LIST_ANNOTATIONS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_BRIDGES,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_ARCHITECTURE,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_DEPENDENCIES,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_DRIFT,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_FIND_COUPLING,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_HOTSPOTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_ALERTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_INSTRUCTIONS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_LIST_INSTRUCTIONS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_GET_INSTRUCTION,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: TOOL_CHECK_CONVENTIONS,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: TOOL_CHECK_RULES,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: TOOL_VERIFY_CHANGE,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: TOOL_FIND_SYNTAX_ERRORS,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: TOOL_RESCAN,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: TOOL_WRITE_INSTRUCTION,
        group: ToolGroup::WriteInstructions,
    },
    GroupedTool {
        name: TOOL_EDIT_ARCHITECTURE,
        group: ToolGroup::WriteArchitecture,
    },
    GroupedTool {
        name: TOOL_SYNC_EXPLANATIONS,
        group: ToolGroup::WriteExplanations,
    },
];

#[cfg(test)]
#[path = "tool_groups_tests.rs"]
mod tests;
