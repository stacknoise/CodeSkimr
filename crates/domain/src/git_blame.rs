//! The result of a blame of one file and what is stored of it (ADR 0263, package 3d).
//!
//! The reader hands over the authors as they are written in the repository; the store turns them
//! into keys, so an address never reaches the database (point 12 a). A hunk without an author is
//! a part of the file that no person counts for: older than the depth of the history, or made
//! by a bot.

use crate::consts::{GIT_BLAME_AUTHOR_DEBUG_NAME, GIT_BLAME_DEBUG_HUNKS, GIT_BLAME_DEBUG_NAME};
use crate::snapshot::CommitHash;

/// An author of a blame, as the repository writes the person (after `.mailmap`).
#[derive(Clone, PartialEq, Eq)]
pub struct GitBlameAuthor {
    /// The address.
    pub email: String,
    /// The name.
    pub name: String,
}

impl std::fmt::Debug for GitBlameAuthor {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(GIT_BLAME_AUTHOR_DEBUG_NAME)
            .finish_non_exhaustive()
    }
}

/// A run of lines that one author holds today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GitBlameHunk {
    /// The first line of the run, counted from one.
    pub first_line: u32,
    /// How many lines the run has.
    pub lines: u32,
    /// The position of the author in [`GitBlameRead::authors`]; `None` if no person counts.
    pub author: Option<usize>,
}

/// A blame of one file at the head of the repository.
#[derive(Clone, PartialEq, Eq)]
pub struct GitBlameRead {
    /// The commit the file was blamed at.
    pub head: CommitHash,
    /// The number of lines of the file.
    pub lines: u32,
    /// The authors that hold lines.
    pub authors: Vec<GitBlameAuthor>,
    /// The runs of lines, in the order of the file.
    pub hunks: Vec<GitBlameHunk>,
}

impl std::fmt::Debug for GitBlameRead {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(GIT_BLAME_DEBUG_NAME)
            .field(GIT_BLAME_DEBUG_HUNKS, &self.hunks.len())
            .finish_non_exhaustive()
    }
}

/// Why a file has no blame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitBlameFailure {
    /// The folder has no repository that may be read, or the file is not in its head.
    Unavailable,
    /// The file or an object on its way is bigger than the limit.
    TooBig,
    /// The time limit was over before the blame was done.
    TooSlow,
}

/// The stored blame of one file: who holds how many lines, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredBlame {
    /// The commit the file was blamed at.
    pub head: CommitHash,
    /// The number of lines of the file.
    pub lines: u32,
    /// The runs of lines, sorted by their first line and without overlap (a blame gives each line
    /// to one run); the author is `None` where no person counts. A search by line relies on it.
    pub hunks: Vec<StoredBlameHunk>,
}

/// A run of lines of a stored blame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredBlameHunk {
    /// The first line of the run, counted from one.
    pub first_line: u32,
    /// How many lines the run has.
    pub lines: u32,
    /// The author, if a person counts.
    pub author: Option<crate::git_view::StoredAuthor>,
}
