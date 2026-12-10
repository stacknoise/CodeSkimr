//! The one check behind every "this file changed since the scan" notice (ADR 0214): the screens
//! that read code from the project folder with the line numbers of the scan (the explorer, the
//! comparison, the explanation) ask it, so that all of them say the same.

use std::path::Path;

use codeskimr_domain::{ContentHash, FolderPath, RelativePath};
use codeskimr_source::hash_file;

/// Whether the file now differs from the one the scan read: `None` if the scan holds no hash of
/// it or the file cannot be hashed. The path must have been read through the guard of
/// `SourceText` just before.
pub(super) fn changed_since_scan(
    root: &FolderPath,
    path: &RelativePath,
    stored: Option<ContentHash>,
) -> Option<bool> {
    let file = Path::new(root.as_str()).join(path.as_str());
    let (_, now) = hash_file(&file).ok()?;
    stored.map(|hash| hash != now)
}
