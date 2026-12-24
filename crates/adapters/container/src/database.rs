//! The compilation database of a run: found in the project, rewritten for the container, checked
//! and kept as bytes. These bytes, and no second copy, are what the container gets (ADR 0186).

use std::io::Read;
use std::path::Path;

use crate::compile_db::{check_compile_db, rewrite_root};
use crate::consts::{COMPILE_DB_LIMIT_BYTES, PROJECT_DIR};
use crate::error::DbProblem;

/// The checked database of the project at `root` (the first of `places` that exists), with its paths written for the container.
///
/// # Errors
/// [`DbProblem`] if there is none, it is too large or not a plain file, or the check refuses it.
pub fn prepare_database(root: &Path, places: &[&str]) -> Result<Vec<u8>, DbProblem> {
    let text = read_first(root, places)?;
    let mut hosts = vec![root.to_string_lossy().into_owned()];
    hosts.extend(
        root.canonicalize()
            .ok()
            .map(|real| real.to_string_lossy().into_owned()),
    );
    let mut rewritten = text;
    for host in hosts {
        rewritten = rewrite_root(&rewritten, &host, PROJECT_DIR).map_err(DbProblem::Refused)?;
    }
    check_compile_db(&rewritten, PROJECT_DIR).map_err(DbProblem::Refused)?;
    Ok(rewritten.into_bytes())
}

/// The text of the first place that holds a plain file. The folder of the file, with its links
/// resolved, must lie inside the project: a folder `out` that is a link to somewhere else is
/// refused, not followed.
fn read_first(root: &Path, places: &[&str]) -> Result<String, DbProblem> {
    let found = places
        .iter()
        .map(|place| root.join(place))
        .find(|path| std::fs::symlink_metadata(path).is_ok());
    let path = found.ok_or(DbProblem::Missing)?;
    let real_root = root.canonicalize().map_err(|_| DbProblem::Unreadable)?;
    let inside = path
        .parent()
        .and_then(|folder| folder.canonicalize().ok())
        .is_some_and(|folder| folder.starts_with(&real_root));
    let plain = std::fs::symlink_metadata(&path).is_ok_and(|found| found.is_file());
    if !inside || !plain {
        return Err(DbProblem::Unreadable);
    }
    let mut bytes = Vec::new();
    std::fs::File::open(&path)
        .and_then(|file| {
            file.take(COMPILE_DB_LIMIT_BYTES + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|_| DbProblem::Unreadable)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > COMPILE_DB_LIMIT_BYTES {
        return Err(DbProblem::TooLarge);
    }
    String::from_utf8(bytes).map_err(|_| DbProblem::Unreadable)
}
