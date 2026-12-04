//! The files of a project that get into the container: regular files only, never version
//! control, secrets or keys (ADR 0138, point 6; security review of the runner).

use std::path::Path;

use codeskimr_domain::RelativePath;

use crate::consts::{
    COPY_LIMIT_BYTES, COPY_LIMIT_FILES, EXCLUDED_FOLDERS, EXCLUDED_NAME_ENDS, EXCLUDED_NAME_STARTS,
    EXCLUDED_NAMES, RELATIVE_SEPARATOR,
};

/// Why the project cannot be copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilesError {
    /// A folder could not be read.
    Io,
    /// More files or more bytes than the copy limit.
    TooLarge,
}

/// Whether a file of this name stays out of the container.
fn excluded_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    EXCLUDED_NAMES.contains(&lower.as_str())
        || EXCLUDED_NAME_STARTS
            .iter()
            .any(|start| lower.starts_with(start))
        || EXCLUDED_NAME_ENDS.iter().any(|end| lower.ends_with(end))
}

/// The regular files below `root` that may be copied, as relative paths, sorted. Links are not
/// followed and not copied.
///
/// # Errors
/// [`FilesError`] if a folder cannot be read or the copy limit is exceeded.
pub fn project_files(root: &Path) -> Result<Vec<RelativePath>, FilesError> {
    let mut found: Vec<RelativePath> = Vec::new();
    let mut bytes = u64::default();
    let mut open = vec![(root.to_path_buf(), String::new())];
    while let Some((folder, prefix)) = open.pop() {
        for entry in std::fs::read_dir(&folder).map_err(|_| FilesError::Io)? {
            let entry = entry.map_err(|_| FilesError::Io)?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let kind = entry.file_type().map_err(|_| FilesError::Io)?;
            let relative = format!("{prefix}{name}");
            if kind.is_dir() && !EXCLUDED_FOLDERS.contains(&name.to_ascii_lowercase().as_str()) {
                open.push((entry.path(), format!("{relative}{RELATIVE_SEPARATOR}")));
            } else if kind.is_file() && !excluded_file(&name) {
                bytes += entry.metadata().map_err(|_| FilesError::Io)?.len();
                if bytes > COPY_LIMIT_BYTES || found.len() >= COPY_LIMIT_FILES {
                    return Err(FilesError::TooLarge);
                }
                found.extend(RelativePath::new(&relative).ok());
            }
        }
    }
    found.sort();
    Ok(found)
}
