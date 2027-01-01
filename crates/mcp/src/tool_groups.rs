//! The group of every MCP tool (ADR 0295). A tool without a group does not build: the test
//! compares this table with the tool list.

use codeskimr_application::mcp_tools::GroupedTool;
use codeskimr_domain::ToolGroup;

use crate::consts;

/// Every tool with its group. A new tool belongs here, in exactly one group.
pub const GROUPED_TOOLS: &[GroupedTool] = &[
    GroupedTool {
        name: consts::TOOL_SEARCH_SYMBOLS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_SYMBOL,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_PROJECT,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_CONTEXT,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_FIND_USAGES,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_FIND_PATH,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_FIND_SIMILAR_CODE,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_FIND_CONSTANTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_FIND_PATTERNS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_FIND_REACHABLE,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_FIND_TESTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_TRACE_TO_CODE,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_FIND_UNUSED,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_IMPACT_OF_CHANGE,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_IMPACT_OF_DIFF,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_PREVIEW_RENAME,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_LIST_SNAPSHOTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_LIST_ANNOTATIONS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_BRIDGES,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_ARCHITECTURE,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_DEPENDENCIES,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_DRIFT,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_FIND_COUPLING,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_HOTSPOTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_REVIEW,
        group: ToolGroup::ReviewChanges,
    },
    GroupedTool {
        name: consts::TOOL_GET_ALERTS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_INSTRUCTIONS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_LIST_INSTRUCTIONS,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_GET_INSTRUCTION,
        group: ToolGroup::SearchRead,
    },
    GroupedTool {
        name: consts::TOOL_CHECK_CONVENTIONS,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: consts::TOOL_CHECK_RULES,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: consts::TOOL_VERIFY_CHANGE,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: consts::TOOL_FIND_SYNTAX_ERRORS,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: consts::TOOL_RESCAN,
        group: ToolGroup::CheckScan,
    },
    GroupedTool {
        name: consts::TOOL_WRITE_INSTRUCTION,
        group: ToolGroup::WriteInstructions,
    },
    GroupedTool {
        name: consts::TOOL_EDIT_ARCHITECTURE,
        group: ToolGroup::WriteArchitecture,
    },
    GroupedTool {
        name: consts::TOOL_SYNC_EXPLANATIONS,
        group: ToolGroup::WriteExplanations,
    },
    GroupedTool {
        name: consts::TOOL_SUBMIT_PLAN,
        group: ToolGroup::Work,
    },
    GroupedTool {
        name: consts::TOOL_GET_WORK_FEEDBACK,
        group: ToolGroup::Work,
    },
];

#[cfg(test)]
#[path = "tool_groups_tests.rs"]
mod tests;
