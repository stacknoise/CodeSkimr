//! Keeps the references that the fetches of a base left in a clone to the newest ones (issue #2519).
//!
//! Every name that was asked for leaves a reference below `refs/codeskimr/base/` (and its objects),
//! and the normal fetch does not touch them, so they only grow. The newest are kept, because a
//! second scan against the same base finds the commit through them; the older ones are asked for
//! again when they are needed. Only loose reference files are removed, a link is not followed, and
//! every failure is ignored: what stays is removed by the next fetch.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::consts::{BASE_REFS_DIR, BASE_REFS_KEEP, GIT_DIR_NAME};

/// Removes the oldest base references of the clone at `clone` beyond the newest `BASE_REFS_KEEP`.
pub(super) fn prune_base_refs(clone: &Path) {
    prune_to(clone, BASE_REFS_KEEP);
}

fn prune_to(clone: &Path, keep: usize) {
    let mut found = Vec::new();
    collect(&clone.join(GIT_DIR_NAME).join(BASE_REFS_DIR), &mut found);
    if found.len() <= keep {
        return;
    }
    found.sort_by(|left, right| right.cmp(left));
    for (_, path) in found.into_iter().skip(keep) {
        let _ = fs::remove_file(path);
    }
}

/// The reference files below `dir` with the time they were written; a link is not followed.
fn collect(dir: &Path, found: &mut Vec<(SystemTime, PathBuf)>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            collect(&path, found);
        } else if let (true, Ok(time)) = (meta.is_file(), meta.modified()) {
            found.push((time, path));
        }
    }
}

#[cfg(test)]
#[path = "base_prune_tests.rs"]
mod tests;
