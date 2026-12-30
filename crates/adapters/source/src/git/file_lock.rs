//! The lock file of a clone: the turn to fetch that holds against another process too (issue
//! #2518). It lies next to the clone folder, not in it, because a fetch swaps the folder.

use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::Duration;

use codeskimr_application::cancel::CancelToken;

use super::cancelled;
use crate::consts::{CANCEL_POLL_MS, CLONE_LOCK_SUFFIX};
use crate::error::SourceError;

/// The lock file that belongs to the clone folder `target`.
pub(super) fn lock_file_of(target: &Path) -> PathBuf {
    let mut name = OsString::from(target.as_os_str());
    name.push(CLONE_LOCK_SUFFIX);
    PathBuf::from(name)
}

/// Waits for the exclusive lock of the file of `target`; a cancel ends the wait. The lock is
/// held as long as the returned file is open, and the system lets go of it if the process ends.
/// The file itself stays, since removing it would let two holders lock two different files; it is
/// empty, and it also stays when the clone is removed. Like every file of the cache folder it is
/// made by the program in a folder that only the user writes, so a link under its name is not
/// a case that this has to guard against.
pub(super) fn take_file(target: &Path, cancel: &CancelToken) -> Result<File, SourceError> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock_file_of(target))
        .map_err(|error| SourceError::git_failed(&error))?;
    loop {
        match fs4::FileExt::try_lock(&file) {
            Ok(()) => return Ok(file),
            Err(fs4::TryLockError::WouldBlock) if cancel.is_cancelled() => {
                return Err(cancelled());
            }
            Err(fs4::TryLockError::WouldBlock) => {
                std::thread::sleep(Duration::from_millis(CANCEL_POLL_MS));
            }
            Err(fs4::TryLockError::Error(error)) => return Err(SourceError::git_failed(&error)),
        }
    }
}
