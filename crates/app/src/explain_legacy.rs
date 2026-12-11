//! The file of the old storage of the kept answers of the AI explanation (before ADR 0212).

use std::fs;
use std::path::Path;

use codeskimr_application::error::CodedError;
use codeskimr_codes::{Coded, ErrorCode};

use crate::consts::EXPLAIN_AI_CACHE_FILE;

/// Deletes `explain-ai-cache.json` of the data folder. Its answers hold no symbol and no project,
/// so they are not imported. A file that is not there is fine.
///
/// # Errors
///
/// `APP-201` if the file exists and cannot be removed.
pub(crate) fn forget_old_cache_file(data_dir: &Path) -> Result<(), CodedError> {
    match fs::remove_file(data_dir.join(EXPLAIN_AI_CACHE_FILE)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(CodedError::new(ErrorCode::DataDirUnavailable)),
    }
}

/// The same for the folder of the settings file `file`, which lies in the data folder.
///
/// # Errors
///
/// `APP-201` if the file exists and cannot be removed.
pub(crate) fn forget_old_cache_file_beside(file: &Path) -> Result<(), CodedError> {
    forget_old_cache_file(file.parent().unwrap_or(file))
}

/// The same at the first start after the update; a file that cannot be removed is a warning, the
/// next start (or "forget everything") tries again.
pub(crate) fn remove_old_cache_file(data_dir: &Path) {
    if let Err(error) = forget_old_cache_file(data_dir) {
        tracing::warn!(code = error.code().id());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_of_the_old_storage_is_deleted_and_a_missing_one_is_fine() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join(EXPLAIN_AI_CACHE_FILE);
        std::fs::write(&old, "{\"entries\":[]}").unwrap();
        remove_old_cache_file(dir.path());
        assert!(!old.exists());
        assert!(forget_old_cache_file(dir.path()).is_ok());
        std::fs::create_dir(&old).unwrap();
        assert!(forget_old_cache_file(dir.path()).is_err());
    }
}
