//! The work folder of a base scan (ADR 0305): `<data>/base-work/<hash>/` with a lock file
//! `<hash>.lock` beside it. The hash is made of the project number and the commit, so a name
//! never comes from a request and never holds a path.
//!
//! The folder holds a foreign tree for the time of one scan and is deleted at the end, also when
//! the scan fails or is cancelled (the guard deletes it when it is dropped). A folder that a
//! crash left behind is deleted at the start of the next base scan, but only if its lock is free:
//! a lock that is held belongs to a scan that is running.

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, ProjectId};

use crate::consts::{BASE_WORK_DIR, BASE_WORK_LOCK_SUFFIX};
use crate::locations::Locations;

/// The work folder of one base scan, held under its lock until it is dropped.
#[derive(Debug)]
pub(crate) struct BaseWorkDir {
    tree: PathBuf,
    lock_path: PathBuf,
    lock: File,
}

impl BaseWorkDir {
    /// Takes the lock of the work folder for `commit` of `project`, deletes what an earlier run
    /// left there and returns the guard. The folder itself is not made: the writer of the tree
    /// makes it.
    ///
    /// # Errors
    /// `CMP-405` if the base folder or the lock cannot be made, the code of a scan that is
    /// running already (`SnapshotInProgress`) if another run holds the lock.
    pub(crate) fn claim(
        locations: &Locations,
        project: ProjectId,
        commit: &CommitHash,
    ) -> Result<Self, CodedError> {
        let base = base_dir(locations);
        fs::create_dir_all(&base).map_err(|_| failed())?;
        let name = folder_name(project, commit);
        let lock_path = base.join(format!("{name}{BASE_WORK_LOCK_SUFFIX}"));
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|_| failed())?;
        match fs4::FileExt::try_lock(&lock) {
            Ok(()) => {}
            Err(fs4::TryLockError::WouldBlock) => {
                return Err(CodedError::new(ErrorCode::SnapshotInProgress));
            }
            Err(fs4::TryLockError::Error(_)) => return Err(failed()),
        }
        let tree = base.join(name);
        remove_tree(&tree);
        Ok(Self {
            tree,
            lock_path,
            lock,
        })
    }

    /// The folder that the tree is written into.
    pub(crate) fn tree(&self) -> &Path {
        &self.tree
    }
}

impl Drop for BaseWorkDir {
    fn drop(&mut self) {
        remove_tree(&self.tree);
        let _removed = fs::remove_file(&self.lock_path);
        let _unlocked = fs4::FileExt::unlock(&self.lock);
    }
}

/// Deletes the folders that no running scan holds: a crash or a kill left them. A folder whose
/// lock is held stays, and so does everything that is no folder of a work folder.
pub(crate) fn sweep_leftovers(locations: &Locations) {
    let base = base_dir(locations);
    let Ok(entries) = fs::read_dir(&base) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_lock = path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().ends_with(BASE_WORK_LOCK_SUFFIX));
        if is_lock {
            sweep_one(&path);
        }
    }
}

/// Deletes the folder that belongs to the lock file `lock_path` if the lock is free.
fn sweep_one(lock_path: &Path) {
    let Ok(lock) = File::options().read(true).write(true).open(lock_path) else {
        return;
    };
    if fs4::FileExt::try_lock(&lock).is_err() {
        return;
    }
    remove_tree(&lock_path.with_extension(String::default()));
    let _removed = fs::remove_file(lock_path);
    let _unlocked = fs4::FileExt::unlock(&lock);
}

/// Deletes `tree` without following a link: a link is removed, never entered.
fn remove_tree(tree: &Path) {
    match fs::symlink_metadata(tree) {
        Ok(meta) if meta.is_dir() => {
            let _removed = fs::remove_dir_all(tree);
        }
        Ok(_) => {
            let _removed = fs::remove_file(tree);
        }
        Err(_) => {}
    }
}

/// The folder that holds all work folders.
pub(crate) fn base_dir(locations: &Locations) -> PathBuf {
    locations.data_dir.join(BASE_WORK_DIR)
}

/// The name of the folder: a hash of the project number and the commit.
fn folder_name(project: ProjectId, commit: &CommitHash) -> String {
    let text = format!("{}:{}", project.get(), commit.as_str());
    blake3::hash(text.as_bytes()).to_hex().to_string()
}

fn failed() -> CodedError {
    CodedError::new(ErrorCode::BaseWorkFailed)
}
