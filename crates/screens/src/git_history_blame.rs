//! The command `git_history.blame`: the main author of a file and of its symbols (ADR 0263,
//! package 3d).
//!
//! Blame is never part of a scan. The first request for a file computes it, within a time limit and
//! a size limit, and stores it; the next request reads the stored one until the head of the
//! repository moves. A limit that is reached shows as a state, never as a guessed value.
//!
//! The answer names one person for the file and one for each symbol, as the project shows authors
//! ([`StoredAuthor::shown`]). There is no list of all authors and no ranking of people (point 8).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Clock, GitBlameReader, GitHistoryStore, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, Request, UiProof};
use codeskimr_domain::{
    CommitHash, GitBlameFailure, GitHistorySettings, ProjectId, StoredAuthor, StoredBlame,
    StoredBlameHunk,
};
use serde::{Deserialize, Serialize};

use crate::consts::{
    GIT_BLAME_FAILURES_KEPT, GIT_BLAME_WAITING_MAX, GIT_BLAME_YIELD_MILLIS, GIT_HISTORY_BLAME,
    GIT_HISTORY_BLAME_DESCRIPTION, GIT_HISTORY_BLAME_TITLE, GIT_SYMBOLS_MAX, PERCENT,
};
use crate::diff_descriptor;
use crate::git_history_file::checked_file;
use crate::git_history_import::cutoff;
use crate::git_history_symbols::GitSymbolLines;

/// What the command reads and writes, and the blames that are being computed or have failed.
pub struct GitBlamePorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The settings and the stored blames.
    pub store: Arc<dyn GitHistoryStore>,
    /// The reader of the repository of a project.
    pub reader: Arc<dyn GitBlameReader>,
    /// The time, to count the depth back from now.
    pub clock: Arc<dyn Clock>,
    /// The blames that run and the files whose blame failed at a head.
    pub state: Arc<BlameState>,
}

/// One blame runs at a time, so a screen that asks for many files cannot fill the machine; a file
/// whose blame reached a limit is not tried again until the head of the repository moves.
#[derive(Default)]
pub struct BlameState {
    running: Mutex<()>,
    waiting: AtomicUsize,
    failed: Mutex<HashMap<(u64, String), Failed>>,
    uses: AtomicU64,
}

/// A blame that reached a limit: where it did, with which depth of the history, and when the
/// entry was last asked for (the entry that was asked for least recently goes first).
struct Failed {
    head: CommitHash,
    depth_months: Option<u32>,
    failure: GitBlameFailure,
    used: u64,
}

impl BlameState {
    /// Waits for the turn to blame; `None` if too many wait already.
    fn turn(&self) -> Option<MutexGuard<'_, ()>> {
        if self.waiting.fetch_add(1, Ordering::SeqCst) >= GIT_BLAME_WAITING_MAX {
            self.waiting.fetch_sub(1, Ordering::SeqCst);
            return None;
        }
        let turn = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        self.waiting.fetch_sub(1, Ordering::SeqCst);
        Some(turn)
    }

    /// Waits for the turn to blame for the job that reads the knowledge distribution. The job
    /// gives way: while an interactive blame waits it does not ask for the lock, so a screen is
    /// not held up by the many files of a reading (the lock itself is not fair). The waiting of the
    /// job does not count against the limit of waiting requests.
    pub(crate) fn job_turn(&self) -> MutexGuard<'_, ()> {
        while self.waiting.load(Ordering::SeqCst) > usize::default() {
            thread::sleep(Duration::from_millis(GIT_BLAME_YIELD_MILLIS));
        }
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The failure that was remembered for this file at this head and with this depth of the
    /// history; a changed depth makes the entry void, since the blame would read other commits.
    fn failure(
        &self,
        key: &(u64, String),
        head: &CommitHash,
        depth_months: Option<u32>,
    ) -> Option<GitBlameFailure> {
        let used = self.uses.fetch_add(1, Ordering::Relaxed);
        let mut failed = self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = failed
            .get_mut(key)
            .filter(|entry| entry.head == *head && entry.depth_months == depth_months)?;
        entry.used = used;
        Some(entry.failure)
    }

    fn remember(
        &self,
        key: (u64, String),
        (head, depth_months): (CommitHash, Option<u32>),
        failure: GitBlameFailure,
    ) {
        let used = self.uses.fetch_add(1, Ordering::Relaxed);
        let mut failed = self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        if failed.len() >= GIT_BLAME_FAILURES_KEPT && !failed.contains_key(&key) {
            let oldest = failed
                .iter()
                .min_by_key(|(_, entry)| entry.used)
                .map(|(oldest, _)| oldest.clone());
            if let Some(oldest) = oldest {
                failed.remove(&oldest);
            }
        }
        failed.insert(
            key,
            Failed {
                head,
                depth_months,
                failure,
                used,
            },
        );
    }
}

/// The input of `git_history.blame`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitBlameInput {
    /// Id of the project.
    pub project: u64,
    /// The path of the file in the repository, with `/`.
    pub path: String,
    /// The symbols of the file; at most 500 are answered, the rest is left out.
    pub symbols: Vec<GitSymbolLines>,
}

/// Whether there is a blame, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GitBlameState {
    /// The Git history of the project is off.
    Off,
    /// The answer holds the main authors.
    Ready,
    /// The file, or an object on its way, is over the size limit.
    TooBig,
    /// The time limit was over before the blame was done.
    TooSlow,
    /// Other blames wait already; ask again in a moment.
    Busy,
    /// No repository that may be read, or the file is not in its head.
    Unavailable,
}

/// The person who wrote most of a run of lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitMainAuthor {
    /// Who, as far as the caller may see it; `null` if the project shows no author or no person
    /// counts for the lines.
    pub author: Option<String>,
    /// The share of the lines in percent.
    pub share: u32,
}

/// The main author of one symbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitSymbolAuthor {
    /// The id the caller gave the symbol.
    pub id: u64,
    /// The main author of its lines.
    #[serde(flatten)]
    pub main: GitMainAuthor,
}

/// The answer of `git_history.blame`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitBlameAnswer {
    /// Whether the project reads its Git history.
    pub enabled: bool,
    /// Whether the answer holds values.
    pub state: GitBlameState,
    /// The number of lines of the file at the head.
    pub lines: u32,
    /// The hash of the commit the blame stands at (the head of the repository when it was made);
    /// `null` unless `state` is `ready`.
    pub stand: Option<String>,
    /// The main author of the whole file; `null` unless `state` is `ready`.
    pub file: Option<GitMainAuthor>,
    /// One entry for each symbol asked for, in the order asked; empty unless `state` is `ready`.
    pub symbols: Vec<GitSymbolAuthor>,
}

impl GitBlameAnswer {
    fn without(enabled: bool, state: GitBlameState) -> Self {
        Self {
            enabled,
            state,
            lines: u32::default(),
            stand: None,
            file: None,
            symbols: Vec::new(),
        }
    }
}

/// Names the main author of a file and its symbols.
pub struct GitHistoryBlame {
    pub(super) ports: Arc<GitBlamePorts>,
}

impl Command for GitHistoryBlame {
    type Input = GitBlameInput;
    type Output = GitBlameAnswer;

    const UI_PROOF: UiProof = UiProof::Optional;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GIT_HISTORY_BLAME,
        GIT_HISTORY_BLAME_TITLE,
        GIT_HISTORY_BLAME_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `PRJ-117` for a
    /// path that cannot be one, `PRJ-101` for a project without a folder that can be read.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitBlameAnswer, CodedError> {
        let project = checked_file(
            self.ports.projects.as_ref(),
            *request.principal,
            request.input.project,
            &request.input.path,
        )?;
        let settings = self.ports.store.git_settings(project)?;
        if !settings.enabled {
            return Ok(GitBlameAnswer::without(false, GitBlameState::Off));
        }
        let path = request.input.path.as_str();
        let blame = match self.blame_of(project, path, &settings)? {
            Ok(blame) => blame,
            Err(state) => return Ok(GitBlameAnswer::without(true, state)),
        };
        Ok(answer_of(
            &blame,
            &request.input.symbols,
            (&settings, request.ui_proven),
        ))
    }
}

impl GitHistoryBlame {
    /// The blame of the file at the head: the stored one if it is the one of today, else a new
    /// one. The inner error is the state to answer with.
    fn blame_of(
        &self,
        project: ProjectId,
        path: &str,
        settings: &GitHistorySettings,
    ) -> Result<Result<StoredBlame, GitBlameState>, CodedError> {
        let ports = &self.ports;
        let Some(head) = ports.reader.head(project)? else {
            return Ok(Err(GitBlameState::Unavailable));
        };
        let key = (project.get(), path.to_owned());
        if let Some(known) = self.known(project, path, (&key, &head), settings)? {
            return Ok(known);
        }
        let Some(_turn) = ports.state.turn() else {
            return Ok(Err(GitBlameState::Busy));
        };
        // Whoever had the turn before may have done the work.
        if let Some(known) = self.known(project, path, (&key, &head), settings)? {
            return Ok(known);
        }
        let now = ports.clock.now().0;
        match ports.reader.blame(project, path, cutoff(settings, now))? {
            Ok(read) => {
                ports.store.store_git_blame(project, path, &read, now)?;
                Ok(ports
                    .store
                    .git_blame(project, path)?
                    .ok_or(GitBlameState::Unavailable))
            }
            Err(failure) => {
                ports
                    .state
                    .remember(key, (head, settings.depth_months), failure);
                Ok(Err(state_of(failure)))
            }
        }
    }

    /// What is known without a new blame: the stored blame of this head, or the failure that was
    /// remembered for it.
    fn known(
        &self,
        project: ProjectId,
        path: &str,
        (key, head): (&(u64, String), &CommitHash),
        settings: &GitHistorySettings,
    ) -> Result<Option<Result<StoredBlame, GitBlameState>>, CodedError> {
        let ports = &self.ports;
        let stored = ports.store.git_blame(project, path)?;
        if let Some(blame) = stored.filter(|blame| blame.head == *head) {
            return Ok(Some(Ok(blame)));
        }
        Ok(ports
            .state
            .failure(key, head, settings.depth_months)
            .map(|failure| Err(state_of(failure))))
    }
}

fn state_of(failure: GitBlameFailure) -> GitBlameState {
    match failure {
        GitBlameFailure::Unavailable => GitBlameState::Unavailable,
        GitBlameFailure::TooBig => GitBlameState::TooBig,
        GitBlameFailure::TooSlow => GitBlameState::TooSlow,
    }
}

/// The answer for a blame: the main author of the file and of each symbol.
fn answer_of(
    blame: &StoredBlame,
    symbols: &[GitSymbolLines],
    shown: (&GitHistorySettings, bool),
) -> GitBlameAnswer {
    GitBlameAnswer {
        enabled: true,
        state: GitBlameState::Ready,
        lines: blame.lines,
        stand: Some(blame.head.as_str().to_owned()),
        file: Some(main_author(blame, (1, blame.lines), shown)),
        symbols: symbols
            .iter()
            .take(GIT_SYMBOLS_MAX)
            .map(|symbol| GitSymbolAuthor {
                id: symbol.id,
                main: main_author(blame, (symbol.first_line, symbol.last_line), shown),
            })
            .collect(),
    }
}

/// The hunks that can hold a line from `first` to `last`. The hunks are sorted by their first
/// line and do not overlap, so a binary search finds where to start: the hunk before the first
/// one that starts inside the range may reach into it.
fn hunks_in(
    hunks: &[StoredBlameHunk],
    (first, last): (u32, u32),
) -> impl Iterator<Item = &StoredBlameHunk> {
    let start = hunks
        .partition_point(|hunk| hunk.first_line < first)
        .saturating_sub(1);
    hunks
        .iter()
        .skip(start)
        .take_while(move |hunk| hunk.first_line <= last)
}

/// The person who holds most of the lines `first` to `last` (both included); a tie goes to the
/// smaller pseudonym, so the answer does not change between calls. Lines that no person counts for
/// stay in the denominator.
fn main_author(
    blame: &StoredBlame,
    (first, last): (u32, u32),
    (settings, in_ui): (&GitHistorySettings, bool),
) -> GitMainAuthor {
    let total = if first >= 1 && last >= first {
        last - first + 1
    } else {
        u32::default()
    };
    let mut held: HashMap<&str, (&StoredAuthor, u32)> = HashMap::new();
    for hunk in hunks_in(&blame.hunks, (first, last)) {
        let Some(author) = &hunk.author else {
            continue;
        };
        let from = hunk.first_line.max(first);
        let to = hunk
            .first_line
            .saturating_add(hunk.lines.saturating_sub(1))
            .min(last);
        if to >= from {
            held.entry(author.pseudonym.as_str())
                .or_insert((author, 0))
                .1 += to - from + 1;
        }
    }
    let best = held.into_values().max_by(|(left, a), (right, b)| {
        a.cmp(b).then_with(|| right.pseudonym.cmp(&left.pseudonym))
    });
    match best {
        Some((author, lines)) if total > 0 => GitMainAuthor {
            author: author.shown(settings, in_ui),
            share: lines.saturating_mul(PERCENT) / total,
        },
        _ => GitMainAuthor {
            author: None,
            share: u32::default(),
        },
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::AuthorDisplay;

    use super::*;

    fn author(number: u8) -> StoredAuthor {
        StoredAuthor {
            pseudonym: format!("P-0000000{number}"),
            name: Some(format!("Person {number}")),
        }
    }

    fn hunk(first_line: u32, lines: u32, by: Option<u8>) -> StoredBlameHunk {
        StoredBlameHunk {
            first_line,
            lines,
            author: by.map(author),
        }
    }

    /// Ten lines: 1 to 4 by person 1, 5 to 6 by nobody, 7 to 10 by person 2 .
    fn blame() -> StoredBlame {
        StoredBlame {
            head: CommitHash::new("a".repeat(40)).unwrap(),
            lines: 10,
            hunks: vec![hunk(1, 4, Some(1)), hunk(5, 2, None), hunk(7, 4, Some(2))],
        }
    }

    fn shown(display: AuthorDisplay) -> GitHistorySettings {
        GitHistorySettings {
            display,
            ..GitHistorySettings::default()
        }
    }

    #[test]
    fn the_main_author_has_the_most_lines_and_lines_of_nobody_lower_the_share() {
        let settings = shown(AuthorDisplay::Name);
        let all = main_author(&blame(), (1, 10), (&settings, true));
        assert_eq!(all.share, 40);
        assert_eq!(
            all.author.as_deref(),
            Some("Person 1"),
            "a tie: the smaller pseudonym"
        );
        let tail = main_author(&blame(), (6, 10), (&settings, true));
        assert_eq!((tail.author.as_deref(), tail.share), (Some("Person 2"), 80));
        let gap = main_author(&blame(), (5, 6), (&settings, true));
        assert_eq!((gap.author, gap.share), (None, 0));
    }

    #[test]
    fn the_search_for_the_hunks_of_a_range_finds_what_a_full_run_finds() {
        let hunks: Vec<_> = (0..40)
            .map(|number: u32| hunk(number * 3 + 1, 3, Some(u8::try_from(number % 3).unwrap())))
            .collect();
        for first in 0..125 {
            for last in first..125 {
                let found: Vec<_> = hunks_in(&hunks, (first, last)).collect();
                let reaching: Vec<_> = hunks
                    .iter()
                    .filter(|h| h.first_line <= last && h.first_line + h.lines > first)
                    .collect();
                assert!(
                    reaching.iter().all(|h| found.contains(h)),
                    "{first}..{last} misses a hunk"
                );
                assert!(found.len() <= reaching.len() + 1, "{first}..{last}");
            }
        }
    }

    #[test]
    fn lines_that_cannot_be_are_nobodys_and_the_display_decides_what_is_shown() {
        let settings = shown(AuthorDisplay::Name);
        for lines in [(0, 3), (5, 2), (11, 12)] {
            assert_eq!(
                main_author(&blame(), lines, (&settings, true)).author,
                None,
                "{lines:?}"
            );
        }
        let agent = main_author(&blame(), (7, 10), (&settings, false));
        assert_eq!(agent.author.as_deref(), Some("P-00000002"));
        let off = shown(AuthorDisplay::Off);
        assert_eq!(main_author(&blame(), (7, 10), (&off, true)).author, None);
    }

    #[test]
    fn at_most_500_symbols_are_answered_in_the_order_asked() {
        let settings = shown(AuthorDisplay::Pseudonym);
        let asked: Vec<GitSymbolLines> = (0..501)
            .map(|id| GitSymbolLines {
                id,
                first_line: 1,
                last_line: 4,
            })
            .collect();
        let answer = answer_of(&blame(), &asked, (&settings, true));
        assert_eq!(answer.symbols.len(), GIT_SYMBOLS_MAX);
        assert_eq!(answer.symbols[1].id, 1);
        assert_eq!(answer.symbols[0].main.share, 100);
    }

    #[test]
    fn only_a_few_requests_wait_for_their_turn() {
        let state = BlameState::default();
        let holder = state.turn().unwrap();
        std::thread::scope(|scope| {
            let waiting: Vec<_> = (0..GIT_BLAME_WAITING_MAX)
                .map(|_| scope.spawn(|| drop(state.turn())))
                .collect();
            while state.waiting.load(Ordering::SeqCst) < GIT_BLAME_WAITING_MAX {
                std::thread::yield_now();
            }
            assert!(state.turn().is_none(), "one more than the limit is refused");
            drop(holder);
            for handle in waiting {
                handle.join().unwrap();
            }
        });
        assert!(state.turn().is_some(), "the turns are free again");
    }

    #[test]
    fn the_job_gives_way_to_a_request_that_waits() {
        let state = BlameState::default();
        let order = Mutex::new(Vec::new());
        let holder = state.turn().unwrap();
        std::thread::scope(|scope| {
            let screen = scope.spawn(|| {
                let _turn = state.turn();
                order.lock().unwrap().push("screen");
            });
            while state.waiting.load(Ordering::SeqCst) == usize::default() {
                std::thread::yield_now();
            }
            let job = scope.spawn(|| {
                let _turn = state.job_turn();
                order.lock().unwrap().push("job");
            });
            std::thread::sleep(Duration::from_millis(GIT_BLAME_YIELD_MILLIS * 3));
            drop(holder);
            screen.join().unwrap();
            job.join().unwrap();
        });
        assert_eq!(*order.lock().unwrap(), ["screen", "job"]);
    }

    #[test]
    fn a_failed_blame_is_remembered_for_the_head_it_failed_at_only() {
        let state = BlameState::default();
        let key = (1, "a".to_owned());
        let old = CommitHash::new("a".repeat(40)).unwrap();
        let new = CommitHash::new("b".repeat(40)).unwrap();
        state.remember(key.clone(), (old.clone(), None), GitBlameFailure::TooSlow);
        assert_eq!(
            state.failure(&key, &old, None),
            Some(GitBlameFailure::TooSlow)
        );
        assert_eq!(state.failure(&key, &new, None), None);
    }

    #[test]
    fn a_failure_is_void_once_the_depth_of_the_history_changes() {
        let state = BlameState::default();
        let key = (1, "a".to_owned());
        let head = CommitHash::new("a".repeat(40)).unwrap();
        state.remember(
            key.clone(),
            (head.clone(), Some(6)),
            GitBlameFailure::TooBig,
        );
        assert_eq!(
            state.failure(&key, &head, Some(6)),
            Some(GitBlameFailure::TooBig)
        );
        assert_eq!(state.failure(&key, &head, Some(12)), None);
        assert_eq!(state.failure(&key, &head, None), None);
    }

    fn failed_file(number: usize) -> (u64, String) {
        (1, format!("file{number}"))
    }

    /// A list of failures that holds as many as it keeps, all at one head.
    fn full_list() -> (BlameState, CommitHash) {
        let state = BlameState::default();
        let head = CommitHash::new("a".repeat(40)).unwrap();
        for number in 0..GIT_BLAME_FAILURES_KEPT {
            state.remember(
                failed_file(number),
                (head.clone(), None),
                GitBlameFailure::TooBig,
            );
        }
        (state, head)
    }

    #[test]
    fn a_failure_that_is_asked_again_when_the_list_is_full_evicts_nothing() {
        let (state, head) = full_list();
        let file = failed_file;
        state.remember(file(0), (head.clone(), None), GitBlameFailure::TooSlow);
        assert_eq!(
            state.failure(&file(0), &head, None),
            Some(GitBlameFailure::TooSlow)
        );
        assert!(state.failure(&file(1), &head, None).is_some());
    }

    #[test]
    fn a_full_list_of_failures_drops_the_one_asked_for_least_recently() {
        let (state, head) = full_list();
        let file = failed_file;
        // Asking for the first one makes the second one the oldest.
        assert!(state.failure(&file(0), &head, None).is_some());
        state.remember(
            file(GIT_BLAME_FAILURES_KEPT),
            (head.clone(), None),
            GitBlameFailure::TooBig,
        );
        assert!(state.failure(&file(0), &head, None).is_some());
        assert!(state.failure(&file(1), &head, None).is_none());
        assert!(
            state
                .failure(&file(GIT_BLAME_FAILURES_KEPT), &head, None)
                .is_some()
        );
    }
}
