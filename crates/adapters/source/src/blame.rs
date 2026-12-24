//! The blame of one file, read only (ADR 0263 addendum, blueprint S-07).
//!
//! The repository is opened with the isolated options of `refs::open`; nothing is written and no
//! program is started. The blame runs through the object store of `gix`, and the store is wrapped
//! so that every object that is read is checked first: after the time limit, or for an object
//! bigger than the limit, it answers "not there", the blame ends and the result is discarded and
//! reported as too slow or too big. A wrong value is never handed on.
//!
//! The blame looks back only as far as `since`. Lines whose origin lies before it, and lines of
//! bots, have no author: no person counts for them. `.mailmap` is applied to the authors. The
//! ignore list `.git-blame-ignore-revs` is not applied yet (the library cannot).

use std::cell::Cell;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

use codeskimr_domain::{CommitHash, GitBlameAuthor, GitBlameFailure, GitBlameHunk, GitBlameRead};
use gix::ObjectId;
use gix::Repository;
use gix::bstr::ByteSlice;
use gix::objs::{Data, Find, FindHeader, Header};

use crate::consts::{
    BOT_NAMES, BOT_SUFFIX, EMAIL_AT, MAILMAP_FILE, MAX_AUTHOR_READ_CHARS, MAX_BLAME_MS,
    MAX_BLAME_OBJECT_BYTES, MAX_COMMIT_OBJECT_BYTES, MAX_MAILMAP_BYTES,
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

impl Find for Guarded<'_> {
    fn try_find<'b>(
        &self,
        id: &gix::oid,
        buffer: &'b mut Vec<u8>,
    ) -> gix::error::Result<Option<Data<'b>>> {
        if !self.allows(None) {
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
fn is_bot(name: &str, email: &str) -> bool {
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

/// The `.mailmap` of the folder: a plain file of at most `MAX_MAILMAP_BYTES`, read here so that a
/// hostile file cannot fill the memory; without such a file no author is merged.
fn mailmap_of(folder: &Path) -> gix::mailmap::Snapshot {
    let path = folder.join(MAILMAP_FILE);
    let plain = std::fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file());
    let mut bytes = Vec::new();
    let read = plain
        .then(|| std::fs::File::open(&path).ok())
        .flatten()
        .is_some_and(|file| file.take(MAX_MAILMAP_BYTES).read_to_end(&mut bytes).is_ok());
    if read {
        gix::mailmap::Snapshot::from_bytes(&bytes)
    } else {
        gix::mailmap::Snapshot::default()
    }
}

/// The runs of lines of the blame with the authors they belong to.
fn hunks_of(
    repository: &Repository,
    folder: &Path,
    entries: &[gix::blame::BlameEntry],
    since: i64,
) -> (Vec<GitBlameAuthor>, Vec<GitBlameHunk>) {
    let mailmap = mailmap_of(folder);
    let mut seen: HashMap<ObjectId, Option<usize>> = HashMap::new();
    let mut authors: Vec<GitBlameAuthor> = Vec::new();
    let mut hunks = Vec::with_capacity(entries.len());
    for entry in entries {
        let index = *seen.entry(entry.commit_id).or_insert_with(|| {
            let author = author_of(repository, &mailmap, entry.commit_id, since)?;
            let found = authors
                .iter()
                .position(|known| known.email.eq_ignore_ascii_case(&author.email));
            Some(found.unwrap_or_else(|| {
                authors.push(author);
                authors.len() - 1
            }))
        });
        hunks.push(GitBlameHunk {
            first_line: entry.start_in_blamed_file.saturating_add(1),
            lines: entry.len.get(),
            author: index,
        });
    }
    hunks.sort_by_key(|hunk| hunk.first_line);
    (authors, hunks)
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
            let (authors, hunks) = hunks_of(&repository, folder, &outcome.entries, since);
            let lines = hunks.iter().map(|hunk| hunk.lines).sum();
            Ok(GitBlameRead {
                head: CommitHash::new(head.to_string())
                    .map_err(|_| GitBlameFailure::Unavailable)?,
                lines,
                authors,
                hunks,
            })
        }
    }
}

/// Runs the blame through the guarded store; `None` if the library fails.
fn run(
    repository: &Repository,
    guard: &Guarded<'_>,
    head: ObjectId,
    path: &str,
    since: i64,
) -> Option<gix::blame::Outcome> {
    let cache = repository.commit_graph_if_enabled().ok()?;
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
}
