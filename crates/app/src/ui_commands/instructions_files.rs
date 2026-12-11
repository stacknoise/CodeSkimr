//! The files of the import and the export of the instructions (ADR 0153, package 4). Everything
//! that touches the project folder is here, behind the checks of blueprint S-05 and S-07:
//!
//! - **Folder projects only.** A Git project has no folder of its own to read from or write to.
//! - **Import:** a relative path of plain names (no `..`, no root, no empty part), a text
//!   extension, no link anywhere on the way (every part is looked at, and the last one is opened
//!   without following a link), a regular file, at most `INSTRUCTION_IMPORT_MAX` bytes, UTF-8.
//! - **Export:** only the fixed names of `INSTRUCTION_EXPORT_FILES`, at the root of the folder.
//!   A file that exists is replaced only on request (through a new file that is renamed over it),
//!   and never if it is a link or anything but a file.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::ProjectSource;

use super::consts::{
    INSTRUCTION_EXPORT_FILES, INSTRUCTION_IMPORT_CANDIDATES, INSTRUCTION_IMPORT_DEPTH_MAX,
    INSTRUCTION_IMPORT_EXTENSIONS, INSTRUCTION_IMPORT_PATH_MAX,
};
use super::layers::write_temp;
use crate::temp_file;

/// The failure of every refused or failed file: `INS-104`, with no path in it.
fn refused() -> CodedError {
    CodedError::new(ErrorCode::InstructionPathNotAllowed)
}

/// A file that was read for an import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ImportFile {
    /// The path below the project folder, with `/` between the parts.
    pub path: String,
    /// The name of the file.
    pub name: String,
    /// The text.
    pub text: String,
    /// The hash of the bytes that were read.
    pub hash: String,
}

/// What an export did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Wrote {
    /// The file was written.
    Written,
    /// The file exists and was left alone, because it was not to be replaced.
    Exists,
}

/// The folder of the project.
///
/// # Errors
/// `INS-104` for a Git project, or if the folder is not there.
pub(super) fn folder_of(source: &ProjectSource) -> Result<PathBuf, CodedError> {
    let ProjectSource::Folder(folder) = source else {
        return Err(refused());
    };
    let path = PathBuf::from(folder.as_str());
    fs::metadata(&path)
        .ok()
        .filter(fs::Metadata::is_dir)
        .map(|_| path)
        .ok_or_else(refused)
}

/// The parts of a relative path of plain names.
fn plain_parts(relative: &str) -> Result<Vec<&std::ffi::OsStr>, CodedError> {
    let too_long = relative.chars().count() > INSTRUCTION_IMPORT_PATH_MAX;
    if relative.is_empty() || too_long || relative.chars().any(char::is_control) {
        return Err(refused());
    }
    let mut parts = Vec::new();
    for part in Path::new(relative).components() {
        match part {
            Component::Normal(name) => parts.push(name),
            _ => return Err(refused()),
        }
    }
    if parts.is_empty() || parts.len() > INSTRUCTION_IMPORT_DEPTH_MAX + 1 {
        return Err(refused());
    }
    Ok(parts)
}

/// Whether the name ends in an extension that may be imported.
fn has_text_extension(name: &Path) -> bool {
    name.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            INSTRUCTION_IMPORT_EXTENSIONS
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(extension))
        })
}

/// Looks at every part of the path below `root`: the folders must be folders and the file a
/// regular file, none of them a link. Returns the path and the size of the file.
fn walk(root: &Path, parts: &[&std::ffi::OsStr]) -> Result<(PathBuf, u64), CodedError> {
    let mut current = root.to_path_buf();
    let mut size = None;
    for (index, part) in parts.iter().enumerate() {
        current.push(part);
        let meta = fs::symlink_metadata(&current).map_err(|_| refused())?;
        let last = index + 1 == parts.len();
        let fits = if last { meta.is_file() } else { meta.is_dir() };
        if !fits {
            return Err(refused());
        }
        size = Some(meta.len());
    }
    Ok((current, size.unwrap_or_default()))
}

/// Opens `path` for reading without following a link on Unix (`O_NOFOLLOW`). Windows has no such
/// flag here: the parts were looked at before and the real path is checked against the folder, so
/// a link that is swapped in between the look and the open is a race that remains there (blueprint
/// S-07). A hard link to a file outside the folder cannot be told from the file and also remains.
fn open_plain(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW);
    options.open(path)
}

fn too_large() -> CodedError {
    CodedError::new(ErrorCode::InstructionTextTooLarge)
}

/// The bytes of the file `full`, which must lie inside `root` and hold at most `limit` bytes.
fn read_inside(root: &Path, full: &Path, limit: u64) -> Result<Vec<u8>, CodedError> {
    let inside = fs::canonicalize(full)
        .and_then(|found| fs::canonicalize(root).map(|base| found.starts_with(base)))
        .map_err(|_| refused())?;
    if !inside {
        return Err(refused());
    }
    let mut bytes = Vec::new();
    open_plain(full)
        .and_then(|file| file.take(limit + 1).read_to_end(&mut bytes))
        .map_err(|_| refused())?;
    if bytes.len() as u64 > limit {
        return Err(too_large());
    }
    Ok(bytes)
}

/// Reads the file at the relative `path` below `root` for an import.
///
/// # Errors
/// `INS-104` for a path that is not allowed or a file that cannot be read or is no UTF-8 text,
/// `INS-102` for a file over `max` bytes.
pub(super) fn read_import(
    root: &Path,
    relative: &str,
    max: usize,
) -> Result<ImportFile, CodedError> {
    let parts = plain_parts(relative)?;
    let name = parts.last().map(Path::new).ok_or_else(refused)?;
    if !has_text_extension(name) {
        return Err(refused());
    }
    let (full, size) = walk(root, &parts)?;
    let limit = u64::try_from(max).unwrap_or(u64::MAX);
    if size > limit {
        return Err(too_large());
    }
    let bytes = read_inside(root, &full, limit)?;
    let hash = blake3::hash(&bytes).to_hex().to_string();
    let text = String::from_utf8(bytes).map_err(|_| refused())?;
    let shown = parts
        .iter()
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join(super::consts::INSTRUCTION_PATH_JOIN);
    Ok(ImportFile {
        path: shown,
        name: name.to_string_lossy().into_owned(),
        text,
        hash,
    })
}

/// The files at the root of `root` that the dialog of the import offers, with their size.
pub(super) fn candidates(root: &Path) -> Vec<(String, u64)> {
    INSTRUCTION_IMPORT_CANDIDATES
        .iter()
        .filter_map(|name| {
            let meta = fs::symlink_metadata(root.join(name)).ok()?;
            meta.is_file().then(|| ((*name).to_owned(), meta.len()))
        })
        .collect()
}

/// The fixed name that `requested` names.
///
/// # Errors
/// `INS-104` if it is none of the names that an export may write.
pub(super) fn export_name(requested: &str) -> Result<&'static str, CodedError> {
    INSTRUCTION_EXPORT_FILES
        .iter()
        .find(|name| **name == requested)
        .copied()
        .ok_or_else(refused)
}

/// Whether the file of an export exists; a link or anything but a file is refused.
///
/// # Errors
/// `INS-104` if the name is taken by something that is not a plain file.
pub(super) fn export_exists(root: &Path, name: &str) -> Result<bool, CodedError> {
    match fs::symlink_metadata(root.join(name)) {
        Ok(meta) if meta.is_file() => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Ok(_) | Err(_) => Err(refused()),
    }
}

/// What `export_target` finds under the name of an export file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    /// Nothing is there, the file would be new.
    Free,
    /// A plain file is there, the export would replace it.
    File,
    /// A link, a folder or something else is there: the export refuses to touch it.
    Blocked,
}

/// Looks at the name of an export file without following a link.
pub(super) fn export_target(root: &Path, name: &str) -> Target {
    match fs::symlink_metadata(root.join(name)) {
        Ok(meta) if meta.is_file() => Target::File,
        Err(error) if error.kind() == ErrorKind::NotFound => Target::Free,
        Ok(_) | Err(_) => Target::Blocked,
    }
}

/// Creates the file exclusively, so a link that appeared meanwhile is never followed, and fills it
/// with `write`. If the write fails, the file that was just made (and only that one) is removed again,
/// so no half file stays.
fn create_new<F>(path: &Path, write: F) -> std::io::Result<()>
where
    F: FnOnce(&mut File) -> std::io::Result<()>,
{
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, super::consts::INSTRUCTION_EXPORT_MODE);
    let mut file = options.open(path)?;
    let filled = write(&mut file).and_then(|()| file.sync_all());
    if filled.is_err() {
        drop(file);
        let _ = fs::remove_file(path);
    }
    filled
}

/// Writes the text into the new file `path`; see `create_new`.
fn create_with_text(path: &Path, text: &str) -> std::io::Result<()> {
    create_new(path, |file| file.write_all(text.as_bytes()))
}

/// Creates a file with a fill that fails, to test that nothing stays behind.
#[cfg(test)]
pub(super) fn create_failing(path: &Path) -> std::io::Result<()> {
    create_new(path, |file| {
        file.write_all(b"half")?;
        Err(std::io::Error::other("disk full"))
    })
}

/// Writes the export. A file that exists is replaced only with `replace`.
///
/// # Errors
/// `INS-104` if the name is not allowed, the file is a link or not a file, or cannot be written.
pub(super) fn write_export(
    root: &Path,
    name: &str,
    (text, replace): (&str, bool),
) -> Result<Wrote, CodedError> {
    let name = export_name(name)?;
    let path = root.join(name);
    if !export_exists(root, name)? {
        return match create_with_text(&path, text) {
            Ok(()) => Ok(Wrote::Written),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(Wrote::Exists),
            Err(_) => Err(refused()),
        };
    }
    if !replace {
        return Ok(Wrote::Exists);
    }
    let temp = temp_file::beside(&path);
    let moved = write_temp(&temp, &path, text).and_then(|()| fs::rename(&temp, &path));
    if moved.is_err() {
        let _ = fs::remove_file(&temp);
    }
    moved.map(|()| Wrote::Written).map_err(|_| refused())
}
