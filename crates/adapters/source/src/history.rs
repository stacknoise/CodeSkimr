//! The recent history of a repository, read only (ADR 0263, blueprint S-07).
//!
//! The same rules as for the refs hold: the repository is opened with the isolated options of
//! `gix` only if it may be read (`refs::open`), nothing is written and no program is started. On
//! top of them the history is bounded in time, in the number of commits, in the size of a commit
//! or tree object, in the length of a delta chain and in the files a commit may list. The chain
//! of first parents is walked by hand, so that the size of every commit is checked before it is
//! decoded; a merge counts once and the branches it brought in do not repeat it. Commits are
//! handed over in batches, so the memory does not grow with the history.
//!
//! Every text comes from a foreign repository and is cleaned here (control and format characters
//! removed, length bounded). Masking secrets (S-01) is the job of the caller, which does it before
//! it stores anything; the bounds here are wide enough that a secret is not cut in half.
//!
//! The walk ends at the first commit older than `since`: a commit with a forged old date hides
//! what lies behind it. A commit that cannot be read ends the walk too and the result says so
//! ([`HistoryEnd::Truncated`]); the history is never taken for complete then.

use std::ops::ControlFlow;
use std::path::Path;
use std::time::{Duration, Instant};

use codeskimr_domain::{CommitHash, GitCommitRead};
use gix::ObjectId;
use gix::Repository;
use gix::bstr::ByteSlice;

use crate::consts::{
    HISTORY_BATCH, MAX_AUTHOR_READ_CHARS, MAX_COMMIT_OBJECT_BYTES, MAX_COMMIT_PATHS,
    MAX_DELTA_CHAIN, MAX_HISTORY_COMMITS, MAX_HISTORY_MS, MAX_HISTORY_PATH_CHARS,
    MAX_HISTORY_SUBJECT_READ_CHARS, MAX_TREE_OBJECT_BYTES,
};
use crate::refs::{kept, open};

/// How a reading of the history ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryEnd {
    /// The walk reached the cutoff or the first commit of the history.
    Complete,
    /// A limit was hit or an object could not be read: older commits are missing.
    Truncated,
}

/// The bounds of one reading; the production values are in `consts`.
#[derive(Debug, Clone, Copy)]
struct Limits {
    commits: usize,
    millis: u64,
}

/// Reads the first-parent history of `folder`, newest first, down to commits not older than
/// `since` (seconds since the Unix epoch), and hands it to `sink` in batches. `None` if `folder`
/// has no repository that may be read.
#[must_use]
pub fn read_history(
    folder: &Path,
    since: i64,
    sink: &mut dyn FnMut(Vec<GitCommitRead>),
) -> Option<HistoryEnd> {
    let limits = Limits {
        commits: MAX_HISTORY_COMMITS,
        millis: MAX_HISTORY_MS,
    };
    read_bounded(folder, since, limits, sink)
}

fn read_bounded(
    folder: &Path,
    since: i64,
    limits: Limits,
    sink: &mut dyn FnMut(Vec<GitCommitRead>),
) -> Option<HistoryEnd> {
    let repository = open(folder)?;
    let mut next = Some(repository.head_id().ok()?.detach());
    let deadline = Instant::now() + Duration::from_millis(limits.millis);
    let (mut batch, mut count) = (Vec::new(), 0_usize);
    let mut end = HistoryEnd::Complete;
    while let Some(id) = next {
        if count >= limits.commits || Instant::now() > deadline {
            end = HistoryEnd::Truncated;
            break;
        }
        let Some(step) = read_commit(&repository, id) else {
            // A parent that is not there is the edge of a shallow clone; anything else is a
            // commit that may not be read.
            if repository.find_header(id).is_ok() {
                end = HistoryEnd::Truncated;
            }
            break;
        };
        if step.commit.committed < since {
            break;
        }
        next = step.parent;
        batch.push(step.commit);
        count += 1;
        if batch.len() >= HISTORY_BATCH {
            sink(std::mem::take(&mut batch));
        }
    }
    if !batch.is_empty() {
        sink(batch);
    }
    Some(end)
}

/// A commit and the commit it follows.
struct Step {
    commit: GitCommitRead,
    parent: Option<ObjectId>,
}

/// Whether the object `id` may be read: it is there, no bigger than `max` and not deep in a pack.
fn readable(repository: &Repository, id: ObjectId, max: u64) -> bool {
    repository.find_header(id).is_ok_and(|header| {
        let chain = header.num_deltas().unwrap_or_default();
        header.size() <= max && chain <= MAX_DELTA_CHAIN
    })
}

/// The commit `id` and its first parent; `None` if it cannot be read within the limits.
fn read_commit(repository: &Repository, id: ObjectId) -> Option<Step> {
    if !readable(repository, id, MAX_COMMIT_OBJECT_BYTES) {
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
    let parent = commit.parent_ids().next().map(gix::Id::detach);
    let read = GitCommitRead {
        hash: CommitHash::new(id.to_hex().to_string()).ok()?,
        committed,
        author_email: clean(&author.email.to_str_lossy(), MAX_AUTHOR_READ_CHARS),
        author_name: clean(&author.name.to_str_lossy(), MAX_AUTHOR_READ_CHARS),
        subject: clean(&subject.to_str_lossy(), MAX_HISTORY_SUBJECT_READ_CHARS),
        paths: changed_paths(repository, &commit).unwrap_or_default(),
    };
    Some(Step {
        commit: read,
        parent,
    })
}

/// The tree of the commit `id`, if the commit and its tree may be read.
fn tree_of(repository: &Repository, id: ObjectId) -> Option<gix::Tree<'_>> {
    if !readable(repository, id, MAX_COMMIT_OBJECT_BYTES) {
        return None;
    }
    let tree_id = repository.find_commit(id).ok()?.tree_id().ok()?.detach();
    readable(repository, tree_id, MAX_TREE_OBJECT_BYTES)
        .then(|| repository.find_tree(tree_id).ok())?
}

/// The files `commit` changed against its first parent. Empty for a merge (more than one parent),
/// for a commit that touches more than `MAX_COMMIT_PATHS` files (the comparison stops there, so a
/// huge change costs no more than a small one) and for a commit whose trees may not be read.
fn changed_paths(repository: &Repository, commit: &gix::Commit<'_>) -> Option<Vec<String>> {
    let mut parents = commit.parent_ids();
    let first = parents.next();
    if parents.next().is_some() {
        return Some(Vec::new());
    }
    let after = tree_of(repository, commit.id)?;
    let before = match first {
        Some(parent) => tree_of(repository, parent.detach())?,
        None => repository.empty_tree(),
    };
    let mut paths: Vec<String> = Vec::new();
    let mut over = false;
    let mut platform = before.changes().ok()?;
    platform.options(|options| {
        options.track_rewrites(None);
    });
    platform
        .for_each_to_obtain_tree(&after, |change| {
            if paths.len() >= MAX_COMMIT_PATHS {
                over = true;
                return Ok(ControlFlow::Break(()));
            }
            paths.push(clean(
                &change.location().to_str_lossy(),
                MAX_HISTORY_PATH_CHARS,
            ));
            Ok(ControlFlow::Continue(()))
        })
        .ok()?;
    paths.retain(|path| !path.is_empty());
    Some(if over { Vec::new() } else { paths })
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

    fn init() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        dir
    }

    fn commit_file(dir: &Path, name: &str, message: &str) {
        std::fs::write(dir.join(name), name).unwrap();
        git(dir, &["add", name]);
        git(dir, &["commit", "-q", "-m", message]);
    }

    fn read_all(
        dir: &Path,
        since: i64,
        limits: Limits,
    ) -> (Vec<GitCommitRead>, Option<HistoryEnd>) {
        let mut all = Vec::new();
        let end = read_bounded(dir, since, limits, &mut |batch| all.extend(batch));
        (all, end)
    }

    const WIDE: Limits = Limits {
        commits: 1_000,
        millis: 60_000,
    };

    #[test]
    fn the_history_lists_commits_newest_first_with_their_files() {
        let dir = init();
        commit_file(dir.path(), "a.txt", "first\n\nbody");
        commit_file(dir.path(), "b.txt", "second");
        let (commits, end) = read_all(dir.path(), 0, WIDE);
        assert_eq!(end, Some(HistoryEnd::Complete));
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].subject, "second");
        assert_eq!(commits[0].paths, ["b.txt"]);
        assert_eq!(commits[1].subject, "first");
        assert_eq!(
            commits[1].paths,
            ["a.txt"],
            "the first commit lists its files"
        );
        assert_eq!(commits[1].author_email, "ada@example.com");
        assert_eq!(commits[1].author_name, "Ada Lovelace");
    }

    #[test]
    fn nothing_older_than_the_cutoff_is_read_and_the_cutoff_second_itself_is() {
        let dir = init();
        commit_file(dir.path(), "a.txt", "one");
        let (all, _) = read_all(dir.path(), 0, WIDE);
        let time = all[0].committed;
        assert_eq!(read_all(dir.path(), time + 1, WIDE).0, Vec::new());
        assert_eq!(read_all(dir.path(), time, WIDE).0.len(), 1);
    }

    #[test]
    fn only_the_first_parent_is_followed_and_a_merge_lists_no_files() {
        let dir = init();
        commit_file(dir.path(), "a.txt", "base");
        git(dir.path(), &["checkout", "-q", "-b", "side"]);
        commit_file(dir.path(), "side.txt", "on the side");
        git(dir.path(), &["checkout", "-q", "main"]);
        commit_file(dir.path(), "main.txt", "on main");
        git(
            dir.path(),
            &["merge", "-q", "--no-ff", "-m", "merged", "side"],
        );
        let (commits, _) = read_all(dir.path(), 0, WIDE);
        let subjects: Vec<&str> = commits.iter().map(|c| c.subject.as_str()).collect();
        assert_eq!(subjects, ["merged", "on main", "base"]);
        assert_eq!(commits[0].paths, Vec::<String>::new());
    }

    #[test]
    fn a_commit_of_many_files_lists_none() {
        let dir = init();
        for index in 0..=MAX_COMMIT_PATHS {
            std::fs::write(dir.path().join(format!("f{index}.txt")), "x").unwrap();
        }
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "all"]);
        assert_eq!(
            read_all(dir.path(), 0, WIDE).0[0].paths,
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_count_limit_ends_the_reading_and_says_so() {
        let dir = init();
        for name in ["a", "b", "c"] {
            commit_file(dir.path(), name, name);
        }
        let limits = Limits { commits: 2, ..WIDE };
        let (commits, end) = read_all(dir.path(), 0, limits);
        assert_eq!(commits.len(), 2);
        assert_eq!(end, Some(HistoryEnd::Truncated));
    }

    #[test]
    fn the_time_limit_ends_the_reading_and_says_so() {
        let dir = init();
        commit_file(dir.path(), "a", "a");
        let limits = Limits { millis: 0, ..WIDE };
        std::thread::sleep(Duration::from_millis(5));
        let (_, end) = read_all(dir.path(), 0, limits);
        assert_eq!(end, Some(HistoryEnd::Truncated));
    }

    #[test]
    fn a_commit_object_over_the_limit_ends_the_reading_and_says_so() {
        let dir = init();
        commit_file(dir.path(), "a", "small");
        let huge = "x".repeat(usize::try_from(MAX_COMMIT_OBJECT_BYTES).unwrap() + 1);
        std::fs::write(dir.path().join("b"), "b").unwrap();
        std::fs::write(dir.path().join("message.txt"), &huge).unwrap();
        git(dir.path(), &["add", "b"]);
        git(dir.path(), &["commit", "-q", "-F", "message.txt"]);
        let (commits, end) = read_all(dir.path(), 0, WIDE);
        assert_eq!(commits, Vec::new(), "the newest commit is the big one");
        assert_eq!(end, Some(HistoryEnd::Truncated));
    }

    #[test]
    fn a_commit_object_over_the_limit_as_a_parent_is_not_decoded_for_its_tree() {
        let dir = init();
        let huge = "x".repeat(usize::try_from(MAX_COMMIT_OBJECT_BYTES).unwrap() + 1);
        std::fs::write(dir.path().join("a"), "a").unwrap();
        std::fs::write(dir.path().join("message.txt"), &huge).unwrap();
        git(dir.path(), &["add", "a"]);
        git(dir.path(), &["commit", "-q", "-F", "message.txt"]);
        commit_file(dir.path(), "b", "small child");
        let (commits, end) = read_all(dir.path(), 0, WIDE);
        assert_eq!(commits.len(), 1);
        assert_eq!(
            commits[0].paths,
            Vec::<String>::new(),
            "the big parent is not read for the diff"
        );
        assert_eq!(end, Some(HistoryEnd::Truncated));
    }

    #[test]
    fn a_folder_without_a_repository_has_no_history() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(read_all(dir.path(), 0, WIDE).1, None);
    }

    #[test]
    fn the_debug_text_of_a_commit_shows_no_person() {
        let dir = init();
        commit_file(dir.path(), "a.txt", "one");
        let text = format!("{:?}", read_all(dir.path(), 0, WIDE).0);
        assert!(!text.contains("ada@example.com") && !text.contains("Lovelace"));
    }

    #[test]
    fn a_subject_loses_control_and_format_characters() {
        assert_eq!(clean("fi\u{202E}x\u{1b}[31m ", 100), "fix[31m");
    }
}
