//! Getting the code to scan (adapter: `codeskimr_source`).

use codeskimr_domain::{
    CommitHash, ContentHash, FolderPath, LanguageId, Project, ProjectSource, RelativePath,
    ScanRefs, Scope, SourceFile,
};

use codeskimr_codes::ErrorCode;

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use crate::cancel::CancelToken;
use crate::error::CodedError;

/// Keeps a source in place while a scan reads it: the shared clone of a Git source is not swapped
/// for a newer one as long as a hold of it exists (ADR 0256, H3; issue #1920). The adapter puts
/// its own token inside; dropping the last copy releases it. Two holds are always equal, so a
/// source compares by its folder and commit.
#[derive(Clone, Default)]
pub struct SourceHold(Option<Arc<dyn Any + Send + Sync>>);

impl SourceHold {
    /// A hold that lasts as long as `token` lives.
    #[must_use]
    pub fn new(token: impl Any + Send + Sync) -> Self {
        Self(Some(Arc::new(token)))
    }
}

impl fmt::Debug for SourceHold {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple(stringify!(SourceHold))
            .field(&self.0.is_some())
            .finish()
    }
}

impl PartialEq for SourceHold {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for SourceHold {}

/// The source after it was made available on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedSource {
    /// Local folder that holds the files.
    pub root: FolderPath,
    /// Commit that was checked out, if the source is a Git repository.
    pub commit: Option<CommitHash>,
    /// Branch and tag of that commit (ADR 0263).
    pub refs: ScanRefs,
    /// Keeps the folder as it is until the scan that reads it has ended; empty for a source that
    /// nobody replaces.
    pub hold: SourceHold,
}

/// The base of a comparison that is scanned in a work folder (ADR 0305). The folder holds the tree
/// of `commit` and nothing else; the scan stores a snapshot that is kept apart from the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseScan {
    /// The work folder with the tree of the commit.
    pub root: FolderPath,
    /// The commit whose tree it is.
    pub commit: CommitHash,
    /// The tag or the branch that was asked for.
    pub refs: ScanRefs,
    /// How many base snapshots the project keeps (`compare.base_snapshots_kept`).
    pub kept: u32,
}

/// A file found below the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredFile {
    /// Path inside the project.
    pub path: RelativePath,
    /// Language of the file.
    pub language: LanguageId,
    /// Hash of the current content.
    pub content_hash: ContentHash,
    /// Whether the content differs from the previous snapshot, always true without one.
    pub changed: bool,
}

/// Where a sub project of a Git repository lies in the shared clone of its main project (ADR 0256).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubPlacement {
    /// The folder of the sub project below the root of the clone.
    pub path: RelativePath,
    /// The folders of all sub projects of the main project, this one included: the sparse set
    /// that one clone holds, so that a fetch for one sub project keeps the files of the others.
    pub set: Vec<RelativePath>,
}

/// Makes a project source available as a local folder.
pub trait SourceProvider: Send + Sync {
    /// Fetches or opens `source`; a folder source needs no work. If `cancel` is raised the adapter
    /// stops and may return any error; the pipeline then reports a cancellation, not a failure.
    ///
    /// # Errors
    /// A coded failure such as `SRC-201`, `SRC-401` or `SRC-601`.
    fn fetch(
        &self,
        source: &ProjectSource,
        cancel: &CancelToken,
    ) -> Result<FetchedSource, CodedError>;

    /// Fetches the shared clone of a Git source and returns the folder of one sub project in it.
    /// The clone holds only the files below the folders of `placed.set`.
    ///
    /// # Errors
    /// As [`SourceProvider::fetch`]; `PRJ-107` if the sub folder is not a folder of the clone
    /// or leads out of it, `PRJ-110` for a provider that has no shared clones.
    fn fetch_placed(
        &self,
        _source: &ProjectSource,
        _placed: &SubPlacement,
        _cancel: &CancelToken,
    ) -> Result<FetchedSource, CodedError> {
        Err(CodedError::new(ErrorCode::SubProjectSourceUnsupported))
    }
}

/// Walks a folder, honours ignore rules, detects languages and hashes contents.
pub trait FileDiscovery: Send + Sync {
    /// Lists the files below `root` and marks those that differ from `previous`. Cancellation
    /// works as for `SourceProvider::fetch`.
    ///
    /// # Errors
    /// A coded failure such as `SRC-201` or `SRC-501`.
    fn discover(
        &self,
        root: &FolderPath,
        previous: &[SourceFile],
        cancel: &CancelToken,
    ) -> Result<Vec<DiscoveredFile>, CodedError>;

    /// Like [`FileDiscovery::discover`], but a file that `scope` leaves out is not part of the
    /// result (ADR 0102). The default discovers everything and drops those files afterwards; an
    /// adapter that can skip a folder or a language before it reads the files overrides it.
    ///
    /// # Errors
    /// A coded failure such as `SRC-201` or `SRC-501`.
    fn discover_scoped(
        &self,
        root: &FolderPath,
        previous: &[SourceFile],
        scope: &Scope,
        cancel: &CancelToken,
    ) -> Result<Vec<DiscoveredFile>, CodedError> {
        let mut files = self.discover(root, previous, cancel)?;
        files.retain(|file| scope.covers(&file.path, &file.language));
        Ok(files)
    }

    /// The paths of those `files` whose content below `root` is still the one in the list. A file
    /// that is gone, unreadable, not a regular file (a link or a pipe is never followed or waited
    /// for) or larger than the adapter's limit for the total is not among them. Cancellation works
    /// as for [`FileDiscovery::discover`]: the list holds only the files checked up to then, and
    /// the caller must check its token before using it. Only these files are
    /// read, not the whole project; the second pass of level 2 uses it per indexer group (issue
    /// #231). The default asks [`FileDiscovery::discover`], which reads everything.
    ///
    /// # Errors
    /// A coded failure such as `SRC-201`.
    fn unchanged_files(
        &self,
        root: &FolderPath,
        files: &[SourceFile],
        cancel: &CancelToken,
    ) -> Result<Vec<RelativePath>, CodedError> {
        Ok(self
            .discover(root, files, cancel)?
            .into_iter()
            .filter(|file| !file.changed)
            .map(|file| file.path)
            .collect())
    }
}

/// A run of lines of a file, as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Excerpt {
    /// The lines without their line ends.
    pub lines: Vec<String>,
    /// Whether the run was cut at the limit and the declaration goes on.
    pub truncated: bool,
}

/// Reads lines of a file of a project as it is now. Whoever calls this hands out source text and
/// needs `Permission::ReadSource` (blueprint 5.2).
pub trait SourceText: Send + Sync {
    /// The lines `range` (first and last, counted from 1, both included) of `path` below `root`.
    /// `limits` are the most lines to return and the most bytes the file may have.
    ///
    /// The path must stay inside `root`: a path that leaves it, also through a link, is treated
    /// as not found.
    ///
    /// # Errors
    /// `SRC-201` if the file is missing, not a regular file or outside the root, `SRC-501` if it
    /// is larger than the byte limit.
    fn excerpt(
        &self,
        root: &FolderPath,
        path: &RelativePath,
        range: (u32, u32),
        limits: (u32, u64),
    ) -> Result<Excerpt, CodedError>;
}

/// Reads lines of a file of a Git project as it was at a commit, from the clone. Like
/// [`SourceText`] it hands out source text: whoever calls it needs `Permission::ReadSource`, and
/// the text must not go into a log or an error.
pub trait SourceAtCommit: Send + Sync {
    /// The lines `range` (first and last, counted from 1, both included) of `path` in the tree of
    /// `commit` of the clone at `root`, the two of `at`. `limits` are the most lines and the most
    /// bytes of the file.
    ///
    /// Only a regular file is read: never a link, a folder or a submodule.
    ///
    /// # Errors
    /// `SRC-201` if the clone, the commit or the file is missing or cannot be read safely,
    /// `SRC-501`
    /// if the file is larger than the byte limit.
    fn excerpt_at(
        &self,
        at: (&FolderPath, &CommitHash),
        path: &RelativePath,
        range: (u32, u32),
        limits: (u32, u64),
    ) -> Result<Excerpt, CodedError>;
}

/// Where a project can be read: its code, and the folder of its project files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRoot {
    /// The folder that holds the code: the project folder, or for a Git project its clone.
    pub code: FolderPath,
    /// The folder that holds the project file and the baseline (the code folder for a folder
    /// project; for a Git project a local folder, never the clone, ADR 0255).
    pub files: FolderPath,
}

/// Tells where the files of a project lie on this machine.
pub trait SourceRoots: Send + Sync {
    /// The places of `project`, `None` if its code is not on this machine (a Git project that
    /// was not fetched yet).
    fn root_of(&self, project: &Project) -> Option<SourceRoot>;
}
