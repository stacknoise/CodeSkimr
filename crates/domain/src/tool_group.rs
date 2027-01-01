//! The groups that the MCP tools belong to (ADR 0295). The switches of the app and of a project
//! are shown by group, but every tool has a switch of its own.

use crate::consts::{
    TOOL_GROUP_CHECK_SCAN, TOOL_GROUP_RELEASES, TOOL_GROUP_REVIEW_CHANGES, TOOL_GROUP_SEARCH_READ,
    TOOL_GROUP_WORK, TOOL_GROUP_WRITE_ARCHITECTURE, TOOL_GROUP_WRITE_EXPLANATIONS,
    TOOL_GROUP_WRITE_INSTRUCTIONS,
};
use crate::vocabulary::labeled_enum;

labeled_enum!(
    /// The group of an MCP tool. A tool belongs to exactly one group.
    ToolGroup {
        /// Searching and reading the index. The group as a whole cannot be switched off.
        SearchRead => TOOL_GROUP_SEARCH_READ,
        /// Checking conventions and rules, verifying a change and scanning.
        CheckScan => TOOL_GROUP_CHECK_SCAN,
        /// Reviewing the changes of a project (ADR 0291).
        ReviewChanges => TOOL_GROUP_REVIEW_CHANGES,
        /// Reading releases (ADR 0290).
        Releases => TOOL_GROUP_RELEASES,
        /// Writing layers and rules (ADR 0188).
        WriteArchitecture => TOOL_GROUP_WRITE_ARCHITECTURE,
        /// Writing instructions (ADR 0153).
        WriteInstructions => TOOL_GROUP_WRITE_INSTRUCTIONS,
        /// Writing explanations of symbols (ADR 0292).
        WriteExplanations => TOOL_GROUP_WRITE_EXPLANATIONS,
        /// Handing in the plan of a work and reading the answer of the person (ADR 0317).
        Work => TOOL_GROUP_WORK,
    }
);

impl ToolGroup {
    /// Whether the tools of the group change something. A writing tool is off in a project until a
    /// person switches it on there; the app never passes its value on (ADR 0295).
    #[must_use]
    pub const fn writes(self) -> bool {
        matches!(
            self,
            Self::WriteArchitecture
                | Self::WriteInstructions
                | Self::WriteExplanations
                | Self::Work
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_the_four_writing_groups_write() {
        let writing: Vec<_> = ToolGroup::ALL
            .iter()
            .filter(|group| group.writes())
            .collect();
        assert_eq!(writing.len(), 4);
        assert!(!ToolGroup::SearchRead.writes());
    }

    #[test]
    fn a_label_reads_back_as_its_group() {
        for group in ToolGroup::ALL {
            assert_eq!(group.label().parse::<ToolGroup>(), Ok(*group));
        }
    }
}
