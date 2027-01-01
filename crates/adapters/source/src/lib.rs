//! Sources: file system, Git and file watching.
//!
//! - [`SourceFetcher`] implements `SourceProvider`: folders are opened, Git repositories are
//!   cloned shallowly into a cache folder.
//! - [`WalkDiscovery`] implements `FileDiscovery`: `.gitignore`-aware walk, language detection by
//!   extension, BLAKE3 content hashes, change detection against the previous snapshot.
//! - [`CommitText`] implements `SourceAtCommit`: lines of a file of a clone as it was at a commit.
//! - [`FolderText`] implements `SourceText`: lines of a file of a folder source, never outside it.
//! - [`FolderMentions`] implements `NameMentions`: the lines of a folder that hold a name, for the
//!   rename preview.
//! - [`ProjectRequirements`] implements `RequirementReader`: the versions a project names for
//!   the tool check of ADR 0033 (reads a few files, runs no project code).
//! - [`watch`] reports debounced file changes; [`publish_changes`] turns them into `FilesChanged`
//!   events on the event bus.

mod base_resolve;
#[cfg(test)]
mod base_resolve_tests;
mod base_work;
#[cfg(test)]
mod base_work_tests;
mod blame;
mod browse;
mod commit_text;
mod consts;
mod discovery;
mod error;
mod fetcher;
mod folder;
mod git;
mod hash;
mod history;
mod history_diff;
mod key_text;
mod keys;
mod languages;
mod mentions;
mod overview;
#[cfg(test)]
mod pack_tests;
mod paths;
mod redact;
mod refs;
mod requirement;
mod stale;
#[cfg(test)]
mod testing_git;
mod text;
mod watcher;
mod work_remote;

pub use base_resolve::resolve_base_commit;
pub use base_work::{BaseLimits, BaseTarget, BaseWritten, write_base_tree};
pub use blame::{blame_file, head_of};
pub use browse::WalkBrowser;
pub use commit_text::CommitText;
pub use consts::{MAX_HISTORY_PATH_CHARS, MAX_HISTORY_SUBJECT_READ_CHARS};
pub use discovery::{DiscoveryConfig, WalkDiscovery};
pub use error::SourceError;
pub use fetcher::SourceFetcher;
pub use git::{
    BaseFetchLimits, GitCache, GitProbe, Login, ProbeBrowser, SparseSet, WorkListLimits, WorkTip,
};
pub use hash::hash_file;
pub use history::{HistoryEnd, read_history};
pub use keys::FolderKeys;
pub use languages::LanguageMap;
pub use mentions::FolderMentions;
pub use overview::WalkLister;
pub use paths::{folder_sub_project, sub_folder};
pub use redact::redact_credentials;
pub use requirement::ProjectRequirements;
pub use text::FolderText;
pub use watcher::{WatchBatch, WatchConfig, WatchHandle, publish_changes, watch};
pub use work_remote::GitWorkRemote;
