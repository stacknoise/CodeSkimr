//! The settings of the Git history of a project (ADR 0263): the switch that is off by default, how
//! far back the history is read and how the authors are shown.
//!
//! The history holds personal data (author addresses, names), so every setting here errs on the
//! side of keeping it out of reach: the switch is off, and a name leaves the user interface only
//! if the project allows it.

use crate::consts::{
    AUTHOR_DISPLAY_INITIALS, AUTHOR_DISPLAY_NAME, AUTHOR_DISPLAY_OFF, AUTHOR_DISPLAY_PSEUDONYM,
    GIT_DEPTH_MAX_MONTHS, GIT_DEPTH_STANDARD_MONTHS,
};
use crate::vocabulary::labeled_enum;

labeled_enum!(
    /// How the user interface shows the author of a commit. REST, MCP, the command line and the
    /// exports never show more than the pseudonym, whatever this says (ADR 0263, point 8).
    #[derive(Default)]
    AuthorDisplay {
        /// No author at all.
        Off => AUTHOR_DISPLAY_OFF,
        /// "Person A".
        Pseudonym => AUTHOR_DISPLAY_PSEUDONYM,
        /// The initials of the name.
        Initials => AUTHOR_DISPLAY_INITIALS,
        /// The name as the repository has it; the standard (Anton, 2026-12-20).
        #[default]
        Name => AUTHOR_DISPLAY_NAME,
    }
);

impl AuthorDisplay {
    /// Whether this stage needs the names of the authors to be stored.
    #[must_use]
    pub const fn keeps_names(self) -> bool {
        matches!(self, Self::Initials | Self::Name)
    }
}

/// What a project chose for the Git history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GitHistorySettings {
    /// Whether the history is read at all; off by default.
    pub enabled: bool,
    /// How many months back it is read; `None` reads all of it.
    pub depth_months: Option<u32>,
    /// How the user interface shows the authors.
    pub display: AuthorDisplay,
    /// Whether REST, MCP, the exports and the editor extension may carry names.
    pub names_in_exports: bool,
}

impl Default for GitHistorySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            depth_months: Some(GIT_DEPTH_STANDARD_MONTHS),
            display: AuthorDisplay::default(),
            names_in_exports: false,
        }
    }
}

impl GitHistorySettings {
    /// Whether the depth is one the product allows: 1 to [`GIT_DEPTH_MAX_MONTHS`] months, or all.
    #[must_use]
    pub fn depth_is_valid(&self) -> bool {
        self.depth_months
            .is_none_or(|months| (1..=GIT_DEPTH_MAX_MONTHS).contains(&months))
    }
}

/// How much of the Git history a project holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GitHistoryCounts {
    /// Number of stored commits.
    pub commits: u64,
    /// Number of different authors among them.
    pub authors: u64,
}
