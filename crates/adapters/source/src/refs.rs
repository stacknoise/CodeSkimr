//! Branch, commit and tag of a repository, read only (ADR 0263, blueprint S-07).
//!
//! Nothing here writes to a repository or starts a program. The repository is opened with the
//! isolated options of `gix` (no user or system configuration, no `include`), only if its owner is
//! the user, `.git` is a folder of its own (no link, no `gitdir:` file, no worktree), nothing
//! inside it that matters is a link and it borrows no objects from elsewhere. What is read is
//! bounded in time, in the number of tags, in the size of an object and in the length of a chain.
//! Names come from a foreign repository, so they are cleaned before use.
//!
//! Residual risk: a link that appears between the checks and the opening of the repository is not
//! caught (a race of the kind S-07 names for the paths of the instructions). What it could reach
//! is read as refs, and for the history (`history.rs`) as commit metadata and file names, which
//! are stored for the project; no file content is ever stored.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use codeskimr_domain::{CommitHash, RefLabel, ScanRefs};
use gix::object::Kind;
use gix::{ObjectId, Repository};

use crate::consts::{
    ALTERNATES_FILE, COMMONDIR_FILE, FORMAT_CHARACTERS, GIT_DIR_NAME, GIT_OPTIONAL_PLAIN_FILES,
    GIT_PLAIN_FILES, GIT_PLAIN_FOLDERS, MAX_DELTA_CHAIN, MAX_LABEL_READ_CHARS, MAX_PEEL_DEPTH,
    MAX_TAG_OBJECT_BYTES, MAX_TAG_SEARCH_MS, MAX_TAGS_READ,
};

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
    let tag = tag_at(&repository, commit, MAX_TAGS_READ).and_then(|name| label(&name));
    let hash = CommitHash::new(commit.to_hex().to_string()).ok()?;
    Some((hash, ScanRefs { branch, tag }))
}

/// The refs of the clone in `clone`, whose branch is `branch`: the loader knows it, the clone only
/// has to tell the tag.
pub(crate) fn of_clone(clone: &Path, branch: &str) -> ScanRefs {
    let tag = open(clone)
        .and_then(|repository| {
            let commit = repository.head_id().ok()?.detach();
            tag_at(&repository, commit, MAX_TAGS_READ)
        })
        .and_then(|name| label(&name));
    ScanRefs {
        branch: label(branch),
        tag,
    }
}

/// Whether `path` is a real file or folder, as `folder` says, and not a link.
fn is_plain(path: &Path, folder: bool) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| {
        let kind = meta.file_type();
        !kind.is_symlink()
            && (if folder {
                kind.is_dir()
            } else {
                kind.is_file()
            })
    })
}

/// Whether the folder `git_dir` has the shape of a repository of its own: no worktree, no
/// borrowed objects, and no link where a name is looked up.
fn stands_alone(git_dir: &Path) -> bool {
    let nothing_else = [COMMONDIR_FILE, ALTERNATES_FILE]
        .iter()
        .all(|name| fs::symlink_metadata(git_dir.join(name)).is_err());
    let optional_plain = GIT_OPTIONAL_PLAIN_FILES.iter().all(|name| {
        let path = git_dir.join(name);
        fs::symlink_metadata(&path).is_err() || is_plain(&path, false)
    });
    nothing_else
        && optional_plain
        && GIT_PLAIN_FILES
            .iter()
            .all(|name| is_plain(&git_dir.join(name), false))
        && GIT_PLAIN_FOLDERS
            .iter()
            .all(|name| is_plain(&git_dir.join(name), true))
}

/// Opens the repository of `folder` if it may be read.
pub(crate) fn open(folder: &Path) -> Option<Repository> {
    let git_dir = folder.join(GIT_DIR_NAME);
    // `symlink_metadata` does not follow a link, so a link or a file named `.git` is refused.
    if !is_plain(&git_dir, true) || !stands_alone(&git_dir) {
        return None;
    }
    let options = gix::open::Options::isolated().bail_if_untrusted(true);
    gix::open_opts(folder, options).ok()
}

/// The commit a ref points at, through at most `MAX_PEEL_DEPTH` tag objects; `None` if an object
/// is missing, too big, too deep in a pack, or not a commit or a tag.
pub(crate) fn commit_of(repository: &Repository, target: ObjectId) -> Option<ObjectId> {
    let mut id = target;
    for _ in 0..MAX_PEEL_DEPTH {
        let header = repository.find_header(id).ok()?;
        if header
            .num_deltas()
            .is_some_and(|depth| depth > MAX_DELTA_CHAIN)
        {
            return None;
        }
        match header.kind() {
            Kind::Commit => return Some(id),
            Kind::Tag if header.size() <= MAX_TAG_OBJECT_BYTES => {
                let tag = repository.find_object(id).ok()?.try_into_tag().ok()?;
                id = tag.target_id().ok()?.detach();
            }
            _ => return None,
        }
    }
    None
}

/// The name of a tag that points at `commit`, the last of them by name. At most `limit` tags are
/// looked at and the search stops after `MAX_TAG_SEARCH_MS`.
fn tag_at(repository: &Repository, commit: ObjectId, limit: usize) -> Option<String> {
    let deadline = Instant::now() + Duration::from_millis(MAX_TAG_SEARCH_MS);
    let platform = repository.references().ok()?;
    let tags = platform.tags().ok()?;
    let mut names: Vec<String> = Vec::new();
    for tag in tags.flatten().take(limit) {
        if Instant::now() > deadline {
            break;
        }
        let Some(target) = tag.target().try_id().map(ToOwned::to_owned) else {
            continue;
        };
        if target == commit || commit_of(repository, target) == Some(commit) {
            names.push(tag.name().shorten().to_string());
        }
    }
    names.sort();
    names.pop()
}

/// Whether `character` may stay in a name: no control character and none that only changes how a
/// text is drawn.
fn kept(character: char) -> bool {
    !character.is_control()
        && !FORMAT_CHARACTERS
            .iter()
            .any(|range| range.contains(&character))
}

/// The name without control and format characters, cut at `MAX_LABEL_READ_CHARS`; `None` if
/// nothing is left of it. The app masks secrets in it and shortens it (ADR 0263).
fn label(raw: &str) -> Option<RefLabel> {
    RefLabel::new(clean_text(raw, MAX_LABEL_READ_CHARS)).ok()
}

/// `raw` without control and format characters, trimmed and cut at `limit` characters.
pub(crate) fn clean_text(raw: &str, limit: usize) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|character| kept(*character))
        .take(limit)
        .collect();
    cleaned.trim().to_owned()
}

/// Whether the object `id` may be read: it is there, no bigger than `max` and not deep in a pack.
pub(crate) fn readable(repository: &gix::Repository, id: ObjectId, max: u64) -> bool {
    repository.find_header(id).is_ok_and(|header| {
        let chain = header.num_deltas().unwrap_or_default();
        header.size() <= max && chain <= MAX_DELTA_CHAIN
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing_git::git;

    #[test]
    fn only_the_first_tags_by_name_are_looked_at() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        git(dir.path(), &["commit", "-q", "--allow-empty", "-m", "one"]);
        for name in ["a1", "a2", "z3"] {
            git(dir.path(), &["tag", name]);
        }
        let repository = open(dir.path()).unwrap();
        let commit = repository.head_id().unwrap().detach();
        assert_eq!(tag_at(&repository, commit, 3).as_deref(), Some("z3"));
        assert_eq!(tag_at(&repository, commit, 2).as_deref(), Some("a2"));
    }

    #[test]
    fn a_name_loses_control_and_format_characters() {
        let name = label("ma\u{202E}in\u{1b}[31m\n").unwrap();
        assert_eq!(name.as_str(), "main[31m");
        assert!(label("\u{200B}\u{FEFF}").is_none());
    }
}
