//! The history of single files across the scans (ADR 0194; adapter: `codeskimr_storage`).

use codeskimr_domain::ProjectId;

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

/// Reads the history of files that every scan keeps (adapter: `codeskimr_storage`).
pub trait FileHistory: Send + Sync {
    /// The files of the newest snapshot with their changes over the last `window` scans, most
    /// changed first (then the most complex), at most `limit` files.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
    fn hotspots(&self, project: ProjectId, window: u32, limit: u32)
    -> Result<Hotspots, CodedError>;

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
}
