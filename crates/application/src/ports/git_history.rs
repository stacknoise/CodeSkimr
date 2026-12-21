//! The settings and the stored data of the Git history of a project (ADR 0263).

use codeskimr_domain::{GitCommitRead, GitHistoryCounts, GitHistorySettings, ProjectId};

use crate::error::CodedError;

/// Reads and writes what a project chose for its Git history, and empties what it stored
/// (adapter: `codeskimr_storage`).
pub trait GitHistoryStore: Send + Sync {
    /// The settings of the project; the defaults (switch off) for a project that chose nothing.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_settings(&self, project: ProjectId) -> Result<GitHistorySettings, CodedError>;

    /// Stores the settings. A display that needs no names ends the storing of names and erases
    /// the names that are stored (ADR 0263, point 12 c): overwritten in the file and, after the
    /// commit, cut out of the write-ahead log. A reader that still holds the log keeps part of it
    /// until it is gone; the next write of the settings finishes the erasure.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn store_git_settings(
        &self,
        project: ProjectId,
        settings: &GitHistorySettings,
    ) -> Result<(), CodedError>;

    /// How many commits and authors the project holds.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_counts(&self, project: ProjectId) -> Result<GitHistoryCounts, CodedError>;

    /// Deletes every stored commit, change, ticket and author of the project, erased like the
    /// names (see [`Self::store_git_settings`]). The settings stay. Returns what was there.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn clear_git_history(&self, project: ProjectId) -> Result<GitHistoryCounts, CodedError>;

    /// Stores the commits that the reader found (ADR 0263), and returns how many were new. A
    /// commit that is stored already stays as it is. The author is stored as a salted hash of the
    /// address with a pseudonym of its own; the name only while the project shows names. The
    /// caller has masked secrets in the subjects and paths already.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn import_git_commits(
        &self,
        project: ProjectId,
        commits: &[GitCommitRead],
    ) -> Result<u64, CodedError>;

    /// When the newest stored commit was made, in seconds since the Unix epoch; `None` if there is
    /// none. The next import reads from there.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn newest_git_commit(&self, project: ProjectId) -> Result<Option<i64>, CodedError>;
}
