//! The history of single files across the scans (ADR 0194; adapter: `codeskimr_storage`).

use std::collections::HashSet;

use codeskimr_domain::{LanguageId, ProjectId};

use crate::error::CodedError;

/// One file of the hotspot view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotspotFile {
    /// The path of the file in the project.
    pub path: String,
    /// In how many scans of the window the file had other content than in the scan before.
    pub changes: u32,
    /// The highest cyclomatic complexity of its callables now.
    pub complexity: u32,
    /// The same at the start of the window; `None` if the file is younger than the window.
    pub complexity_before: Option<u32>,
    /// Lines of the file now.
    pub loc: u32,
    /// The first type of the file in the newest snapshot, which the explorer opens; `None` for a
    /// file without a type.
    pub first_type: Option<u64>,
}

/// The files of the hotspot view and the scans they are judged over.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hotspots {
    /// The number of scans of the window that have a recorded history (at most the window).
    pub scans: u32,
    /// The files that exist in the newest snapshot, most changed first.
    pub files: Vec<HotspotFile>,
    /// How many files the project holds, also those beyond the limit.
    pub total: u32,
}

/// One scan in the series of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePoint {
    /// The time of the scan, seconds since the epoch.
    pub created: i64,
    /// The highest complexity of the file at that scan; `None` before the file was first seen.
    pub complexity: Option<u32>,
    /// The file had other content in this scan than before.
    pub changed: bool,
}

/// The files that had other content in one scan than before (ADR 0220).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanChange {
    /// Id of the snapshot the scan wrote (a plain number, the snapshot may be gone).
    pub snapshot: u64,
    /// The time of the scan, seconds since the epoch.
    pub created: i64,
    /// How many files changed in the scan, also those that no longer exist.
    pub changed: u32,
    /// The scan was made by another version of the program than the scan before it.
    pub after_update: bool,
    /// The changed files that still exist in the newest snapshot.
    pub paths: Vec<String>,
}

/// Reads the history of files that every scan keeps (adapter: `codeskimr_storage`).
pub trait FileHistory: Send + Sync {
    /// The files of the newest snapshot with their changes over the last `window` scans, the
    /// highest changes times complexity first (then the most changed, then by path), at most
    /// `limit` files; with a `language` only the files of that language.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
    fn hotspots(
        &self,
        project: ProjectId,
        window: u32,
        limit: u32,
        language: Option<&LanguageId>,
    ) -> Result<Hotspots, CodedError>;

    /// The series of one file over the last `window` scans, oldest first.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
    fn file_series(
        &self,
        project: ProjectId,
        path: &str,
        window: u32,
    ) -> Result<Vec<FilePoint>, CodedError>;

    /// The scans of the last `window` scans with their changed files, oldest first (ADR 0220); with
    /// a `language` the paths of the scans are only those of files of that language.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
    fn scan_changes(
        &self,
        project: ProjectId,
        window: u32,
        language: Option<&LanguageId>,
    ) -> Result<Vec<ScanChange>, CodedError>;

    /// The first type of each given file in the newest snapshot, which the explorer opens; files
    /// without a type are left out.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
    fn first_types(
        &self,
        project: ProjectId,
        paths: &[String],
    ) -> Result<Vec<(String, u64)>, CodedError>;
}

/// The files of a project that are hotspots now: often changed and complex (ADR 0194). The
/// comparison reads it to tell which changed symbols sit in a hotspot (ADR 0291).
pub trait HotFiles: Send + Sync {
    /// The paths of the hot files of the newest snapshot of the project.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
    fn hot_paths(&self, project: ProjectId) -> Result<HashSet<String>, CodedError>;
}
