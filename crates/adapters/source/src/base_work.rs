//! Writing the tree of a commit into a work folder, for the scan of the base of a comparison
//! (ADR 0305).
//!
//! The tree is written by this code, not by a Git program: no `worktree`, no checkout, no index,
//! so the clone is not changed. The clone is opened like every repository the reader looks at
//! (`refs::open`), and the rules of `CommitText` hold: the commit, every tree and every file are
//! checked for size and delta chain before they are decoded, a link, a submodule and anything that
//! is not a regular file is skipped, and no attribute, filter or text conversion is looked at.
//!
//! Every name comes from a foreign tree. A name is written only if it is harmless on every system
//! (no `..`, no separator, no `:`, no control character, no trailing dot or space, no `.git` in
//! any spelling, no device name of Windows). Two names that differ only by case or by Unicode form
//! count as one on every system: the second is skipped and counted, never written over the first.
//! The project files of `CodeSkimr` are never written, in no folder of the tree, so a foreign file
//! of that name never reaches the program. The folder is made with the rights of the user only,
//! each folder is checked with `lstat` before something is written into it, and a file is
//! created, never opened over an existing one.

use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::error::CodedError;
use codeskimr_application::rules::BASELINE_FILE;
use codeskimr_application::sub_projects::is_portable_name;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, RelativePath};
use gix::bstr::ByteSlice;
use gix::{ObjectId, Repository};
use unicode_normalization::UnicodeNormalization;

use crate::commit_text::{root_tree, tree_in};
use crate::consts::{
    BASE_DISK_FACTOR, BASE_FORBIDDEN_NAME_CHARS, BASE_NAME_MAX_BYTES, BASE_PATH_MAX_LEN,
    BASE_PLACE_NAMES, BASE_TRAILING_CHARS, RELATIVE_PATH_SEPARATOR,
};
use crate::refs::{kept, open, readable};
use crate::text::not_found;

/// How much of a tree is written; a tree over a limit stops with `CMP-405`.
#[derive(Debug, Clone, Copy)]
pub struct BaseLimits {
    /// The most entries of the tree, folders and skipped ones included; a tree that points to the
    /// same subtree many times is stopped by it.
    pub entries: u64,
    /// The most files.
    pub files: u64,
    /// The most bytes of all files together.
    pub bytes: u64,
    /// The most bytes of one file; a bigger file is skipped and counted.
    pub file_bytes: u64,
    /// The most levels of folders below the root.
    pub depth: usize,
    /// The most milliseconds of the whole writing.
    pub millis: u64,
}

/// Where the tree is written.
#[derive(Debug, Clone, Copy)]
pub struct BaseTarget<'a> {
    /// The work folder; it must not exist yet.
    pub folder: &'a Path,
    /// Folders the work folder may not lie in or contain (the clone, the project folder).
    pub apart_from: &'a [&'a Path],
    /// The free bytes of the disk of the work folder, as the caller read them.
    pub free_bytes: u64,
}

/// What was written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BaseWritten {
    /// How many files.
    pub files: u64,
    /// How many bytes.
    pub bytes: u64,
    /// How many entries were skipped: links, submodules, names that are not harmless, name
    /// collisions, files over their limit, project files of `CodeSkimr`.
    pub skipped: u64,
}

fn failed() -> CodedError {
    CodedError::new(ErrorCode::BaseWorkFailed)
}

/// Writes the tree of `commit` (or of its folder `sub`) of the clone into `target.folder`.
///
/// If the writing fails, whatever was written is removed again.
///
/// # Errors
/// `SRC-201` if the commit, the clone or the sub path is not there or may not be read; `CMP-405`
/// for a tree over a limit, a disk without room, or a folder that cannot be made.
pub fn write_base_tree(
    clone: &Path,
    (commit, sub): (&CommitHash, Option<&RelativePath>),
    target: &BaseTarget<'_>,
    limits: &BaseLimits,
) -> Result<BaseWritten, CodedError> {
    check_target(clone, target, limits)?;
    let repository = open(clone).ok_or_else(not_found)?;
    let mut tree = root_tree(&repository, commit)?;
    if let Some(sub) = sub {
        for name in sub.as_str().split(RELATIVE_PATH_SEPARATOR) {
            let entry = tree.find_entry(name).ok_or_else(not_found)?;
            if !entry.mode().is_tree() {
                return Err(not_found());
            }
            tree = tree_in(&repository, entry.object_id())?;
        }
    }
    make_folder(target.folder, true)?;
    let mut writer = Writer::new(&repository, limits);
    let done = writer.tree_into(&tree, target.folder, 0, 0);
    match done {
        Ok(()) => Ok(writer.written),
        Err(error) => {
            // Best effort: what is left is removed by the cleanup at the next start.
            let _ = fs::remove_dir_all(target.folder);
            Err(error)
        }
    }
}

/// Checks where the tree goes before anything is made. The places are compared as they really
/// are on the disk (links resolved), not as they are written.
fn check_target(
    clone: &Path,
    target: &BaseTarget<'_>,
    limits: &BaseLimits,
) -> Result<(), CodedError> {
    let room = limits.bytes.saturating_mul(BASE_DISK_FACTOR);
    let folder = resolved(target.folder).ok_or_else(failed)?;
    let inside = target
        .apart_from
        .iter()
        .chain(std::iter::once(&clone))
        .any(|other| {
            fs::canonicalize(other).map_or(true, |real| {
                folder.starts_with(&real) || real.starts_with(&folder)
            })
        });
    if inside || target.folder.exists() || target.free_bytes < room {
        return Err(failed());
    }
    Ok(())
}

/// The place `path` has on the disk: the part that exists with its links resolved, then the rest
/// as it is written. A part that goes up (`..`) is refused.
fn resolved(path: &Path) -> Option<PathBuf> {
    if path.components().any(|part| part == Component::ParentDir) {
        return None;
    }
    let mut rest = Vec::new();
    let mut known = path;
    while !known.exists() {
        rest.push(known.file_name()?);
        known = known.parent()?;
    }
    let mut real = fs::canonicalize(known).ok()?;
    real.extend(rest.iter().rev());
    Some(real)
}

/// Makes a folder with the rights of the user only; `parents` also makes the folders above it that
/// are not there yet, with the same rights.
fn make_folder(path: &Path, parents: bool) -> Result<(), CodedError> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, crate::consts::BASE_DIR_MODE);
    if parents && let Some(parent) = path.parent() {
        builder
            .recursive(true)
            .create(parent)
            .map_err(|_| failed())?;
    }
    builder.recursive(false).create(path).map_err(|_| failed())
}

/// Whether `path` is a real folder and no link.
fn is_real_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir() && !meta.is_symlink())
}

/// Whether a name may be written on every system.
fn is_writable_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    !name.is_empty()
        && name.len() <= BASE_NAME_MAX_BYTES
        && !BASE_PLACE_NAMES.contains(&name)
        && !name.ends_with(BASE_TRAILING_CHARS)
        && !name
            .chars()
            .any(|c| !kept(c) || BASE_FORBIDDEN_NAME_CHARS.contains(&c))
        && is_portable_name(name)
        && lower != PROJECT_CONFIG_FILE
        && lower != BASELINE_FILE
}

/// The name as it counts for a collision: the same for names that differ only by case or by the
/// Unicode form.
fn collision_key(name: &str) -> String {
    name.to_lowercase().nfc().collect()
}

struct Writer<'r> {
    repository: &'r Repository,
    limits: &'r BaseLimits,
    deadline: Instant,
    entries: u64,
    written: BaseWritten,
}

impl<'r> Writer<'r> {
    fn new(repository: &'r Repository, limits: &'r BaseLimits) -> Self {
        Self {
            repository,
            limits,
            deadline: Instant::now() + Duration::from_millis(limits.millis),
            entries: u64::default(),
            written: BaseWritten::default(),
        }
    }

    /// Writes the entries of `tree` into the folder `dir`, which `path_len` bytes of path lead to.
    fn tree_into(
        &mut self,
        tree: &gix::Tree<'_>,
        dir: &Path,
        depth: usize,
        path_len: usize,
    ) -> Result<(), CodedError> {
        if depth > self.limits.depth || !is_real_folder(dir) {
            return Err(failed());
        }
        let mut seen = HashSet::new();
        for entry in tree.iter() {
            let entry = entry.map_err(|_| failed())?;
            self.entries += 1;
            if Instant::now() >= self.deadline || self.entries > self.limits.entries {
                return Err(failed());
            }
            let name = entry.filename().to_str().ok();
            let fits = name.is_some_and(|n| path_len + n.len() < BASE_PATH_MAX_LEN);
            let Some(name) = name.filter(|n| fits && is_writable_name(n)) else {
                self.written.skipped += 1;
                continue;
            };
            if !seen.insert(collision_key(name)) {
                self.written.skipped += 1;
                continue;
            }
            let (mode, id) = (entry.mode(), entry.object_id());
            let path = dir.join(name);
            let next = path_len + name.len() + 1;
            if mode.is_tree() {
                self.folder_into(id, &path, depth, next)?;
            } else if mode.is_blob() {
                self.file_into(id, &path)?;
            } else {
                self.written.skipped += 1;
            }
        }
        Ok(())
    }

    fn folder_into(
        &mut self,
        id: ObjectId,
        path: &Path,
        depth: usize,
        path_len: usize,
    ) -> Result<(), CodedError> {
        let tree = tree_in(self.repository, id).map_err(|_| failed())?;
        make_folder(path, false)?;
        self.tree_into(&tree, path, depth + 1, path_len)
    }

    fn file_into(&mut self, id: ObjectId, path: &Path) -> Result<(), CodedError> {
        // An object that is not there makes the tree incomplete, so the base would be compared
        // without it: that is a failure and no skipped file.
        let size = self
            .repository
            .find_header(id)
            .map_err(|_| failed())?
            .size();
        if size > self.limits.file_bytes || !readable(self.repository, id, self.limits.file_bytes) {
            self.written.skipped += 1;
            return Ok(());
        }
        let bytes = self.written.bytes.saturating_add(size);
        if self.written.files >= self.limits.files || bytes > self.limits.bytes {
            return Err(failed());
        }
        let blob = self.repository.find_blob(id).map_err(|_| failed())?;
        create_file(path, &blob.data)?;
        self.written.files += 1;
        self.written.bytes = bytes;
        Ok(())
    }
}

/// Makes a new file with the rights of the user only; an existing file or link is never opened.
fn create_file(path: &Path, data: &[u8]) -> Result<(), CodedError> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, crate::consts::BASE_FILE_MODE);
    let mut file = options.open(path).map_err(|_| failed())?;
    file.write_all(data).map_err(|_| failed())
}
