//! Keeps the references that the fetches of a base left in a clone to the newest ones (issue #2519).
//!
//! Every name that was asked for leaves a reference below `refs/codeskimr/base/` (and its objects),
//! and the normal fetch does not touch them, so they only grow. The newest are kept, because a
//! second scan against the same base finds the commit through them; the older ones are asked for
//! again when they are needed. "Newest" is the time the file was written, not the last use, and git
//! does not write a reference again that the fetch found unchanged, so the fetch marks the reference
//! it just checked as written now before the rest is pruned. Only loose reference files are removed,
//! a link is not followed, and every failure is ignored: what stays is removed by the next fetch.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::consts::{BASE_REFS_DIR, BASE_REFS_KEEP, GIT_DIR_NAME};

/// Removes the oldest base references of the clone at `clone` beyond the newest `BASE_REFS_KEEP`,
/// after the reference `target` that the fetch just asked for was marked as the newest.
pub(super) fn prune_base_refs(clone: &Path, target: Option<&str>) {
    if let Some(target) = target {
        touch(&clone.join(GIT_DIR_NAME).join(target));
    }
    prune_to(clone, BASE_REFS_KEEP);
}

/// Marks the loose reference file at `path` as written now; a link or a missing file is left.
fn touch(path: &Path) {
    let is_file = fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file());
    if is_file && let Ok(file) = fs::File::options().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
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
