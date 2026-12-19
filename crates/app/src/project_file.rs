//! Reading the project file `.codeskimr.toml` as text, for the layer editor and the exception
//! list of the unused symbols.

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{ErrorKind, Read, Write};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ProjectRepository;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::ProjectId;

use crate::consts::PROJECT_FILE_MAX_BYTES;
use crate::project_roots::ProjectRoots;

/// Held while a project file or a baseline file is read, changed and written, so that two edits
/// at the same time (two tabs, a dialog and a layer editor) do not overwrite each other without
/// a trace.
static PROJECT_FILE_LOCK: Mutex<()> = Mutex::new(());

/// Takes the process-wide lock of the project files (ADR 0112). It is not reentrant: a caller
/// that holds the guard must not call a function that takes it again.
pub(crate) fn lock_project_files() -> MutexGuard<'static, ()> {
    PROJECT_FILE_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The text of the project file; empty if there is none. A link or anything but a file is
/// refused, and no more than the limit is read, however the file grows while it is read.
pub(crate) fn read_project_file(path: &Path) -> Result<String, CodedError> {
    let unreadable = || CodedError::new(ErrorCode::ConfigParseFailed);
    let meta = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(String::new()),
        Err(_) => return Err(unreadable()),
        Ok(meta) => meta,
    };
    if !meta.is_file() {
        return Err(unreadable());
    }
    let mut text = String::new();
    let read = fs::File::open(path).and_then(|file| {
        file.take(PROJECT_FILE_MAX_BYTES + 1)
            .read_to_string(&mut text)
    });
    match read {
        Ok(_) if text.len() as u64 <= PROJECT_FILE_MAX_BYTES => Ok(text),
        _ => Err(unreadable()),
    }
}

/// The version of a project file text: a number that changes when the text does. Only a server
/// compares it with one it made before, so it needs to be the same for the same text within a run.
pub(crate) fn version_of(text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish().to_string()
}

/// Refuses a write that was made from an older state of the file: `expected` is the version the
/// client read, `text` the file as it is now. A client that sends none writes without the check.
///
/// # Errors
/// `CFG-106` if the file changed since the client read it.
pub(crate) fn require_version(text: &str, expected: Option<&str>) -> Result<(), CodedError> {
    match expected {
        Some(version) if version != version_of(text) => {
            Err(CodedError::new(ErrorCode::ProjectFileChanged))
        }
        _ => Ok(()),
    }
}

/// Writes `text` to the new file `temp`, gives it the mode of the file it replaces and makes sure
/// it is on disk.
pub(crate) fn write_temp(temp: &Path, path: &Path, text: &str) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temp)?;
    file.write_all(text.as_bytes())?;
    if let Ok(old) = fs::metadata(path) {
        fs::set_permissions(temp, old.permissions())?;
    }
    file.sync_all()
}

/// Replaces the file: the text goes to a new file beside it (created exclusively, so a link
/// someone put there is never followed) that is renamed over it, so a reader never sees half a
/// file. A text over the limit is refused, because the next read would refuse the file.
pub(crate) fn write_project_file(path: &Path, text: &str) -> Result<(), CodedError> {
    if text.len() as u64 > PROJECT_FILE_MAX_BYTES {
        return Err(CodedError::new(ErrorCode::ConfigInvalidValue));
    }
    let temp = crate::temp_file::beside(path);
    let moved = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| write_temp(&temp, path, text))
        .and_then(|()| fs::rename(&temp, path));
    if moved.is_err() {
        let _ = fs::remove_file(&temp);
    }
    moved.map_err(|_| CodedError::new(ErrorCode::ProjectFileNotWritable))
}

/// Reads the project file, lets `change` build the new text (and an answer) from it and writes
/// that text, all under one process-wide lock (ADR 0112). A failed `change` writes nothing.
pub(crate) fn update_project_file<T>(
    path: &Path,
    change: impl FnOnce(&str) -> Result<(String, T), CodedError>,
) -> Result<T, CodedError> {
    let _held = lock_project_files();
    let (text, answer) = change(&read_project_file(path)?)?;
    write_project_file(path, &text)?;
    Ok(answer)
}

/// The project file of a project, asked of the catalog that knows the projects; for a Git project
/// it is the local file in the data folder (ADR 0255).
pub(crate) fn project_file_of(
    projects: &dyn ProjectRepository,
    roots: &ProjectRoots,
    project: ProjectId,
) -> Result<std::path::PathBuf, CodedError> {
    let project = projects.project(project)?;
    Ok(roots.file_dir(&project).join(PROJECT_CONFIG_FILE))
}
