//! A look at the folders of a source before it becomes sub projects (ADR 0256): how much code each
//! folder holds, in which languages, and which marker files lie in it. Nothing is parsed and
//! nothing is stored.

use codeskimr_domain::{FolderPath, LanguageId};

use crate::cancel::CancelToken;
use crate::error::CodedError;

/// The files of one language below a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowsedLanguage {
    /// The language pack.
    pub language: LanguageId,
    /// Number of files of the language at or below the folder.
    pub files: u64,
}

/// One folder of a browse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowsedFolder {
    /// Path below the browsed root with forward slashes; empty for the root itself.
    pub path: String,
    /// Number of files with a known language at or below the folder.
    pub files: u64,
    /// Number of lines of those files.
    pub lines: u64,
    /// The languages of those files, the most files first.
    pub languages: Vec<BrowsedLanguage>,
    /// The names of the marker files that lie directly in the folder (`Cargo.toml`, `app.csproj`),
    /// in name order.
    pub markers: Vec<String>,
}

/// Walks a folder the way a scan does (ignore rules, excluded folders) and counts per folder.
pub trait FolderBrowser: Send + Sync {
    /// Every folder of `root` that holds at least one file with a known language or a marker
    /// file, in path order, the root first. Cancellation works as for `FileDiscovery::discover`.
    ///
    /// # Errors
    /// `SRC-201` if the folder or a part of it cannot be read, `SRC-501` if the files are larger
    /// than the limit of a scan.
    fn browse(
        &self,
        root: &FolderPath,
        cancel: &CancelToken,
    ) -> Result<Vec<BrowsedFolder>, CodedError>;
}
