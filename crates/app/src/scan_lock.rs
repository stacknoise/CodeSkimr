//! The scan lock of a project, as a file lock in the data folder.
//!
//! The app, the terminal and an MCP server of one user write the same project file. A scan takes
//! an exclusive lock on a file of its own project before it reads the first id, and holds it to
//! its end. The system frees the lock when the program ends, also on a crash, so a lock that can
//! be taken belongs to nobody. The file itself is never removed: removing it while another program
//! has just opened the old one would give two programs a lock each.

use std::fs::{self, File};
use std::io;
use std::path::PathBuf;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ScanLockGuard, ScanLocks};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::ProjectId;

use crate::consts::{SCAN_LOCK_DIR, SCAN_LOCK_SUFFIX};
use crate::locations::Locations;

/// Hands out the scan locks of the projects of one data folder.
#[derive(Debug, Clone)]
pub struct FileScanLocks {
    folder: PathBuf,
}

impl FileScanLocks {
    /// The locks live in a folder of the data folder of `locations`.
    #[must_use]
    pub fn new(locations: &Locations) -> Self {
        Self {
            folder: locations.data_dir.join(SCAN_LOCK_DIR),
        }
    }

    /// The lock file of `project`.
    #[must_use]
    pub fn path_of(&self, project: ProjectId) -> PathBuf {
        self.folder
            .join(format!("{}{SCAN_LOCK_SUFFIX}", project.get()))
    }

    fn open(&self, project: ProjectId) -> io::Result<File> {
        fs::create_dir_all(&self.folder)?;
        // Read and write access: Windows refuses to lock a file that was opened for appending.
        File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.path_of(project))
    }
}

/// Keeps the lock until it is dropped.
struct Held(File);

impl Drop for Held {
    fn drop(&mut self) {
        let _unlocked = fs4::FileExt::unlock(&self.0);
    }
}

impl ScanLocks for FileScanLocks {
    fn try_lock(&self, project: ProjectId) -> Result<ScanLockGuard, CodedError> {
        let file = self
            .open(project)
            .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))?;
        match fs4::FileExt::try_lock(&file) {
            Ok(()) => Ok(ScanLockGuard::new(Box::new(Held(file)))),
            Err(fs4::TryLockError::WouldBlock) => {
                Err(CodedError::new(ErrorCode::SnapshotInProgress))
            }
            Err(fs4::TryLockError::Error(_)) => {
                Err(CodedError::new(ErrorCode::UnexpectedInternalError))
            }
        }
    }
}

/// A lock that is always free, for tests of code that takes the lock but does not test it.
#[cfg(test)]
pub(crate) struct FreeLocks;

#[cfg(test)]
impl ScanLocks for FreeLocks {
    fn try_lock(&self, _project: ProjectId) -> Result<ScanLockGuard, CodedError> {
        Ok(ScanLockGuard::new(Box::new(())))
    }
}

#[cfg(test)]
impl FileScanLocks {
    /// The locks in `folder`, for tests.
    pub(crate) fn in_folder(folder: &std::path::Path) -> Self {
        Self {
            folder: folder.join(SCAN_LOCK_DIR),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeskimr_codes::Coded as _;

    fn locks_in(folder: &tempfile::TempDir) -> FileScanLocks {
        FileScanLocks {
            folder: folder.path().join(SCAN_LOCK_DIR),
        }
    }

    #[test]
    fn a_second_lock_of_the_same_project_is_refused_until_the_first_is_dropped() {
        let folder = tempfile::tempdir().unwrap();
        let (first, second) = (locks_in(&folder), locks_in(&folder));
        let project = ProjectId::new(7);
        let held = first.try_lock(project).unwrap();
        let refused = second.try_lock(project).err().unwrap();
        assert_eq!(refused.code(), ErrorCode::SnapshotInProgress);
        drop(held);
        assert!(second.try_lock(project).is_ok());
    }

    #[test]
    fn locks_of_different_projects_do_not_meet() {
        let folder = tempfile::tempdir().unwrap();
        let locks = locks_in(&folder);
        let _one = locks.try_lock(ProjectId::new(1)).unwrap();
        assert!(locks.try_lock(ProjectId::new(2)).is_ok());
    }
}
