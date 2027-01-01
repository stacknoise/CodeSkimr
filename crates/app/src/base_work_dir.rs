//! The work folder of a base scan (ADR 0305): `<data>/base-work/<hash>/` with a lock file
//! `<hash>.lock` beside it. The hash is made of the project number and the commit, so a name
//! never comes from a request and never holds a path.
//!
//! The folder holds a foreign tree for the time of one scan and is deleted at the end, also when
//! the scan fails or is cancelled (the guard deletes it when it is dropped). A folder that a
//! crash left behind is deleted at the start of the next base scan, but only if its lock is free:
//! a lock that is held belongs to a scan that is running. Lock files are never removed while the
//! program runs: removing one while another run has just opened the old file would give two runs
//! a lock each (the same rule as for the scan locks). One exception: an empty lock file that is
//! older than a week, has no folder and is free is removed, while its lock is held, and a claim
//! checks after it took a lock that the file is still the one at its path.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, ProjectId};

#[cfg(unix)]
use crate::consts::{BASE_DIR_MODE, BASE_LOCK_MODE};
use crate::consts::{
    BASE_WORK_DIR, BASE_WORK_HASH_SEPARATOR, BASE_WORK_LOCK_KEEP, BASE_WORK_LOCK_SUFFIX,
    BASE_WORK_LOCK_TRIES,
};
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
        let lock = lock_file(&lock_path)?;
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

/// Opens and locks the lock file at `path`. A file that was removed after it was opened (the
/// cleanup of old lock files) is not the lock any more: the file is opened again.
fn lock_file(path: &Path) -> Result<File, CodedError> {
    lock_file_with(path, &|| {})
}

/// [`lock_file`] with a call between opening and locking, where a test replaces the file.
fn lock_file_with(path: &Path, between: &dyn Fn()) -> Result<File, CodedError> {
    for _ in 0..BASE_WORK_LOCK_TRIES {
        let lock = open_lock(path).map_err(|_| failed())?;
        between();
        match fs4::FileExt::try_lock(&lock) {
            Ok(()) => {}
            Err(fs4::TryLockError::WouldBlock) => {
                return Err(CodedError::new(ErrorCode::SnapshotInProgress));
            }
            Err(fs4::TryLockError::Error(_)) => return Err(failed()),
        }
        if same_file(&lock, path) {
            return Ok(lock);
        }
        let _unlocked = fs4::FileExt::unlock(&lock);
    }
    Err(failed())
}

/// Whether `path` still names the file that `open` holds.
fn same_file(open: &File, path: &Path) -> bool {
    let (Ok(held), Ok(named)) = (open.metadata(), fs::metadata(path)) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        held.dev() == named.dev() && held.ino() == named.ino()
    }
    #[cfg(not(unix))]
    {
        // Nothing removes a lock file on this system, so the name still stands for the file.
        let _ = (&held, &named);
        true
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
    #[cfg(unix)]
    remove_old_locks(&base);
}

/// Removes the lock files that are empty, older than `BASE_WORK_LOCK_KEEP`, have no folder beside
/// them and are free. The file is removed while its lock is held, and `claim` checks the file
/// again after it took a lock, so no two runs can end up with a lock each. Only on Unix: the
/// identity of a file cannot be compared in stable Rust on Windows, so the files stay there.
#[cfg(unix)]
fn remove_old_locks(base: &Path) {
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let work = path
            .to_str()
            .and_then(|name| name.strip_suffix(BASE_WORK_LOCK_SUFFIX));
        let Some(work) = work else {
            continue;
        };
        if is_old_and_empty(&entry) && !Path::new(work).exists() {
            remove_idle_lock(&path);
        }
    }
}

#[cfg(unix)]
fn is_old_and_empty(entry: &fs::DirEntry) -> bool {
    let Ok(meta) = entry.metadata() else {
        return false;
    };
    let age = meta
        .modified()
        .ok()
        .and_then(|time| SystemTime::now().duration_since(time).ok());
    meta.is_file() && meta.len() == 0 && age.is_some_and(|age| age >= BASE_WORK_LOCK_KEEP)
}

/// Removes the lock file at `path` if nobody holds it.
#[cfg(unix)]
fn remove_idle_lock(path: &Path) {
    // A link under the name is not opened (and not locked): the open fails and the link stays.
    let mut options = File::options();
    options.read(true).write(true);
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW);
    let Ok(lock) = options.open(path) else {
        return;
    };
    if fs4::FileExt::try_lock(&lock).is_err() {
        return;
    }
    if same_file(&lock, path) {
        let _removed = fs::remove_file(path);
    }
    let _unlocked = fs4::FileExt::unlock(&lock);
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
    // A link under the name is not followed: the open fails (the same rule as for the cleanup).
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(BASE_LOCK_MODE).custom_flags(libc::O_NOFOLLOW);
    }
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
        let locations = Locations {
            data_dir: root.path().join("data"),
            languages_dir: std::path::PathBuf::new(),
            user_config: None,
            bases: Vec::new(),
            program_dir: None,
        };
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

    /// A lock file in the base folder whose age is `days` days, with no folder beside it.
    fn aged_lock(locations: &Locations, name: &str, days: u64) -> PathBuf {
        let base = base_dir(locations);
        make_private_dir(&base).unwrap();
        let path = base.join([name, BASE_WORK_LOCK_SUFFIX].concat());
        let file = open_lock(&path).unwrap();
        let old = SystemTime::now() - std::time::Duration::from_secs(days * 24 * 60 * 60);
        file.set_modified(old).unwrap();
        path
    }

    #[test]
    fn an_old_empty_free_lock_file_without_a_folder_is_removed() {
        let (_root, locations) = world();
        let old = aged_lock(&locations, "old", 8);
        let young = aged_lock(&locations, "young", 1);
        sweep_leftovers(&locations);
        assert!(!old.exists(), "an old, empty, free lock file goes");
        assert!(young.exists(), "a young one stays");
    }

    #[test]
    fn an_old_lock_file_that_is_held_stays() {
        let (_root, locations) = world();
        let held = aged_lock(&locations, "held", 8);
        let guard = open_lock(&held).unwrap();
        fs4::FileExt::try_lock(&guard).unwrap();
        sweep_leftovers(&locations);
        assert!(held.exists(), "a lock that is held is never removed");
        fs4::FileExt::unlock(&guard).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_lock_file_that_was_replaced_under_a_claim_is_not_the_lock_any_more() {
        let (_root, locations) = world();
        let path = aged_lock(&locations, "swapped", 0);
        let open = open_lock(&path).unwrap();
        assert!(same_file(&open, &path));
        fs::remove_file(&path).unwrap();
        open_lock(&path).unwrap();
        assert!(
            !same_file(&open, &path),
            "the name now stands for another file"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_claim_opens_the_lock_file_again_when_it_was_replaced_under_it() {
        let (_root, locations) = world();
        let path = aged_lock(&locations, "again", 0);
        let calls = std::cell::Cell::new(0);
        let lock = lock_file_with(&path, &|| {
            calls.set(calls.get() + 1);
            if calls.get() == 1 {
                fs::remove_file(&path).unwrap();
                open_lock(&path).unwrap();
            }
        })
        .unwrap();
        assert_eq!(calls.get(), 2, "the first file was not the lock any more");
        assert!(same_file(&lock, &path), "the lock is the file at the path");
    }

    #[test]
    fn a_folder_without_a_lock_file_is_swept_too() {
        let (_root, locations) = world();
        let orphan = base_dir(&locations).join("orphan");
        fs::create_dir_all(orphan.join("deep")).unwrap();
        sweep_leftovers(&locations);
        assert!(!orphan.exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_under_the_name_of_a_lock_file_is_neither_opened_nor_removed() {
        let (root, _locations) = world();
        let real = root.path().join("real");
        fs::write(&real, "").unwrap();
        let link = root.path().join("old.lock");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        remove_idle_lock(&link);
        assert!(fs::symlink_metadata(&link).is_ok(), "the link stays");
        assert!(real.exists());
        // A plain lock file that nobody holds is still removed.
        let plain = root.path().join("plain.lock");
        fs::write(&plain, "").unwrap();
        remove_idle_lock(&plain);
        assert!(!plain.exists());
        // The lock file that a claim or a sweep makes is not opened through a link either.
        assert!(open_lock(&link).is_err());
        assert!(open_lock(&root.path().join("new.lock")).is_ok());
    }
}
