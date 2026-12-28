//! The recent history of a repository, read only (ADR 0263, blueprint S-07).
//!
//! The same rules as for the refs hold: the repository is opened with the isolated options of
//! `gix` only if it may be read (`refs::open`), nothing is written and no program is started. On
//! top of them the history is bounded in time, in the number of commits, in the size of a commit
//! or tree object, in the length of a delta chain and in the files a commit may list. The chain
//! of first parents is walked by hand, so that the size of every commit is checked before it is
//! decoded; a merge lists the change against its first parent (the change of the branch it brought in,
//! ADR 0263 addendum of 2026-12-28) and the commits of that branch do not repeat it. Commits are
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

use codeskimr_domain::{CommitHash, GitCommitRead, GitFileChange};
use gix::ObjectId;
use gix::Repository;
use gix::bstr::ByteSlice;

use crate::blame::is_bot;
use crate::consts::{
    HISTORY_BATCH, MAX_AUTHOR_READ_CHARS, MAX_COMMIT_OBJECT_BYTES, MAX_COMMIT_PATHS,
    MAX_HISTORY_COMMITS, MAX_HISTORY_MS, MAX_HISTORY_SUBJECT_READ_CHARS, MAX_TREE_COMPARE_MS,
    MAX_TREE_OBJECT_BYTES,
};
use crate::history_diff::{DiffBudget, file_change};
use crate::refs::{clean_cut, clean_text as clean, open, readable};

/// How a reading of the history ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryEnd {
    /// The walk reached the cutoff or the first commit of the history.
    Complete,
    /// A limit was hit or an object could not be read: older commits are missing.
    Truncated,
    /// The receiver asked to stop (a cancel or a failure of its own).
    Stopped,
}

/// The bounds of one reading; the production values are in `consts`.
#[derive(Debug, Clone, Copy)]
struct Limits {
    commits: usize,
    millis: u64,
}

/// Reads the first-parent history of `folder`, newest first, down to commits not older than
/// `since` (seconds since the Unix epoch), and hands it to `sink` in batches; a `Break` of the sink
/// ends the walk. `None` if `folder` has no repository that may be read; a repository whose `HEAD`
/// cannot be read gives [`HistoryEnd::Truncated`], one without a commit an empty complete reading.
#[must_use]
pub fn read_history(
    folder: &Path,
    since: i64,
    sink: &mut dyn FnMut(Vec<GitCommitRead>) -> ControlFlow<()>,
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
    sink: &mut dyn FnMut(Vec<GitCommitRead>) -> ControlFlow<()>,
) -> Option<HistoryEnd> {
    let repository = open(folder)?;
    Some(match head_of(&repository) {
        Ok(head) => walk(&repository, head, (since, limits), sink),
        Err(end) => end,
    })
}

/// Walks the first parents from `head` down to the commits not older than `since`.
fn walk(
    repository: &Repository,
    head: ObjectId,
    (since, limits): (i64, Limits),
    sink: &mut dyn FnMut(Vec<GitCommitRead>) -> ControlFlow<()>,
) -> HistoryEnd {
    let mut next = Some(head);
    let deadline = Instant::now() + Duration::from_millis(limits.millis);
    let mut batch = Vec::new();
    let mut count: usize = 0;
    let mut end = HistoryEnd::Complete;
    while let Some(id) = next {
        if count >= limits.commits || Instant::now() > deadline {
            end = HistoryEnd::Truncated;
            break;
        }
        let Some(step) = read_commit(repository, id) else {
            if is_damaged(repository, id) {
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
        if batch.len() >= HISTORY_BATCH && sink(std::mem::take(&mut batch)).is_break() {
            return HistoryEnd::Stopped;
        }
    }
    if !batch.is_empty() && sink(batch).is_break() {
        return HistoryEnd::Stopped;
    }
    end
}

/// Whether the commit `id`, which could not be read, leaves older commits out. A parent that is
/// not there is the edge of a shallow clone only in a shallow repository; in any other it is a
/// damaged repository, and a commit that is there but may not be read is a limit.
fn is_damaged(repository: &Repository, id: ObjectId) -> bool {
    repository.find_header(id).is_ok() || !repository.is_shallow().unwrap_or(false)
}

/// The commit `HEAD` points at. A repository without a commit yet has an empty history; a `HEAD`
/// that cannot be read is not "no repository": the history is incomplete then, and the result
/// says so.
fn head_of(repository: &Repository) -> Result<ObjectId, HistoryEnd> {
    match repository.head_id() {
        Ok(id) => Ok(id.detach()),
        Err(_) if repository.head().is_ok_and(|head| head.is_unborn()) => Err(HistoryEnd::Complete),
        Err(_) => Err(HistoryEnd::Truncated),
    }
}

/// A commit and the commit it follows.
struct Step {
    commit: GitCommitRead,
    parent: Option<ObjectId>,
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
    let author_email = clean(&author.email.to_str_lossy(), MAX_AUTHOR_READ_CHARS);
    let author_name = clean(&author.name.to_str_lossy(), MAX_AUTHOR_READ_CHARS);
    // The commit of a bot stays in the list, but it names no file: it counts for no hotspot and
    // no coupling (concept 3.3), and its trees are not compared.
    let files = if is_bot(&author_name, &author_email) {
        Vec::new()
    } else {
        let deadline = Instant::now() + Duration::from_millis(MAX_TREE_COMPARE_MS);
        changed_files(repository, &commit, deadline).unwrap_or_default()
    };
    let read = GitCommitRead {
        hash: CommitHash::new(id.to_hex().to_string()).ok()?,
        committed,
        author_email,
        author_name,
        subject: clean_cut(&subject.to_str_lossy(), MAX_HISTORY_SUBJECT_READ_CHARS),
        files,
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

/// The files `commit` changed against its first parent, with the lines as far as they can be
/// known (`history_diff`). For a merge that is the change against the first parent, which is what
/// the branch brought in. Empty for a commit that touches more than `MAX_COMMIT_PATHS` files (the
/// comparison stops there, so a huge change costs no more than a small one), for a commit whose
/// comparison is still running when `deadline` has passed (checked at each change found) and for a
/// commit whose trees may not be read.
fn changed_files(
    repository: &Repository,
    commit: &gix::Commit<'_>,
    deadline: Instant,
) -> Option<Vec<GitFileChange>> {
    let first = commit.parent_ids().next();
    let after = tree_of(repository, commit.id)?;
    let before = match first {
        Some(parent) => tree_of(repository, parent.detach())?,
        None => repository.empty_tree(),
    };
    let mut changes = Vec::new();
    let mut over = false;
    let mut platform = before.changes().ok()?;
    platform.options(|options| {
        options.track_rewrites(None);
    });
    let compared = platform.for_each_to_obtain_tree(&after, |change| {
        if changes.len() >= MAX_COMMIT_PATHS || Instant::now() > deadline {
            over = true;
            return Ok(ControlFlow::Break(()));
        }
        changes.push(change.detach());
        Ok(ControlFlow::Continue(()))
    });
    // A comparison that was stopped by a limit ends with an error of its own, which is no failure.
    if over {
        return Some(Vec::new());
    }
    compared.ok()?;
    // The lines are compared only for a commit that is listed at all.
    let mut budget = DiffBudget::new();
    let mut files: Vec<GitFileChange> = changes
        .iter()
        .map(|change| file_change(repository, change, &mut budget))
        .collect();
    files.retain(|file| !file.path.is_empty());
    Some(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::{MAX_DIFF_BLOB_BYTES, MAX_DIFF_COMMIT_BYTES};
    use crate::pack_tests::add_pack_bomb;
    use crate::testing_git::git;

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

    /// The paths of the files a commit changed.
    fn paths_of(commit: &GitCommitRead) -> Vec<&str> {
        commit.files.iter().map(|file| file.path.as_str()).collect()
    }

    fn read_all(
        dir: &Path,
        since: i64,
        limits: Limits,
    ) -> (Vec<GitCommitRead>, Option<HistoryEnd>) {
        let mut all = Vec::new();
        let end = read_bounded(dir, since, limits, &mut |batch| {
            all.extend(batch);
            ControlFlow::Continue(())
        });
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
        assert_eq!(paths_of(&commits[0]), ["b.txt"]);
        assert_eq!(commits[1].subject, "first");
        assert_eq!(
            paths_of(&commits[1]),
            ["a.txt"],
            "the first commit lists its files"
        );
        assert_eq!(commits[1].author_email, "ada@example.com");
        assert_eq!(commits[1].author_name, "Ada Lovelace");
    }

    #[test]
    fn a_head_commit_with_a_huge_base_and_a_tiny_delta_is_not_inflated_and_nothing_is_read() {
        let dir = init();
        commit_file(dir.path(), "a.txt", "an ordinary commit");
        let bomb = add_pack_bomb(dir.path(), 40 * 1024 * 1024);
        git(dir.path(), &["update-ref", "refs/heads/main", &bomb]);
        let (commits, end) = read_all(dir.path(), 0, WIDE);
        // `gix` cannot name the commit `HEAD` points at without decoding it, so nothing is read;
        // the repository is there, so the history is incomplete and not "no repository"
        assert!(commits.is_empty(), "the commit was read");
        assert_eq!(end, Some(HistoryEnd::Truncated));
    }

    #[test]
    fn the_commit_of_a_bot_stays_in_the_list_but_names_no_file() {
        let dir = init();
        commit_file(dir.path(), "a.txt", "by a person");
        std::fs::write(dir.path().join("b.txt"), "b").unwrap();
        git(dir.path(), &["add", "b.txt"]);
        git(
            dir.path(),
            &[
                "-c",
                "user.name=dependabot[bot]",
                "-c",
                "user.email=bot@example.com",
                "commit",
                "-q",
                "-m",
                "bump",
            ],
        );
        let (commits, _) = read_all(dir.path(), 0, WIDE);
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].subject, "bump");
        assert_eq!(paths_of(&commits[0]), [] as [&str; 0]);
        assert_eq!(paths_of(&commits[1]), ["a.txt"]);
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
    fn only_the_first_parent_is_followed_and_a_merge_lists_what_its_branch_brought_in() {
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
        assert_eq!(
            paths_of(&commits[0]),
            ["side.txt"],
            "against the first parent"
        );
        assert_eq!(paths_of(&commits[1]), ["main.txt"]);
    }

    #[test]
    fn a_commit_lists_the_lines_it_changed_in_the_new_file() {
        let dir = init();
        std::fs::write(dir.path().join("a.txt"), "one\ntwo\nthree\nfour\n").unwrap();
        git(dir.path(), &["add", "a.txt"]);
        git(dir.path(), &["commit", "-q", "-m", "first"]);
        std::fs::write(dir.path().join("a.txt"), "one\nTWO\nthree\nfour\nfive\n").unwrap();
        git(dir.path(), &["add", "a.txt"]);
        git(dir.path(), &["commit", "-q", "-m", "second"]);
        let (commits, _) = read_all(dir.path(), 0, WIDE);
        let file = &commits[0].files[0];
        assert_eq!((file.added, file.removed), (2, 1));
        let lines: Vec<(u32, u32)> = file.ranges.iter().map(|r| (r.start, r.end)).collect();
        assert_eq!(lines, [(2, 2), (5, 5)]);
        let first = &commits[1].files[0];
        assert_eq!(
            (first.added, first.removed),
            (4, 0),
            "a new file adds all lines"
        );
        assert_eq!(first.ranges.len(), 1);
    }

    #[test]
    fn a_binary_file_counts_as_changed_with_no_line_known() {
        let dir = init();
        std::fs::write(dir.path().join("b.bin"), [0_u8, 1, 2, 3]).unwrap();
        git(dir.path(), &["add", "b.bin"]);
        git(dir.path(), &["commit", "-q", "-m", "binary"]);
        let file = &read_all(dir.path(), 0, WIDE).0[0].files[0];
        assert_eq!((file.added, file.removed, file.ranges.len()), (0, 0, 0));
        assert_eq!(file.path, "b.bin");
    }

    #[test]
    fn a_file_over_the_size_limit_is_not_compared() {
        let dir = init();
        let big = "x\n".repeat(usize::try_from(MAX_DIFF_BLOB_BYTES).unwrap());
        std::fs::write(dir.path().join("big.txt"), &big).unwrap();
        git(dir.path(), &["add", "big.txt"]);
        git(dir.path(), &["commit", "-q", "-m", "big"]);
        let file = &read_all(dir.path(), 0, WIDE).0[0].files[0];
        assert_eq!((file.added, file.ranges.len()), (0, 0));
    }

    #[test]
    fn the_lines_of_a_commit_have_a_budget_of_bytes_and_the_rest_has_no_line_known() {
        let dir = init();
        let size = usize::try_from(MAX_DIFF_BLOB_BYTES).unwrap() - 1024;
        let text = "line\n".repeat(size / 5);
        let files = usize::try_from(MAX_DIFF_COMMIT_BYTES).unwrap() / size + 3;
        for index in 0..files {
            std::fs::write(dir.path().join(format!("f{index:02}.txt")), &text).unwrap();
        }
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "many big files"]);
        let changed = &read_all(dir.path(), 0, WIDE).0[0].files;
        assert_eq!(changed.len(), files);
        let known = changed.iter().filter(|file| file.added > 0).count();
        assert!(known >= 1 && known < files, "{known} of {files} compared");
        assert!(changed.iter().all(|file| !file.path.is_empty()));
    }

    #[test]
    fn a_file_cut_down_to_nothing_points_to_no_line() {
        let dir = init();
        commit_file(dir.path(), "a.txt", "first");
        std::fs::write(dir.path().join("a.txt"), "").unwrap();
        git(dir.path(), &["add", "a.txt"]);
        git(dir.path(), &["commit", "-q", "-m", "empty"]);
        let file = &read_all(dir.path(), 0, WIDE).0[0].files[0];
        assert_eq!((file.added, file.removed), (0, 1));
        let lines: Vec<(u32, u32)> = file.ranges.iter().map(|r| (r.start, r.end)).collect();
        assert_eq!(lines, [(1, 1)], "the removal stands at line one");
    }

    #[test]
    fn a_commit_of_many_files_lists_none() {
        let dir = init();
        for index in 0..=MAX_COMMIT_PATHS {
            std::fs::write(dir.path().join(format!("f{index}.txt")), "x").unwrap();
        }
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "all"]);
        assert_eq!(read_all(dir.path(), 0, WIDE).0[0].files.len(), 0);
    }

    #[test]
    fn a_comparison_of_trees_past_its_time_lists_no_file() {
        let dir = init();
        commit_file(dir.path(), "a.txt", "one");
        let repository = open(dir.path()).unwrap();
        let commit = repository.head_commit().unwrap();
        let past = Instant::now();
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(changed_files(&repository, &commit, past), Some(Vec::new()));
        let ahead = Instant::now() + Duration::from_secs(60);
        assert_eq!(changed_files(&repository, &commit, ahead).unwrap().len(), 1);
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
        assert!(
            commits[0].files.is_empty(),
            "the big parent is not read for the diff"
        );
        assert_eq!(end, Some(HistoryEnd::Truncated));
    }

    #[test]
    fn a_break_of_the_receiver_stops_the_walk() {
        let dir = init();
        for name in ["a", "b"] {
            commit_file(dir.path(), name, name);
        }
        let end = read_bounded(dir.path(), 0, WIDE, &mut |_| ControlFlow::Break(()));
        assert_eq!(end, Some(HistoryEnd::Stopped));
    }

    #[test]
    fn a_repository_without_a_commit_has_an_empty_complete_history() {
        let dir = init();
        let (commits, end) = read_all(dir.path(), 0, WIDE);
        assert_eq!(commits, Vec::new());
        assert_eq!(end, Some(HistoryEnd::Complete));
    }

    #[test]
    fn a_head_that_cannot_be_read_is_an_incomplete_history_and_not_no_repository() {
        let dir = init();
        commit_file(dir.path(), "a", "a");
        std::fs::write(dir.path().join(".git/refs/heads/main"), "not a hash\n").unwrap();
        assert_eq!(read_all(dir.path(), 0, WIDE).1, Some(HistoryEnd::Truncated));
    }

    /// Deletes a loose object. Git writes it read-only, which Windows does not let a program
    /// delete; Unix has no such rule, and clippy rightly objects to clearing the flag there.
    fn remove_object(path: &Path) {
        #[cfg(windows)]
        {
            let mut rights = std::fs::metadata(path).unwrap().permissions();
            rights.set_readonly(false);
            std::fs::set_permissions(path, rights).unwrap();
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_missing_parent_in_a_whole_repository_is_a_damaged_history() {
        let dir = init();
        commit_file(dir.path(), "a", "first");
        let first = std::fs::read_to_string(dir.path().join(".git/refs/heads/main")).unwrap();
        let first = first.trim();
        commit_file(dir.path(), "b", "second");
        let loose = dir
            .path()
            .join(".git/objects")
            .join(&first[..2])
            .join(&first[2..]);
        remove_object(&loose);
        let (commits, end) = read_all(dir.path(), 0, WIDE);
        assert_eq!(commits.len(), 1);
        assert_eq!(end, Some(HistoryEnd::Truncated));
    }

    #[test]
    fn the_edge_of_a_shallow_repository_is_the_end_of_a_complete_reading() {
        let dir = init();
        commit_file(dir.path(), "a", "first");
        commit_file(dir.path(), "b", "second");
        let clone = tempfile::tempdir().unwrap();
        let source = format!("file://{}", dir.path().display());
        git(clone.path(), &["clone", "-q", "--depth", "1", &source, "."]);
        let (commits, end) = read_all(clone.path(), 0, WIDE);
        assert_eq!(commits.len(), 1);
        assert_eq!(end, Some(HistoryEnd::Complete));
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
