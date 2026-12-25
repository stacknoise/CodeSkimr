//! The settings and the stored data of the Git history of a project (ADR 0263).

use codeskimr_domain::{
    CommitHash, GitBlameFailure, GitBlameRead, GitCommitRead, GitHistoryCounts, GitHistorySettings,
    GitTicketSettings, KnowledgeRead, LanguageId, ProjectId, StoredBlame, StoredCommit,
    StoredFileCommit, StoredKnowledge, StoredTicket, StoredTicketRanges,
};

use crate::error::CodedError;
use crate::ports::{Hotspots, ScanChange};

/// The newest commits that changed files, each as the files it changed (ADR 0263, package 4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitCommitChanges {
    /// The commits, oldest first. `changed` is the number of files of a commit, `paths` those of
    /// them that count (all, or those of one language of the newest scan), `snapshot` is zero and
    /// no commit is `after_update`.
    pub commits: Vec<ScanChange>,
    /// Older commits within the period were left out because of the limit.
    pub truncated: bool,
}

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

    /// The ticket patterns and the link template of the project; the built-in rule and no link
    /// until the owner chooses.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_ticket_settings(&self, project: ProjectId) -> Result<GitTicketSettings, CodedError>;

    /// Stores the ticket patterns and the link template, and reads the tickets of every stored
    /// commit anew from its subject, so the list of tickets matches the patterns.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `PRJ-119` if the settings are not valid,
    /// otherwise a coded failure of the `STO` group.
    fn store_git_ticket_settings(
        &self,
        project: ProjectId,
        settings: &GitTicketSettings,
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
    /// caller masks secrets in the subjects and paths before it hands them over (S-01); the store
    /// keeps what it is given. The import is repeatable: the caller reads the whole depth every time
    /// and what is stored stays, so new commits are added; a history that was cut at a limit stays
    /// without its older part (the reader says so; where the cut lies can differ from run to run).
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn import_git_commits(
        &self,
        project: ProjectId,
        commits: &[GitCommitRead],
    ) -> Result<u64, CodedError>;

    /// The stored commits that changed the file `path` (a path as the repository has it, with
    /// `/`), newest first, at most `limit` of them. The author comes as pseudonym and, where
    /// stored, name; what a caller may see of them is decided by the caller.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_file_commits(
        &self,
        project: ProjectId,
        path: &str,
        limit: u32,
    ) -> Result<Vec<StoredFileCommit>, CodedError>;

    /// The tickets that stored commits name, the one named last first, at most `limit` of them,
    /// each with the number of commits and the time of the newest. With `pattern` only the tickets
    /// that the pattern at this position of the project's patterns found.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_tickets(
        &self,
        project: ProjectId,
        limit: u32,
        pattern: Option<u32>,
    ) -> Result<Vec<StoredTicket>, CodedError>;

    /// How many stored commits name no ticket at all.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_commits_without_ticket(&self, project: ProjectId) -> Result<u64, CodedError>;

    /// The stored commits that name `ticket`, newest first, at most `limit`, each with the files
    /// it changed.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_ticket_commits(
        &self,
        project: ProjectId,
        ticket: &str,
        limit: u32,
    ) -> Result<Vec<StoredCommit>, CodedError>;

    /// The lines that the stored commits naming `ticket` changed, one entry for each commit and
    /// file whose lines are known, the newest commit first, at most `limit` entries.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_ticket_ranges(
        &self,
        project: ProjectId,
        ticket: &str,
        limit: u32,
    ) -> Result<Vec<StoredTicketRanges>, CodedError>;

    /// The files of the newest snapshot that commits changed since `since` (seconds since the
    /// epoch), the most changed times complex first, at most `limit`, optionally of one language.
    /// A file's `changes` are its commits, `scans` is zero and no file has a complexity before.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_hotspots(
        &self,
        project: ProjectId,
        since: i64,
        limit: u32,
        language: Option<&LanguageId>,
    ) -> Result<Hotspots, CodedError>;

    /// The newest commits since `since` (seconds since the epoch) that changed files, at most
    /// `limit` of them, with their files; with a `language` only files of the newest scan in that
    /// language are named in `paths`. Commits that changed more files than the import compares
    /// carry no files and are not read.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_commit_changes(
        &self,
        project: ProjectId,
        since: i64,
        language: Option<&LanguageId>,
        limit: u32,
    ) -> Result<GitCommitChanges, CodedError>;

    /// Stores the blame of the file `path` in place of an older one, blamed at time `now`. The
    /// authors are stored like those of commits: as keys, the name only while names are kept. The
    /// store keeps the newest blames of a project and removes the oldest past a limit.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn store_git_blame(
        &self,
        project: ProjectId,
        path: &str,
        read: &GitBlameRead,
        now: i64,
    ) -> Result<(), CodedError>;

    /// The stored blame of the file `path`; `None` if the file was not blamed. Authors come as
    /// pseudonym and, where stored, name.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_blame(&self, project: ProjectId, path: &str) -> Result<Option<StoredBlame>, CodedError>;

    /// Stores the knowledge distribution in place of an older one, read at time `now`, in one
    /// transaction. The authors become keys, one for each person and module; no name is stored
    /// here, and with the display "Off" no person row is stored at all. A module with fewer
    /// lines than a person may be named for gets no person row either.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn store_git_knowledge(
        &self,
        project: ProjectId,
        read: &KnowledgeRead,
        now: i64,
    ) -> Result<(), CodedError>;

    /// The stored knowledge distribution; `None` if none was read. The persons carry the key of
    /// their module in place of a pseudonym, so no person can be followed over modules, and the
    /// name where the project keeps names.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn git_knowledge(&self, project: ProjectId) -> Result<Option<StoredKnowledge>, CodedError>;
}

/// How a reading of the history ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryRead {
    /// The walk reached the cutoff or the first commit.
    Complete,
    /// A limit was hit or an object may not be read: the older part is missing.
    Truncated,
}

/// Reads the recent history of the repository of a project (adapter: `codeskimr_app`, which
/// reads it with `gix` and masks secrets, ADR 0263).
pub trait GitHistoryReader: Send + Sync {
    /// Hands the commits of the project that are not older than `since` (seconds since the Unix
    /// epoch) to `sink` in batches, newest first. A subject or a path has no recognised secret in
    /// it. An `Err` of the sink ends the reading and is the answer.
    ///
    /// # Errors
    /// `PRJ-101` if the project has no folder that can be read, `PRJ-201` if it does not exist,
    /// the error of the sink.
    fn read(
        &self,
        project: ProjectId,
        since: i64,
        sink: &mut dyn FnMut(Vec<GitCommitRead>) -> Result<(), CodedError>,
    ) -> Result<HistoryRead, CodedError>;
}

/// Blames files of the repository of a project (adapter: `codeskimr_app`, which reads with `gix`,
/// ADR 0263).
pub trait GitBlameReader: Send + Sync {
    /// The blame of `path` at the head of the repository of the project, looking back no further
    /// than `since` (seconds since the Unix epoch). The authors come as written in the
    /// repository, after `.mailmap`; no person counts for a bot or a line older than `since`.
    ///
    /// # Errors
    /// `PRJ-101` if the project has no folder that can be read, `PRJ-201` if it does not exist.
    /// The inner error says why a file has no blame (a limit, or no such file).
    fn blame(
        &self,
        project: ProjectId,
        path: &str,
        since: i64,
    ) -> Result<Result<GitBlameRead, GitBlameFailure>, CodedError>;

    /// The commit the repository of the project stands at; `None` if the folder has no repository
    /// that may be read. It tells whether a stored blame is still the one of today.
    ///
    /// # Errors
    /// `PRJ-101` if the project has no folder that can be read, `PRJ-201` if it does not exist.
    fn head(&self, project: ProjectId) -> Result<Option<CommitHash>, CodedError>;
}
