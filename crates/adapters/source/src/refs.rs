//! Branch, commit and tag of a repository, read only (ADR 0263, blueprint S-07).
//!
//! Nothing here writes to a repository or starts a program. The repository is opened with the
//! isolated options of `gix` (no user or system configuration, no `include`), only if its owner is
//! the user, `.git` is a folder of its own (no link, no `gitdir:` file) and it borrows no objects
//! from elsewhere. Names come from a foreign repository, so they are cleaned before use.

use std::fs;
use std::path::Path;

use codeskimr_domain::{CommitHash, RefLabel, ScanRefs};
use gix::{ObjectId, Repository};

use crate::consts::{ALTERNATES_FILE, GIT_DIR_NAME, MAX_LABEL_CHARS, MAX_TAGS_READ};

/// The commit and the refs of the repository in `folder`; `None` if `folder` has no repository
/// that may be read, no commit yet, or anything about it is unusual.
pub(crate) fn of_folder(folder: &Path) -> Option<(CommitHash, ScanRefs)> {
    let repository = open(folder)?;
    let commit = repository.head_id().ok()?.detach();
    let branch = repository
        .head_name()
        .ok()
        .flatten()
        .and_then(|name| label(&name.shorten().to_string()));
    let tag = tag_at(&repository, commit).and_then(|name| label(&name));
    let hash = CommitHash::new(commit.to_hex().to_string()).ok()?;
    Some((hash, ScanRefs { branch, tag }))
}

/// The refs of the clone in `clone`, whose branch is `branch`: the loader knows it, the clone only
/// has to tell the tag.
pub(crate) fn of_clone(clone: &Path, branch: &str) -> ScanRefs {
    let tag = open(clone)
        .and_then(|repository| {
            let commit = repository.head_id().ok()?.detach();
            tag_at(&repository, commit)
        })
        .and_then(|name| label(&name));
    ScanRefs {
        branch: label(branch),
        tag,
    }
}

/// Opens the repository of `folder` if it may be read.
fn open(folder: &Path) -> Option<Repository> {
    let git_dir = folder.join(GIT_DIR_NAME);
    // `symlink_metadata` does not follow a link, so a link or a file named `.git` is refused.
    if !fs::symlink_metadata(&git_dir).ok()?.is_dir() {
        return None;
    }
    if fs::symlink_metadata(git_dir.join(ALTERNATES_FILE)).is_ok() {
        return None;
    }
    let options = gix::open::Options::isolated().bail_if_untrusted(true);
    gix::open_opts(folder, options).ok()
}

/// The name of a tag that points at `commit`, the last of them by name.
fn tag_at(repository: &Repository, commit: ObjectId) -> Option<String> {
    let platform = repository.references().ok()?;
    let tags = platform.tags().ok()?;
    let mut names: Vec<String> = tags
        .flatten()
        .take(MAX_TAGS_READ)
        .filter_map(|mut tag| {
            let target = tag.peel_to_id().ok()?.detach();
            (target == commit).then(|| tag.name().shorten().to_string())
        })
        .collect();
    names.sort();
    names.pop()
}

/// The name without control characters, cut to the longest length that is kept; `None` if nothing
/// is left of it.
fn label(raw: &str) -> Option<RefLabel> {
    let cleaned: String = raw
        .chars()
        .filter(|character| !character.is_control())
        .take(MAX_LABEL_CHARS)
        .collect();
    RefLabel::new(cleaned.trim()).ok()
}
