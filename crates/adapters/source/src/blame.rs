//! The blame of one file, read only (ADR 0263 addendum, blueprint S-07).
//!
//! The repository is opened with the isolated options of `refs::open`; nothing is written and no
//! program is started. The blame runs through the object store of `gix`, and the store is wrapped
//! so that every object that is read is checked first: after the time limit, or for an object
//! bigger than the limit, it answers "not there", the blame ends and the result is discarded and
//! reported as too slow or too big. A wrong value is never handed on.
//!
//! The blame looks back only as far as `since`. Lines whose origin lies before it, and lines of
//! bots, have no author: no person counts for them. `.mailmap` is applied to the authors (also
//! one that only the head commit holds, so the repository decides the shown names). The
//! ignore list `.git-blame-ignore-revs` is not applied yet (the library cannot).

use std::cell::Cell;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

use codeskimr_domain::{CommitHash, GitBlameAuthor, GitBlameFailure, GitBlameHunk, GitBlameRead};
use gix::ObjectId;
use gix::Repository;
use gix::bstr::ByteSlice;
use gix::objs::{Data, Find, FindHeader, Header};

use crate::consts::{
    BOT_NAMES, BOT_SUFFIX, COMMIT_GRAPH_NAMES, EMAIL_AT, MAILMAP_FILE, MAX_AUTHOR_READ_CHARS,
    MAX_BLAME_AUTHORS, MAX_BLAME_HUNKS, MAX_BLAME_MS, MAX_BLAME_OBJECT_BYTES,
    MAX_COMMIT_GRAPH_BYTES, MAX_COMMIT_OBJECT_BYTES, MAX_DELTA_CHAIN, MAX_MAILMAP_BYTES,
    OBJECTS_INFO_DIR,
};
use crate::refs::{clean_text, open, readable};

/// Why the wrapped store refused an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    Time,
    Size,
}

/// The object store of the repository with the limits of one blame.
struct Guarded<'a> {
    inner: &'a gix::OdbHandle,
    deadline: Instant,
    max_bytes: u64,
    refused: Cell<Option<Refusal>>,
}

impl Guarded<'_> {
    /// Whether the object may be read; notes the reason when it may not.
    fn allows(&self, size: Option<u64>) -> bool {
        let refusal = if Instant::now() > self.deadline {
            Some(Refusal::Time)
        } else if size.is_some_and(|bytes| bytes > self.max_bytes) {
            Some(Refusal::Size)
        } else {
            None
        };
        if refusal.is_some() && self.refused.get().is_none() {
            self.refused.set(refusal);
        }
        refusal.is_none()
    }
}

impl Guarded<'_> {
    /// Whether the object may be inflated: its header says it is not over the size limit and not
    /// deep in a delta chain. The header is read first, so an object that claims a huge size is
    /// never inflated. An object that is not there passes; the caller finds that out.
    fn admits(&self, id: &gix::oid) -> gix::error::Result<bool> {
        let header = <gix::OdbHandle as gix::odb::Header>::try_header(self.inner, id)?;
        let Some(header) = header else {
            return Ok(true);
        };
        let deep = header.num_deltas().unwrap_or_default() > MAX_DELTA_CHAIN;
        Ok(self.allows(Some(if deep { u64::MAX } else { header.size() })))
    }
}

impl Find for Guarded<'_> {
    fn try_find<'b>(
        &self,
        id: &gix::oid,
        buffer: &'b mut Vec<u8>,
    ) -> gix::error::Result<Option<Data<'b>>> {
        if !self.allows(None) || !self.admits(id)? {
            return Ok(None);
        }
        let found = self.inner.try_find(id, buffer)?;
        if found
            .as_ref()
            .is_some_and(|data| !self.allows(Some(data.data.len() as u64)))
        {
            return Ok(None);
        }
        Ok(found)
    }
}

impl FindHeader for Guarded<'_> {
    fn try_header(&self, id: &gix::oid) -> gix::error::Result<Option<Header>> {
        if !self.allows(None) {
            return Ok(None);
        }
        let header: Option<Header> = self.inner.try_header(id)?;
        if header
            .as_ref()
            .is_some_and(|found| !self.allows(Some(found.size)))
        {
            return Ok(None);
        }
        Ok(header)
    }
}

/// Whether the author is a bot: the name or the part of the address before the `@` is on the list,
/// or the name ends in `[bot]`.
pub(crate) fn is_bot(name: &str, email: &str) -> bool {
    let name = name.trim().to_lowercase();
    let user = email
        .split(EMAIL_AT)
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    name.ends_with(BOT_SUFFIX)
        || user.ends_with(BOT_SUFFIX)
        || BOT_NAMES.iter().any(|bot| name == *bot || user == *bot)
}

/// The author of `commit` after `.mailmap`, or `None` for a bot, an unreadable commit or a commit
/// older than `since` (a commit that the blame reached at its limit).
fn author_of(
    repository: &Repository,
    mailmap: &gix::mailmap::Snapshot,
    commit: ObjectId,
    since: i64,
) -> Option<GitBlameAuthor> {
    if !readable(repository, commit, MAX_COMMIT_OBJECT_BYTES) {
        return None;
    }
    let object = repository.find_commit(commit).ok()?;
    if object.time().ok()?.seconds < since {
        return None;
    }
    let author = mailmap.resolve(object.author().ok()?);
    let name = clean_text(&author.name.to_str_lossy(), MAX_AUTHOR_READ_CHARS);
    let email = clean_text(&author.email.to_str_lossy(), MAX_AUTHOR_READ_CHARS);
    (!is_bot(&name, &email)).then_some(GitBlameAuthor { email, name })
}

/// The `.mailmap` of the folder: the plain file of the working folder, or else the file of the
/// head commit (a clone without a working tree has none), at most `MAX_MAILMAP_BYTES`, read here
/// so that a hostile file cannot fill the memory; without such a file no author is merged.
fn mailmap_of(folder: &Path, repository: &Repository, head: ObjectId) -> gix::mailmap::Snapshot {
    let bytes = work_mailmap(folder)
        .or_else(|| head_mailmap(repository, head))
        .unwrap_or_default();
    gix::mailmap::Snapshot::from_bytes(&bytes)
}

/// The `.mailmap` of the working folder if it is a plain file; a link is not followed.
fn work_mailmap(folder: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let opened = gix_fs::open_read_only_no_follow(&folder.join(MAILMAP_FILE));
    match opened {
        Ok(gix_fs::FileOrSymlink::File(file)) => file
            .take(MAX_MAILMAP_BYTES)
            .read_to_end(&mut bytes)
            .is_ok()
            .then_some(bytes),
        _ => None,
    }
}

/// The `.mailmap` of the head commit if it is a plain file of the root tree and within the
/// limit; the objects are checked by their header before they are read.
fn head_mailmap(repository: &Repository, head: ObjectId) -> Option<Vec<u8>> {
    if !readable(repository, head, MAX_COMMIT_OBJECT_BYTES) {
        return None;
    }
    let commit = repository.find_commit(head).ok()?;
    let tree_id = commit.tree_id().ok()?.detach();
    if !readable(repository, tree_id, MAX_BLAME_OBJECT_BYTES) {
        return None;
    }
    let entry = commit
        .tree()
        .ok()?
        .lookup_entry_by_path(MAILMAP_FILE)
        .ok()??;
    let id = entry.object_id();
    if !entry.mode().is_blob() || !readable(repository, id, MAX_MAILMAP_BYTES) {
        return None;
    }
    Some(repository.find_object(id).ok()?.detach().data)
}

/// The authors of a blame: each address once, at most `MAX_BLAME_AUTHORS`.
#[derive(Default)]
struct AuthorBook {
    known: HashMap<String, usize>,
    authors: Vec<GitBlameAuthor>,
}

impl AuthorBook {
    /// The position of `author`, who is added if new; `None` if the book is full.
    fn position(&mut self, author: GitBlameAuthor) -> Option<usize> {
        let key = author.email.to_lowercase();
        if let Some(index) = self.known.get(&key) {
            return Some(*index);
        }
        if self.authors.len() >= MAX_BLAME_AUTHORS {
            return None;
        }
        self.authors.push(author);
        self.known.insert(key, self.authors.len() - 1);
        Some(self.authors.len() - 1)
    }
}

/// The authors of the commits that the blame found and the runs of lines, in the order of the file.
/// Nothing here runs past `deadline`; more runs than `MAX_BLAME_HUNKS` are too big, and authors
/// past `MAX_BLAME_AUTHORS` count for no person.
fn hunks_of(
    repository: &Repository,
    (folder, deadline): (&Path, Instant),
    head: ObjectId,
    entries: &[gix::blame::BlameEntry],
    since: i64,
) -> Result<(Vec<GitBlameAuthor>, Vec<GitBlameHunk>), GitBlameFailure> {
    if entries.len() > MAX_BLAME_HUNKS {
        return Err(GitBlameFailure::TooBig);
    }
    let mailmap = mailmap_of(folder, repository, head);
    let mut seen: HashMap<ObjectId, Option<usize>> = HashMap::new();
    let mut book = AuthorBook::default();
    let mut hunks = Vec::with_capacity(entries.len());
    for entry in entries {
        let author = match seen.entry(entry.commit_id) {
            Entry::Occupied(found) => *found.get(),
            Entry::Vacant(slot) => {
                if Instant::now() > deadline {
                    return Err(GitBlameFailure::TooSlow);
                }
                let found = author_of(repository, &mailmap, entry.commit_id, since);
                *slot.insert(found.and_then(|person| book.position(person)))
            }
        };
        hunks.push(GitBlameHunk {
            first_line: entry.start_in_blamed_file.saturating_add(1),
            lines: entry.len.get(),
            author,
        });
    }
    hunks.sort_by_key(|hunk| hunk.first_line);
    Ok((book.authors, hunks))
}

/// The blame of `path` (a path of the repository, with `/`) in `folder` at its head, looking
/// back no further than `since` (seconds since the Unix epoch).
///
/// # Errors
/// [`GitBlameFailure::Unavailable`] if the folder has no repository that may be read or the file
/// is not in its head, `TooBig` or `TooSlow` if a limit ended the blame.
pub fn blame_file(folder: &Path, path: &str, since: i64) -> Result<GitBlameRead, GitBlameFailure> {
    blame_within(
        folder,
        path,
        since,
        Limits {
            millis: MAX_BLAME_MS,
            bytes: MAX_BLAME_OBJECT_BYTES,
        },
    )
}

/// The commit `folder` stands at; `None` if it has no repository that may be read.
#[must_use]
pub fn head_of(folder: &Path) -> Option<CommitHash> {
    let repository = open(folder)?;
    let id = repository.head_id().ok()?.detach();
    CommitHash::new(id.to_string()).ok()
}

/// The bounds of one blame; the production values are in `consts`.
#[derive(Debug, Clone, Copy)]
struct Limits {
    millis: u64,
    bytes: u64,
}

/// [`blame_file`] with the bounds given.
fn blame_within(
    folder: &Path,
    path: &str,
    since: i64,
    limits: Limits,
) -> Result<GitBlameRead, GitBlameFailure> {
    let repository = open(folder).ok_or(GitBlameFailure::Unavailable)?;
    let head = repository
        .head_id()
        .map_err(|_| GitBlameFailure::Unavailable)?
        .detach();
    let guard = Guarded {
        inner: &repository.objects,
        deadline: Instant::now() + Duration::from_millis(limits.millis),
        max_bytes: limits.bytes,
        refused: Cell::new(None),
    };
    let outcome = run(&repository, &guard, head, path, since);
    match (guard.refused.get(), outcome) {
        (Some(Refusal::Time), _) => Err(GitBlameFailure::TooSlow),
        (Some(Refusal::Size), _) => Err(GitBlameFailure::TooBig),
        (None, None) => Err(GitBlameFailure::Unavailable),
        (None, Some(outcome)) => {
            read_of(&repository, (folder, guard.deadline), head, &outcome, since)
        }
    }
}

/// The result of a blame that no limit ended: the runs of lines with their authors.
fn read_of(
    repository: &Repository,
    (folder, deadline): (&Path, Instant),
    head: ObjectId,
    outcome: &gix::blame::Outcome,
    since: i64,
) -> Result<GitBlameRead, GitBlameFailure> {
    let (authors, hunks) = hunks_of(
        repository,
        (folder, deadline),
        head,
        &outcome.entries,
        since,
    )?;
    let lines = hunks.iter().map(|hunk| hunk.lines).sum();
    Ok(GitBlameRead {
        head: CommitHash::new(head.to_string()).map_err(|_| GitBlameFailure::Unavailable)?,
        lines,
        authors,
        hunks,
    })
}

/// Whether the commit graph files of the repository are together within `MAX_COMMIT_GRAPH_BYTES`.
/// The library reads them outside the guarded store, so the size is looked at first; a graph that
/// is left out only makes the blame slower.
fn commit_graph_fits(repository: &Repository) -> bool {
    let info = repository.objects.store_ref().path().join(OBJECTS_INFO_DIR);
    let sizes = COMMIT_GRAPH_NAMES
        .iter()
        .map(|name| size_below(&info.join(name)));
    sizes
        .sum::<Option<u64>>()
        .is_some_and(|total| total <= MAX_COMMIT_GRAPH_BYTES)
}

/// The size of the file at `path`, or of the files below the folder, in bytes; nothing there
/// counts 0. `None` for a link or anything that is neither file nor folder: the library would
/// follow it, so its own size says nothing and the graph does not fit.
fn size_below(path: &Path) -> Option<u64> {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return Some(0);
    };
    if meta.is_file() {
        return Some(meta.len());
    }
    if !meta.is_dir() {
        return None;
    }
    std::fs::read_dir(path)
        .ok()?
        .map(|entry| size_below(&entry.ok()?.path()))
        .sum()
}

/// Runs the blame through the guarded store; `None` if the library fails.
fn run(
    repository: &Repository,
    guard: &Guarded<'_>,
    head: ObjectId,
    path: &str,
    since: i64,
) -> Option<gix::blame::Outcome> {
    let cache = if commit_graph_fits(repository) {
        repository.commit_graph_if_enabled().ok()?
    } else {
        None
    };
    let mut resources = repository.diff_resource_cache_for_tree_diff().ok()?;
    let options = gix::blame::Options {
        since: Some(gix::date::Time::new(since, 0)),
        ..gix::blame::Options::default()
    };
    gix::blame::file(
        guard,
        gix::blame::Start::Commit(head),
        cache,
        &mut resources,
        path.into(),
        options,
    )
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing_git::git;

    const FILE: &str = "src.txt";

    fn commit_as(dir: &Path, name: &str, email: &str, text: &str) {
        std::fs::write(dir.join(FILE), text).unwrap();
        git(dir, &["add", FILE]);
        let user = format!("user.name={name}");
        let mail = format!("user.email={email}");
        git(
            dir,
            &["-c", &user, "-c", &mail, "commit", "-q", "-m", "change"],
        );
    }

    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        dir
    }

    fn lines_of(blame: &GitBlameRead, email: &str) -> u32 {
        blame
            .hunks
            .iter()
            .filter_map(|hunk| Some((hunk.lines, blame.authors.get(hunk.author?)?)))
            .filter(|(_, author)| author.email == email)
            .map(|(lines, _)| lines)
            .sum()
    }

    #[test]
    fn the_lines_go_to_the_authors_who_hold_them_today() {
        let dir = repo();
        commit_as(dir.path(), "Ada", "ada@example.com", "one\ntwo\nthree\n");
        commit_as(
            dir.path(),
            "Bob",
            "bob@example.com",
            "one\nTWO\nthree\nfour\n",
        );
        let blame = blame_file(dir.path(), FILE, i64::MIN).unwrap();
        assert_eq!(blame.lines, 4);
        assert_eq!(lines_of(&blame, "ada@example.com"), 2);
        assert_eq!(lines_of(&blame, "bob@example.com"), 2);
    }

    #[test]
    fn a_bot_and_a_line_before_the_cutoff_have_no_author() {
        let dir = repo();
        commit_as(dir.path(), "Ada", "ada@example.com", "one\n");
        commit_as(
            dir.path(),
            "dependabot[bot]",
            "bot@example.com",
            "one\ntwo\n",
        );
        let blame = blame_file(dir.path(), FILE, i64::MIN).unwrap();
        assert_eq!(lines_of(&blame, "ada@example.com"), 1);
        assert_eq!(blame.authors.len(), 1);
        let later = blame_file(dir.path(), FILE, i64::MAX).unwrap();
        assert_eq!(later.authors.len(), 0);
        assert_eq!(later.lines, 2);
    }

    #[test]
    fn mailmap_merges_two_addresses_into_one_person() {
        let dir = repo();
        commit_as(dir.path(), "Ada", "ada@old.example", "one\n");
        commit_as(dir.path(), "Ada L", "ada@new.example", "one\ntwo\n");
        std::fs::write(
            dir.path().join(MAILMAP_FILE),
            "Ada <ada@new.example> <ada@old.example>\n",
        )
        .unwrap();
        let blame = blame_file(dir.path(), FILE, i64::MIN).unwrap();
        assert_eq!(blame.authors.len(), 1);
    }

    #[test]
    fn a_missing_file_or_folder_is_unavailable() {
        let dir = repo();
        commit_as(dir.path(), "Ada", "ada@example.com", "one\n");
        assert_eq!(
            blame_file(dir.path(), "nope.txt", 0),
            Err(GitBlameFailure::Unavailable)
        );
        let plain = tempfile::tempdir().unwrap();
        assert_eq!(
            blame_file(plain.path(), FILE, 0),
            Err(GitBlameFailure::Unavailable)
        );
    }

    #[test]
    fn a_limit_ends_the_blame_instead_of_giving_a_wrong_value() {
        let dir = repo();
        commit_as(dir.path(), "Ada", "ada@example.com", "one\ntwo\n");
        let slow = Limits {
            millis: 0,
            bytes: MAX_BLAME_OBJECT_BYTES,
        };
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(
            blame_within(dir.path(), FILE, 0, slow),
            Err(GitBlameFailure::TooSlow)
        );
        let big = Limits {
            millis: MAX_BLAME_MS,
            bytes: 1,
        };
        assert_eq!(
            blame_within(dir.path(), FILE, 0, big),
            Err(GitBlameFailure::TooBig)
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_mailmap_that_is_a_link_is_not_read() {
        let dir = repo();
        commit_as(dir.path(), "Ada", "ada@old.example", "one\n");
        commit_as(dir.path(), "Ada L", "ada@new.example", "one\ntwo\n");
        let outside = tempfile::tempdir().unwrap();
        let target = outside.path().join("map");
        std::fs::write(&target, "Ada <ada@new.example> <ada@old.example>\n").unwrap();
        std::os::unix::fs::symlink(&target, dir.path().join(MAILMAP_FILE)).unwrap();
        let blame = blame_file(dir.path(), FILE, i64::MIN).unwrap();
        assert_eq!(blame.authors.len(), 2);
    }

    #[test]
    fn the_mailmap_of_the_head_is_used_when_the_working_folder_has_none() {
        let dir = repo();
        commit_as(dir.path(), "Ada", "ada@old.example", "one\n");
        std::fs::write(
            dir.path().join(MAILMAP_FILE),
            "Ada <ada@new.example> <ada@old.example>\n",
        )
        .unwrap();
        git(dir.path(), &["add", MAILMAP_FILE]);
        commit_as(dir.path(), "Ada L", "ada@new.example", "one\ntwo\n");
        std::fs::remove_file(dir.path().join(MAILMAP_FILE)).unwrap();
        let blame = blame_file(dir.path(), FILE, i64::MIN).unwrap();
        assert_eq!(blame.authors.len(), 1);
    }

    #[test]
    fn the_size_of_the_commit_graph_files_adds_up_and_a_missing_one_counts_nothing() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(size_below(&dir.path().join("none")), Some(0));
        std::fs::write(dir.path().join("one"), [0_u8; 10]).unwrap();
        std::fs::create_dir(dir.path().join("chain")).unwrap();
        std::fs::write(dir.path().join("chain").join("two"), [0_u8; 5]).unwrap();
        assert_eq!(size_below(&dir.path().join("one")), Some(10));
        assert_eq!(size_below(&dir.path().join("chain")), Some(5));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_place_of_a_commit_graph_does_not_fit() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("target"), [0_u8; 3]).unwrap();
        std::os::unix::fs::symlink(dir.path().join("target"), dir.path().join("link")).unwrap();
        std::fs::create_dir(dir.path().join("chain")).unwrap();
        std::os::unix::fs::symlink(
            dir.path().join("target"),
            dir.path().join("chain").join("in"),
        )
        .unwrap();
        assert_eq!(size_below(&dir.path().join("link")), None);
        assert_eq!(size_below(&dir.path().join("chain")), None);
    }

    /// Makes `count` commits with `git fast-import`, each by a person of its own that adds one line.
    fn commits_by_many(dir: &Path, count: usize) {
        use std::fmt::Write as _;
        use std::io::Write as _;
        let mut stream = String::new();
        for number in 0..count {
            let mut text = String::new();
            for line in 0..=number {
                writeln!(text, "line {line}").unwrap();
            }
            let time = 1_700_000_000 + number;
            writeln!(stream, "commit refs/heads/main").unwrap();
            writeln!(
                stream,
                "committer P{number} <p{number}@example.com> {time} +0000"
            )
            .unwrap();
            writeln!(stream, "data 3\nadd").unwrap();
            writeln!(
                stream,
                "M 100644 inline {FILE}\ndata {}\n{text}",
                text.len()
            )
            .unwrap();
        }
        let mut child = std::process::Command::new("git")
            .current_dir(dir)
            .arg("fast-import")
            .arg("--quiet")
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stream.as_bytes())
            .unwrap();
        assert!(child.wait().unwrap().success());
        git(dir, &["reset", "-q", "--hard", "main"]);
    }

    #[test]
    fn very_many_authors_are_kept_to_the_limit_and_the_rest_counts_for_nobody() {
        let dir = repo();
        let count = MAX_BLAME_AUTHORS + 5;
        commits_by_many(dir.path(), count);
        let blame = blame_file(dir.path(), FILE, i64::MIN).unwrap();
        assert_eq!(blame.authors.len(), MAX_BLAME_AUTHORS);
        assert_eq!(blame.lines as usize, count);
        let nobody: u32 = blame
            .hunks
            .iter()
            .filter(|hunk| hunk.author.is_none())
            .map(|hunk| hunk.lines)
            .sum();
        assert_eq!(nobody as usize, count - MAX_BLAME_AUTHORS);
    }
}
