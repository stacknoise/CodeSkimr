//! The knowledge distribution of a project per module (ADR 0263, package 5): who holds how many of
//! the lines of a module today, and how many persons it takes to hold most of them.
//!
//! The reader hands over the authors as the repository writes them; the store turns them into
//! keys, one key per person and module, so a person cannot be followed over the modules.

use crate::consts::{
    GIT_KNOWLEDGE_DEBUG_MODULES, GIT_KNOWLEDGE_DEBUG_NAME, KNOWLEDGE_BUS_PERCENT,
    KNOWLEDGE_LINES_MIN, KNOWLEDGE_PERCENT,
};
use crate::git_blame::GitBlameAuthor;
use crate::git_view::StoredAuthor;
use crate::snapshot::CommitHash;

/// The lines of a module that one author holds today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeHolderRead {
    /// The author, as the repository writes the person (after `.mailmap`).
    pub author: GitBlameAuthor,
    /// How many lines of the module the author holds.
    pub lines: u32,
}

/// One module with the lines its files have at the head and who holds them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeModuleRead {
    /// The name of the module.
    pub name: String,
    /// The lines of the blamed files of the module.
    pub lines: u32,
    /// The files of the module that were blamed.
    pub files: u32,
    /// The files of the module whose blame reached a limit; their lines are not counted.
    pub files_left_out: u32,
    /// The persons that hold lines; lines of nobody are the difference to `lines`.
    pub holders: Vec<KnowledgeHolderRead>,
}

/// The result of one reading of the knowledge distribution.
#[derive(Clone, PartialEq, Eq)]
pub struct KnowledgeRead {
    /// The commit the files were blamed at.
    pub head: CommitHash,
    /// The depth of the history the blames looked back, `None` for all of it.
    pub depth_months: Option<u32>,
    /// Files were left out because of the file limit or the deadline of the job.
    pub partial: bool,
    /// The files that were left out for that reason.
    pub files_left_out: u32,
    /// The modules.
    pub modules: Vec<KnowledgeModuleRead>,
}

impl std::fmt::Debug for KnowledgeRead {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(GIT_KNOWLEDGE_DEBUG_NAME)
            .field(GIT_KNOWLEDGE_DEBUG_MODULES, &self.modules.len())
            .finish_non_exhaustive()
    }
}

/// A person of a stored module with the lines held there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredHolder {
    /// The person; the pseudonym is the key of this module only.
    pub author: StoredAuthor,
    /// How many lines of the module the person holds.
    pub lines: u32,
}

/// A stored module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredKnowledgeModule {
    /// The name of the module.
    pub name: String,
    /// The lines of the blamed files of the module.
    pub lines: u32,
    /// The files of the module that were blamed.
    pub files: u32,
    /// The files of the module whose blame reached a limit.
    pub files_left_out: u32,
    /// The lines that no person counts for.
    pub nobody_lines: u32,
    /// The bus factor; `None` if there is none.
    pub bus_factor: Option<u32>,
    /// The persons, the most lines first, ties by key; empty if the display is off or the module
    /// is too small to name a person.
    pub persons: Vec<StoredHolder>,
}

/// The stored knowledge distribution of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredKnowledge {
    /// The commit the files were blamed at.
    pub head: CommitHash,
    /// The depth of the history the blames looked back, `None` for all of it.
    pub depth_months: Option<u32>,
    /// When the reading ended, in seconds since the Unix epoch.
    pub computed: i64,
    /// Files were left out because of the file limit or the deadline.
    pub partial: bool,
    /// The files that were left out for that reason.
    pub files_left_out: u32,
    /// The modules, by name.
    pub modules: Vec<StoredKnowledgeModule>,
}

/// The bus factor of a module: the smallest number of persons whose lines are together more than
/// half of the `lines` of the module. `None` if the module has no lines, or if the persons hold
/// half of them or less even all together (lines of nobody are 50 % or more).
#[must_use]
pub fn bus_factor(lines: u32, held: &[u32]) -> Option<u32> {
    if lines == 0 {
        return None;
    }
    let mut sorted = held.to_vec();
    sorted.sort_unstable_by(|left, right| right.cmp(left));
    let mut sum: u64 = u64::default();
    for (index, lines_of_one) in sorted.iter().enumerate() {
        sum += u64::from(*lines_of_one);
        if sum * KNOWLEDGE_PERCENT > u64::from(lines) * KNOWLEDGE_BUS_PERCENT {
            return u32::try_from(index + 1).ok();
        }
    }
    None
}

/// Whether a module with `lines` lines may name persons: a small module would show who wrote it.
#[must_use]
pub fn names_persons(lines: u32) -> bool {
    lines >= KNOWLEDGE_LINES_MIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bus_factor_is_the_fewest_persons_over_half() {
        assert_eq!(bus_factor(100, &[60, 30, 10]), Some(1));
        assert_eq!(bus_factor(100, &[50, 40, 10]), Some(2));
        assert_eq!(bus_factor(100, &[30, 30, 30, 10]), Some(2));
        assert_eq!(bus_factor(100, &[20, 20, 20, 20, 20]), Some(3));
    }

    #[test]
    fn exactly_half_is_not_enough_and_nobodys_lines_can_leave_no_factor() {
        assert_eq!(bus_factor(100, &[50]), None, "half is not more than half");
        assert_eq!(bus_factor(100, &[40, 10]), None);
        assert_eq!(bus_factor(0, &[]), None);
        assert_eq!(bus_factor(100, &[]), None);
    }

    #[test]
    fn a_small_module_names_no_person() {
        assert!(!names_persons(KNOWLEDGE_LINES_MIN - 1));
        assert!(names_persons(KNOWLEDGE_LINES_MIN));
    }
}
