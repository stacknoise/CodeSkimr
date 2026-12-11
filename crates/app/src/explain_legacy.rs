//! The file of the old storage of the kept answers of the AI explanation (before ADR 0212).

use std::fs;
use std::path::Path;

use codeskimr_codes::ErrorCode;

use crate::consts::EXPLAIN_AI_CACHE_FILE;

/// Deletes `explain-ai-cache.json` of the data folder at the first start after the update. Its
/// answers hold no symbol and no project, so they are not imported. A file that is not there is
/// fine; one that cannot be removed is a warning (`APP-201`), the next start tries again.
pub(crate) fn remove_old_cache_file(data_dir: &Path) {
    match fs::remove_file(data_dir.join(EXPLAIN_AI_CACHE_FILE)) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => tracing::warn!(code = ErrorCode::DataDirUnavailable.id()),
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
        remove_old_cache_file(dir.path());
    }
}
