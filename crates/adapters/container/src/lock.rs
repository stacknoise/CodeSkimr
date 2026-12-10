//! Tells a run that is still alive from the leftover of a process that is gone (ADR 0138, rule 16).
//!
//! Every run takes an exclusive lock on a file of its own before it makes anything in the
//! engine, and holds it until the run is removed. The system frees the lock when the process ends,
//! also on a crash, so a run whose lock can be taken is dead and a run whose lock cannot be taken
//! is alive. Nothing is guessed from times or process numbers.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use crate::consts::{PRIVATE_DIR_MODE, RUN_LOCK_DIR, RUN_LOCK_SUFFIX};

/// The lock of a run that is alive; the file is removed when the lock is dropped.
#[derive(Debug)]
pub(crate) struct RunLock {
    file: File,
    path: PathBuf,
}

fn lock_path(data_dir: &Path, run_id: &str) -> PathBuf {
    data_dir
        .join(RUN_LOCK_DIR)
        .join(format!("{run_id}{RUN_LOCK_SUFFIX}"))
}

/// Makes the folder of the lock files private to the user (0700 where the system has modes), so
/// nobody else can delete a lock file (every run would look dead) or hold one for ever.
fn private_dir(folder: &Path) -> io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, PRIVATE_DIR_MODE);
    builder.create(folder)
}

impl RunLock {
    /// Takes the lock of the run `run_id`.
    ///
    /// The lock comes before the first object of the run in the engine, and that order must not
    /// change: the sweep of another process only looks at ids that already have objects, so it
    /// never sees a lock file that is made but not yet locked.
    ///
    /// # Errors
    /// The error of the file system, or `WouldBlock` if another process holds the lock of that id.
    pub(crate) fn acquire(data_dir: &Path, run_id: &str) -> io::Result<Self> {
        let path = lock_path(data_dir, run_id);
        if let Some(folder) = path.parent() {
            private_dir(folder)?;
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)?;
        fs4::FileExt::try_lock(&file).map_err(|error| match error {
            fs4::TryLockError::WouldBlock => io::Error::from(io::ErrorKind::WouldBlock),
            fs4::TryLockError::Error(error) => error,
        })?;
        Ok(Self { file, path })
    }
}

impl Drop for RunLock {
    fn drop(&mut self) {
        let _removed = std::fs::remove_file(&self.path);
        let _unlocked = fs4::FileExt::unlock(&self.file);
    }
}

/// Removes the lock file of a dead run, after its objects are gone from the engine; while
/// something of it is left, the file stays and the next start finds the run again.
pub(crate) fn forget(data_dir: &Path, run_id: &str) {
    let _removed = std::fs::remove_file(lock_path(data_dir, run_id));
}

/// Whether the run `run_id` is gone: it has no lock file, or nobody holds the lock. A lock that
/// cannot be examined counts as alive, so nothing is removed on a doubt.
pub(crate) fn is_dead(data_dir: &Path, run_id: &str) -> bool {
    let path = lock_path(data_dir, run_id);
    match OpenOptions::new().write(true).open(&path) {
        Err(error) => error.kind() == io::ErrorKind::NotFound,
        Ok(file) => match fs4::FileExt::try_lock(&file) {
            Ok(()) => {
                let _unlocked = fs4::FileExt::unlock(&file);
                true
            }
            Err(_) => false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn a_run_that_holds_its_lock_is_alive_and_one_that_let_go_is_dead() {
        let folder = tempfile::tempdir().unwrap();
        let lock = RunLock::acquire(folder.path(), ID).unwrap();
        assert!(!is_dead(folder.path(), ID));
        drop(lock);
        assert!(is_dead(folder.path(), ID));
    }

    #[test]
    fn a_run_without_a_lock_file_is_dead() {
        let folder = tempfile::tempdir().unwrap();
        assert!(is_dead(folder.path(), ID));
    }

    #[test]
    fn the_lock_of_an_id_is_taken_only_once() {
        let folder = tempfile::tempdir().unwrap();
        let _first = RunLock::acquire(folder.path(), ID).unwrap();
        let second = RunLock::acquire(folder.path(), ID);
        assert_eq!(second.unwrap_err().kind(), io::ErrorKind::WouldBlock);
    }

    #[test]
    fn the_file_of_a_crashed_run_stays_until_it_is_forgotten() {
        let folder = tempfile::tempdir().unwrap();
        // A file that nobody holds: what a crash leaves behind.
        std::fs::create_dir_all(folder.path().join(RUN_LOCK_DIR)).unwrap();
        let path = lock_path(folder.path(), ID);
        std::fs::write(&path, "").unwrap();
        assert!(is_dead(folder.path(), ID));
        assert!(path.exists());
        forget(folder.path(), ID);
        assert!(!path.exists());
    }
}
