//! The recent history of a repository, read only (ADR 0263, blueprint S-07).
//!
//! The same rules as for the refs hold: the repository is opened with the isolated options of
//! `gix` only if it may be read (`refs::open`), nothing is written and no program is started. On
//! top of them the history is bounded in time, in the number of commits, in the size of a commit
//! object, in the length of a delta chain and in the files a commit may list. Only the first
//! parent is followed, so a merge counts once and the branches it brought in do not repeat it.
//! Every text comes from a foreign repository and is cleaned here; masking secrets in it is the
//! job of the store, which has the rules for that.

use std::path::Path;
use std::time::{Duration, Instant};

use codeskimr_domain::{CommitHash, GitCommitRead};
use gix::bstr::ByteSlice;
use gix::revision::walk::Sorting;
use gix::traverse::commit::simple::CommitTimeOrder;
use gix::{ObjectId, Repository};

use crate::consts::{
    MAX_AUTHOR_READ_CHARS, MAX_COMMIT_OBJECT_BYTES, MAX_COMMIT_PATHS, MAX_DELTA_CHAIN,
    MAX_HISTORY_COMMITS, MAX_HISTORY_MS, MAX_HISTORY_TEXT_READ_CHARS,
};
use crate::refs::{kept, open};

/// The commits of the first-parent history of `folder`, newest first, that are not older than
/// `since` (seconds since the Unix epoch). `None` if `folder` has no repository that may be read.
/// If a limit is hit, the commits read so far are returned: a later run reads the rest.
#[must_use]
pub fn read_history(folder: &Path, since: i64) -> Option<Vec<GitCommitRead>> {
    let repository = open(folder)?;
    let head = repository.head_id().ok()?.detach();
    let sorting = Sorting::ByCommitTimeCutoff {
        order: CommitTimeOrder::NewestFirst,
        seconds: since,
    };
    let walk = repository
        .rev_walk([head])
        .first_parent_only()
        .sorting(sorting)
        .all()
        .ok()?;
    let deadline = Instant::now() + Duration::from_millis(MAX_HISTORY_MS);
    let mut commits = Vec::new();
    for step in walk {
        if commits.len() >= MAX_HISTORY_COMMITS || Instant::now() > deadline {
            break;
        }
        let Ok(info) = step else { break };
        match read_commit(&repository, info.id) {
            Some(commit) if commit.committed >= since => commits.push(commit),
            Some(_) => {}
            None => break,
        }
    }
    Some(commits)
}

/// Whether the object `id` may be read: it is there, small and not deep in a pack.
fn readable(repository: &Repository, id: ObjectId) -> bool {
    repository.find_header(id).is_ok_and(|header| {
        let chain = header.num_deltas().unwrap_or_default();
        header.size() <= MAX_COMMIT_OBJECT_BYTES && chain <= MAX_DELTA_CHAIN
    })
}

/// The commit `id` without anything the limits forbid; `None` if it cannot be read.
fn read_commit(repository: &Repository, id: ObjectId) -> Option<GitCommitRead> {
    if !readable(repository, id) {
        return None;
    }
    let commit = repository.find_commit(id).ok()?;
    let author = commit.author().ok()?;
    let committed = commit.time().ok()?.seconds;
    let subject = commit
        .message_raw_sloppy()
        .lines()
        .next()
        .unwrap_or_default();
    Some(GitCommitRead {
        hash: CommitHash::new(id.to_hex().to_string()).ok()?,
        committed,
        author_email: clean(&author.email.to_str_lossy(), MAX_AUTHOR_READ_CHARS),
        author_name: clean(&author.name.to_str_lossy(), MAX_AUTHOR_READ_CHARS),
        subject: clean(&subject.to_str_lossy(), MAX_HISTORY_TEXT_READ_CHARS),
        paths: changed_paths(repository, &commit).unwrap_or_default(),
    })
}

/// The files `commit` changed against its first parent. Empty for a merge (more than one
/// parent) and for a commit that touches more than `MAX_COMMIT_PATHS` files; `None` if a tree
/// cannot be read.
fn changed_paths(repository: &Repository, commit: &gix::Commit<'_>) -> Option<Vec<String>> {
    let mut parents = commit.parent_ids();
    let first = parents.next();
    if parents.next().is_some() {
        return Some(Vec::new());
    }
    let tree = commit.tree().ok()?;
    let before = match first {
        Some(parent) => {
            if !readable(repository, parent.detach()) {
                return None;
            }
            Some(repository.find_commit(parent).ok()?.tree().ok()?)
        }
        None => None,
    };
    let changes = repository
        .diff_tree_to_tree(before.as_ref(), Some(&tree), gix::diff::Options::default())
        .ok()?;
    if changes.len() > MAX_COMMIT_PATHS {
        return Some(Vec::new());
    }
    Some(
        changes
            .iter()
            .map(|change| {
                clean(
                    &change.location().to_str_lossy(),
                    MAX_HISTORY_TEXT_READ_CHARS,
                )
            })
            .filter(|path| !path.is_empty())
            .collect(),
    )
}

/// `raw` without control and format characters, trimmed and cut at `limit` characters.
fn clean(raw: &str, limit: usize) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|character| kept(*character))
        .take(limit)
        .collect();
    cleaned.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    fn git(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .current_dir(dir)
            .args([
                "-c",
                "user.name=Ada Lovelace",
                "-c",
                "user.email=ada@example.com",
            ])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    fn commit_file(dir: &Path, name: &str, message: &str) {
        std::fs::write(dir.join(name), name).unwrap();
        git(dir, &["add", name]);
        git(dir, &["commit", "-q", "-m", message]);
    }

    #[test]
    fn the_history_lists_commits_newest_first_with_their_files() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        commit_file(dir.path(), "a.txt", "first\n\nbody");
        commit_file(dir.path(), "b.txt", "second");
        let commits = read_history(dir.path(), 0).unwrap();
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].subject, "second");
        assert_eq!(commits[0].paths, ["b.txt"]);
        assert_eq!(commits[1].subject, "first");
        assert_eq!(commits[1].author_email, "ada@example.com");
        assert_eq!(commits[1].author_name, "Ada Lovelace");
    }

    #[test]
    fn nothing_older_than_the_cutoff_is_read() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        commit_file(dir.path(), "a.txt", "one");
        assert!(read_history(dir.path(), i64::MAX).unwrap().is_empty());
    }

    #[test]
    fn a_commit_of_many_files_lists_none() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        for index in 0..=MAX_COMMIT_PATHS {
            std::fs::write(dir.path().join(format!("f{index}.txt")), "x").unwrap();
        }
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "all"]);
        let commits = read_history(dir.path(), 0).unwrap();
        assert!(commits[0].paths.is_empty());
    }

    #[test]
    fn a_folder_without_a_repository_has_no_history() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read_history(dir.path(), 0).is_none());
    }

    #[test]
    fn the_debug_text_of_a_commit_shows_no_person() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        commit_file(dir.path(), "a.txt", "one");
        let text = format!("{:?}", read_history(dir.path(), 0).unwrap());
        assert!(!text.contains("ada@example.com") && !text.contains("Lovelace"));
    }

    #[test]
    fn a_subject_loses_control_and_format_characters() {
        assert_eq!(clean("fi\u{202E}x\u{1b}[31m ", 100), "fix[31m");
    }
}
