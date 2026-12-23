//! The command `git_history.symbols`: how often and when the symbols of one file changed (ADR 0263,
//! package 3c). It is the bulk form of `git_history.file` with lines, made for the columns of the
//! explorer: one call for all members of a type instead of one for each.
//!
//! The answer holds counts and times only, never an author, so it needs no proof of the UI.

use std::sync::Arc;

use codeskimr_application::{
    error::CodedError,
    registry::{Command, CommandDescriptor, Request, UiProof},
};
use codeskimr_domain::StoredFileCommit;
use serde::{Deserialize, Serialize};

use crate::consts::{
    GIT_FILE_LIMIT_MAX, GIT_HISTORY_SYMBOLS, GIT_HISTORY_SYMBOLS_DESCRIPTION,
    GIT_HISTORY_SYMBOLS_TITLE, GIT_IMPORT_MONTH_SECONDS, GIT_SYMBOL_MONTHS, GIT_SYMBOLS_MAX,
};
use crate::diff_descriptor;
use crate::git_history_file::checked_file;
use crate::ports::GitHistoryPorts;

/// The lines of one symbol in the newest scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitSymbolLines {
    /// The id the caller gives the symbol; the answer names it again.
    pub id: u64,
    /// The first line of the symbol, counted from one.
    pub first_line: u32,
    /// The last line of the symbol.
    pub last_line: u32,
}

/// The input of `git_history.symbols`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitSymbolsInput {
    /// Id of the project.
    pub project: u64,
    /// The path of the file in the repository, with `/`.
    pub path: String,
    /// The symbols of the file; at most 500 are summed up, the rest is left out.
    pub symbols: Vec<GitSymbolLines>,
}

/// What the history says about one symbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitSymbolActivity {
    /// The id the caller gave the symbol.
    pub id: u64,
    /// When the newest commit that touched its lines was made, in seconds since the Unix epoch;
    /// `null` if none is known.
    pub last: Option<i64>,
    /// How many commits touched its lines in the last 12 months.
    pub changes: u32,
    /// The commits of each of the last 12 months of 30 days, the oldest month first.
    pub months: Vec<u32>,
}

/// The answer of `git_history.symbols`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitSymbolsAnswer {
    /// Whether the project reads its Git history; `false` means that `symbols` is empty because
    /// nothing is read.
    pub enabled: bool,
    /// One entry for each symbol asked for, in the order asked.
    pub symbols: Vec<GitSymbolActivity>,
}

/// Sums up the history of the symbols of one file.
pub struct GitHistorySymbols {
    pub(super) ports: Arc<GitHistoryPorts>,
}

impl Command for GitHistorySymbols {
    type Input = GitSymbolsInput;
    type Output = GitSymbolsAnswer;

    const UI_PROOF: UiProof = UiProof::Optional;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GIT_HISTORY_SYMBOLS,
        GIT_HISTORY_SYMBOLS_TITLE,
        GIT_HISTORY_SYMBOLS_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `PRJ-117` for a
    /// path that cannot be one.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitSymbolsAnswer, CodedError> {
        let project = checked_file(
            &self.ports,
            *request.principal,
            request.input.project,
            &request.input.path,
        )?;
        let store = self.ports.store.as_ref();
        if !store.git_settings(project)?.enabled {
            return Ok(GitSymbolsAnswer {
                enabled: false,
                symbols: Vec::new(),
            });
        }
        let commits = store.git_file_commits(project, &request.input.path, GIT_FILE_LIMIT_MAX)?;
        let now = self.ports.clock.now().0;
        Ok(GitSymbolsAnswer {
            enabled: true,
            symbols: request
                .input
                .symbols
                .iter()
                .take(GIT_SYMBOLS_MAX)
                .map(|symbol| activity_of(*symbol, &commits, now))
                .collect(),
        })
    }
}

/// The history of one symbol: the commits that touched its lines, counted and put into months.
/// A symbol with lines that cannot be (the first below one, or after the last) has none.
fn activity_of(
    symbol: GitSymbolLines,
    commits: &[StoredFileCommit],
    now: i64,
) -> GitSymbolActivity {
    let mut activity = GitSymbolActivity {
        id: symbol.id,
        last: None,
        changes: u32::default(),
        months: vec![u32::default(); GIT_SYMBOL_MONTHS],
    };
    if symbol.first_line < 1 || symbol.last_line < symbol.first_line {
        return activity;
    }
    for commit in commits.iter().filter(|commit| touches(commit, symbol)) {
        activity.last = activity.last.max(Some(commit.committed));
        if let Some(slot) =
            month_slot(commit.committed, now).and_then(|month| activity.months.get_mut(month))
        {
            *slot = slot.saturating_add(1);
            activity.changes = activity.changes.saturating_add(1);
        }
    }
    activity
}

/// Whether the commit changed a line of the symbol; a commit whose lines are not known never does.
fn touches(commit: &StoredFileCommit, symbol: GitSymbolLines) -> bool {
    commit
        .ranges
        .iter()
        .any(|range| range.touches(symbol.first_line, symbol.last_line))
}

/// The place of a commit in the months, the oldest month first, or `None` if it is older than
/// all of them. A commit from the future counts for the newest month.
fn month_slot(committed: i64, now: i64) -> Option<usize> {
    let age = usize::try_from(
        now.saturating_sub(committed).max(i64::default()) / GIT_IMPORT_MONTH_SECONDS,
    )
    .ok()?;
    GIT_SYMBOL_MONTHS.checked_sub(age.checked_add(1)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeskimr_domain::{ChangedLines, CommitHash, StoredAuthor};

    const NOW: i64 = 100 * GIT_IMPORT_MONTH_SECONDS;

    fn commit(age_months: i64, first: u32, last: u32) -> StoredFileCommit {
        StoredFileCommit {
            hash: CommitHash::new("a".repeat(40)).unwrap(),
            committed: NOW - age_months * GIT_IMPORT_MONTH_SECONDS - 1,
            subject: "s".to_owned(),
            author: StoredAuthor {
                pseudonym: "P-00000001".to_owned(),
                name: Some("Grace Canary".to_owned()),
            },
            added: 1,
            removed: 0,
            ranges: vec![ChangedLines::new(first, last).unwrap()],
            tickets: Vec::new(),
        }
    }

    fn symbol(first_line: u32, last_line: u32) -> GitSymbolLines {
        GitSymbolLines {
            id: 7,
            first_line,
            last_line,
        }
    }

    #[test]
    fn commits_that_touch_the_lines_are_counted_by_month() {
        let commits = vec![
            commit(0, 10, 12),
            commit(0, 20, 30),
            commit(3, 11, 11),
            commit(11, 5, 10),
            commit(12, 10, 10),
            commit(40, 10, 10),
        ];
        let found = activity_of(symbol(10, 15), &commits, NOW);
        assert_eq!(found.id, 7);
        assert_eq!(found.changes, 3, "older than twelve months does not count");
        assert_eq!(found.months.len(), GIT_SYMBOL_MONTHS);
        assert_eq!(found.months.last(), Some(&1));
        assert_eq!(found.months.get(GIT_SYMBOL_MONTHS - 4), Some(&1));
        assert_eq!(found.months.first(), Some(&1));
        assert_eq!(found.last, Some(commits[0].committed));
    }

    #[test]
    fn the_last_change_is_known_even_when_it_is_older_than_a_year() {
        let found = activity_of(symbol(10, 10), &[commit(40, 10, 10)], NOW);
        assert_eq!(found.changes, 0);
        assert_eq!(found.last, Some(NOW - 40 * GIT_IMPORT_MONTH_SECONDS - 1));
    }

    #[test]
    fn a_symbol_without_valid_lines_or_a_commit_without_lines_has_no_history() {
        let mut unknown = commit(0, 1, 1);
        unknown.ranges = Vec::new();
        assert_eq!(activity_of(symbol(1, 5), &[unknown], NOW).last, None);
        assert_eq!(
            activity_of(symbol(0, 5), &[commit(0, 1, 5)], NOW).last,
            None
        );
        assert_eq!(
            activity_of(symbol(9, 5), &[commit(0, 1, 9)], NOW).last,
            None
        );
    }

    #[test]
    fn a_commit_from_the_future_counts_for_the_newest_month() {
        assert_eq!(month_slot(NOW + 5, NOW), Some(GIT_SYMBOL_MONTHS - 1));
        assert_eq!(month_slot(NOW - GIT_IMPORT_MONTH_SECONDS * 12, NOW), None);
    }
}
