//! Which tools a server offers (ADR 0241): all of them, or the few that an agent uses in every
//! task. A profile only takes tools away. It never adds one and never changes who may call a
//! tool: a tool that is not in the profile is not in the list and answers as an unknown tool.

use crate::consts::CORE_TOOLS;

/// The set of tools a server offers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ToolProfile {
    /// Every tool (the default).
    #[default]
    All,
    /// The tools of [`CORE_TOOLS`]: a short tool list for the start of every conversation.
    Core,
}

impl ToolProfile {
    /// Whether the profile offers the tool `name`.
    #[must_use]
    pub fn offers(self, name: &str) -> bool {
        match self {
            Self::All => true,
            Self::Core => CORE_TOOLS.contains(&name),
        }
    }
}

#[cfg(test)]
#[path = "profile_tests.rs"]
mod tests;
