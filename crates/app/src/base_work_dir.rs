//! The work folder of a base scan (ADR 0305): `<data>/base-work/<hash>/` with a lock file
//! `<hash>.lock` beside it. The hash is made of the project number and the commit, so a name
//! never comes from a request and never holds a path.
//!
//! The folder holds a foreign tree for the time of one scan and is deleted at the end, also when
//! the scan fails or is cancelled (the guard deletes it when it is dropped). A folder that a
//! crash left behind is deleted at the start of the next base scan, but only if its lock is free:
//! a lock that is held belongs to a scan that is running. Lock files are never removed while the
//! program runs: removing one while another run has just opened the old file would give two runs
//! a lock each (the same rule as for the scan locks).

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, ProjectId};

#[cfg(unix)]
use crate::consts::{BASE_DIR_MODE, BASE_LOCK_MODE};
use crate::consts::{BASE_WORK_DIR, BASE_WORK_HASH_SEPARATOR, BASE_WORK_LOCK_SUFFIX};
use crate::locations::Locations;

/// The work folder of one base scan, held under its lock until it is dropped.
#[derive(Debug)]
pub(crate) struct BaseWorkDir {
    tree: PathBuf,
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
        make_private_dir(&base)?;
        let name = folder_name(project, commit);
        let lock_path = base.join([name.as_str(), BASE_WORK_LOCK_SUFFIX].concat());
        let lock = open_lock(&lock_path).map_err(|_| failed())?;
        match fs4::FileExt::try_lock(&lock) {
            Ok(()) => {}
            Err(fs4::TryLockError::WouldBlock) => {
                return Err(CodedError::new(ErrorCode::SnapshotInProgress));
            }
            Err(fs4::TryLockError::Error(_)) => return Err(failed()),
        }
        let tree = base.join(name);
        remove_tree(&tree);
        Ok(Self { tree, lock })
    }

    /// The folder that the tree is written into.
    pub(crate) fn tree(&self) -> &Path {
        &self.tree
    }
}

impl Drop for BaseWorkDir {
    fn drop(&mut self) {
        remove_tree(&self.tree);
        let _unlocked = fs4::FileExt::unlock(&self.lock);
    }
}

/// Deletes the folders that no running scan holds: a crash or a kill left them. A folder whose
/// lock is held stays. The lock of a folder is taken through its lock file (made if it is missing,
/// so that a folder without one is swept too); lock files stay.
pub(crate) fn sweep_leftovers(locations: &Locations) {
    let base = base_dir(locations);
    let Ok(entries) = fs::read_dir(&base) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            sweep_one(&path);
        }
    }
}

/// Deletes `tree` if nobody holds its lock.
fn sweep_one(tree: &Path) {
    let mut lock_name = tree.as_os_str().to_owned();
    lock_name.push(BASE_WORK_LOCK_SUFFIX);
    let Ok(lock) = open_lock(Path::new(&lock_name)) else {
        return;
    };
    if fs4::FileExt::try_lock(&lock).is_err() {
        return;
    }
    remove_tree(tree);
    let _unlocked = fs4::FileExt::unlock(&lock);
}

/// Opens the lock file, making it if it is missing, with the rights of the user only.
pub(crate) fn open_lock(path: &Path) -> std::io::Result<File> {
    let mut options = File::options();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, BASE_LOCK_MODE);
    options.open(path)
}

/// Makes the folder of all work folders, for the user only.
pub(crate) fn make_private_dir(dir: &Path) -> Result<(), CodedError> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, BASE_DIR_MODE);
    builder.create(dir).map_err(|_| failed())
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
    let number = project.get().to_string();
    let text = [number.as_str(), BASE_WORK_HASH_SEPARATOR, commit.as_str()].concat();
    blake3::hash(text.as_bytes()).to_hex().to_string()
}

fn failed() -> CodedError {
    CodedError::new(ErrorCode::BaseWorkFailed)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use codeskimr_codes::Coded as _;

    pub(crate) fn world() -> (tempfile::TempDir, Locations) {
        let root = tempfile::tempdir().unwrap();
        let locations = crate::mcp_http_tests::locations(&root.path().join("data"));
        (root, locations)
    }

    fn commit() -> CommitHash {
        CommitHash::new("0123456789abcdef0123456789abcdef01234567").unwrap()
    }

    #[test]
    fn a_folder_goes_with_its_guard_and_the_lock_file_stays() {
        let (_root, locations) = world();
        let work = BaseWorkDir::claim(&locations, ProjectId::new(1), &commit()).unwrap();
        let tree = work.tree().to_path_buf();
        fs::create_dir_all(&tree).unwrap();
        drop(work);
        assert!(!tree.exists());
        let mut lock = tree.into_os_string();
        lock.push(BASE_WORK_LOCK_SUFFIX);
        assert!(Path::new(&lock).exists(), "a lock file is never removed");
    }

    #[test]
    fn a_second_claim_and_a_sweep_leave_the_folder_of_a_running_scan_alone() {
        let (_root, locations) = world();
        let work = BaseWorkDir::claim(&locations, ProjectId::new(1), &commit()).unwrap();
        fs::create_dir_all(work.tree()).unwrap();
        fs::write(work.tree().join("file.txt"), "x").unwrap();
        let second = BaseWorkDir::claim(&locations, ProjectId::new(1), &commit()).unwrap_err();
        assert_eq!(second.code(), ErrorCode::SnapshotInProgress);
        sweep_leftovers(&locations);
        assert!(work.tree().join("file.txt").exists());
        let other = BaseWorkDir::claim(&locations, ProjectId::new(2), &commit()).unwrap();
        assert_ne!(other.tree(), work.tree());
    }

    #[test]
    fn a_folder_without_a_lock_file_is_swept_too() {
        let (_root, locations) = world();
        let orphan = base_dir(&locations).join("orphan");
        fs::create_dir_all(orphan.join("deep")).unwrap();
        sweep_leftovers(&locations);
        assert!(!orphan.exists());
    }
}
