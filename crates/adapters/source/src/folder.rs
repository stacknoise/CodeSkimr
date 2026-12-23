//! Folder sources: nothing to fetch, only to check.

use std::fs;
use std::path::Path;

use codeskimr_application::ports::{FetchedSource, SourceHold};
use codeskimr_domain::{FolderPath, ScanRefs};

use crate::error::SourceError;

/// Opens a folder source. The folder must exist and be listable.
///
/// # Errors
/// [`SourceError::PathNotFound`] if `root` is not a readable folder.
pub fn open_folder(root: &FolderPath) -> Result<FetchedSource, SourceError> {
    let path = Path::new(root.as_str());
    let readable = path.is_dir() && fs::read_dir(path).is_ok();
    if readable {
        // A folder with a repository tells its commit, branch and tag (ADR 0263), read only.
        let (commit, refs) = match crate::refs::of_folder(path) {
            Some((commit, refs)) => (Some(commit), refs),
            None => (None, ScanRefs::default()),
        };
        Ok(FetchedSource {
            root: root.clone(),
            commit,
            refs,
            hold: SourceHold::default(),
        })
    } else {
        Err(SourceError::PathNotFound { path: root.clone() })
    }
}
