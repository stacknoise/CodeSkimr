//! The command `git_history.ticket_symbols`: the symbols of the newest scan whose lines the commits
//! of one ticket changed (ADR 0263, package 3c). The match is made over the lines of the commits,
//! so it is an approximation, as in `git_history.file` with lines.
//!
//! The answer holds paths, names and counts, never an author, so it needs no proof of the UI.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use codeskimr_application::{
    error::CodedError,
    registry::{Command, CommandDescriptor, Request},
};
use codeskimr_domain::{
    CommitHash, ProjectId, RelativePath, SnapshotId, StoredTicketRanges, Symbol, SymbolId,
};
use serde::{Deserialize, Serialize};

use crate::consts::{
    GIT_HISTORY_TICKET_SYMBOLS, GIT_HISTORY_TICKET_SYMBOLS_DESCRIPTION,
    GIT_HISTORY_TICKET_SYMBOLS_TITLE, GIT_TICKET_FILES_MAX, GIT_TICKET_RANGES_MAX,
    GIT_TICKET_SYMBOLS_MAX,
};
use crate::diff_descriptor;
use crate::git_history_file::checked_ticket;
use crate::ports::GitHistoryPorts;

/// The input of `git_history.ticket_symbols`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitTicketSymbolsInput {
    /// Id of the project.
    pub project: u64,
    /// The ticket as `git_history.tickets` lists it.
    pub ticket: String,
}

/// One symbol the commits of the ticket changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitTicketSymbol {
    /// The path of the file that declares it.
    pub path: String,
    /// Its qualified name.
    pub name: String,
    /// Its kind, as the explorer names it.
    pub kind: &'static str,
    /// Its first line in the newest scan, counted from one.
    pub first_line: u32,
    /// Its last line.
    pub last_line: u32,
    /// How many commits of the ticket changed lines of it.
    pub commits: u32,
}

/// The answer of `git_history.ticket_symbols`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitTicketSymbolsAnswer {
    /// Whether the project reads its Git history; `false` means that `symbols` is empty because
    /// nothing is read.
    pub enabled: bool,
    /// Whether the project has a scan to take the symbols from.
    pub scanned: bool,
    /// The symbols, those that more commits of the ticket touched first.
    pub symbols: Vec<GitTicketSymbol>,
    /// Whether files or symbols beyond the limits are missing.
    pub more: bool,
}

/// Names the symbols that the commits of one ticket changed.
pub struct GitHistoryTicketSymbols {
    pub(super) ports: Arc<GitHistoryPorts>,
}

/// The entries of one file, as the commits changed it.
type FileEntries<'a> = BTreeMap<&'a str, Vec<&'a StoredTicketRanges>>;

fn by_file(entries: &[StoredTicketRanges]) -> FileEntries<'_> {
    let mut files = FileEntries::new();
    for entry in entries {
        files.entry(entry.path.as_str()).or_default().push(entry);
    }
    files
}

/// The files to look up, at most `max`: those that more commits of the ticket changed come first
/// (equal counts by path), so the cut keeps the busiest files and not the first in the alphabet.
/// The flag says that files were left out.
fn busiest_files(
    files: FileEntries<'_>,
    max: usize,
) -> (Vec<(&str, Vec<&StoredTicketRanges>)>, bool) {
    let mut ordered: Vec<_> = files.into_iter().collect();
    let cut = ordered.len() > max;
    ordered.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(b.0)));
    ordered.truncate(max);
    (ordered, cut)
}

/// The lines of a symbol in the newest scan, counted from one.
fn lines_of(symbol: &Symbol) -> (u32, u32) {
    (
        symbol.span.start().line.saturating_add(1),
        symbol.span.end().line.saturating_add(1),
    )
}

/// The symbols of one file that the entries touched, each with the number of commits, without a
/// symbol that contains another touched one (a type is touched whenever a member is).
fn touched_in(
    path: &str,
    symbols: &[Symbol],
    entries: &[&StoredTicketRanges],
) -> Vec<GitTicketSymbol> {
    let hits: Vec<(&Symbol, BTreeSet<&CommitHash>)> = symbols
        .iter()
        .filter_map(|symbol| {
            let (first, last) = lines_of(symbol);
            let commits: BTreeSet<&CommitHash> = entries
                .iter()
                .filter(|entry| entry.ranges.iter().any(|range| range.touches(first, last)))
                .map(|entry| &entry.commit)
                .collect();
            (!commits.is_empty()).then_some((symbol, commits))
        })
        .collect();
    let parents: BTreeSet<SymbolId> = hits
        .iter()
        .filter_map(|(symbol, _)| symbol.parent)
        .collect();
    hits.into_iter()
        .filter(|(symbol, _)| !parents.contains(&symbol.id))
        .map(|(symbol, commits)| {
            let (first_line, last_line) = lines_of(symbol);
            GitTicketSymbol {
                path: path.to_owned(),
                name: symbol.qualified_name.to_string(),
                kind: symbol.kind.label(),
                first_line,
                last_line,
                commits: u32::try_from(commits.len()).unwrap_or(u32::MAX),
            }
        })
        .collect()
}

/// The symbols of the files that a list of tickets touches, read once per file.
pub(crate) type FileSymbols = BTreeMap<String, Vec<Symbol>>;

/// How many symbols of the newest scan (`snapshot`) the commits of one ticket changed, the same
/// symbols that `git_history.ticket_symbols` lists (without the cut at its maximum). The symbols
/// of a file are read once for all tickets, through `cache`.
///
/// The count is an addition to the list of tickets: a ticket whose ranges or whose files cannot be
/// read has no count (`None`), and the list stays.
pub(crate) fn symbol_count(
    ports: &GitHistoryPorts,
    (project, snapshot): (ProjectId, SnapshotId),
    ticket: &str,
    cache: &mut FileSymbols,
) -> Option<u32> {
    counted(ports, (project, snapshot), ticket, cache).ok()
}

fn counted(
    ports: &GitHistoryPorts,
    (project, snapshot): (ProjectId, SnapshotId),
    ticket: &str,
    cache: &mut FileSymbols,
) -> Result<u32, CodedError> {
    let entries = ports
        .store
        .git_ticket_ranges(project, ticket, GIT_TICKET_RANGES_MAX)?;
    sum_symbols(&entries, cache, &mut |relative| {
        ports.index.file_symbols(snapshot, relative)
    })
}

/// The symbols that the `entries` of one ticket touch, summed over its busiest files. `read`
/// gives the symbols of a file; it is asked once for each file of all the calls that share
/// `cache`, and a failure of it fails the sum.
fn sum_symbols(
    entries: &[StoredTicketRanges],
    cache: &mut FileSymbols,
    read: &mut dyn FnMut(&RelativePath) -> Result<Vec<Symbol>, CodedError>,
) -> Result<u32, CodedError> {
    let (files, _) = busiest_files(by_file(entries), GIT_TICKET_FILES_MAX);
    let mut count = 0usize;
    for (path, file_entries) in files {
        let Ok(relative) = RelativePath::new(path) else {
            continue;
        };
        if !cache.contains_key(path) {
            cache.insert(path.to_owned(), read(&relative)?);
        }
        let symbols = cache.get(path).map_or(&[][..], Vec::as_slice);
        count = count.saturating_add(touched_in(path, symbols, &file_entries).len());
    }
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

impl GitHistoryTicketSymbols {
    /// The symbols of the files of the ticket, in the newest snapshot.
    fn symbols_of(
        &self,
        project: ProjectId,
        entries: &[StoredTicketRanges],
    ) -> Result<Option<(Vec<GitTicketSymbol>, bool)>, CodedError> {
        let Some(snapshot) = self.ports.index.latest_snapshot(project)? else {
            return Ok(None);
        };
        let (files, mut more) = busiest_files(by_file(entries), GIT_TICKET_FILES_MAX);
        let mut found = Vec::new();
        for (path, file_entries) in files {
            let Ok(relative) = RelativePath::new(path) else {
                continue;
            };
            let symbols = self.ports.index.file_symbols(snapshot.id, &relative)?;
            found.extend(touched_in(path, &symbols, &file_entries));
        }
        found.sort_by(|a, b| {
            b.commits
                .cmp(&a.commits)
                .then_with(|| a.path.cmp(&b.path))
                .then_with(|| a.first_line.cmp(&b.first_line))
        });
        more |= found.len() > GIT_TICKET_SYMBOLS_MAX;
        found.truncate(GIT_TICKET_SYMBOLS_MAX);
        Ok(Some((found, more)))
    }
}

impl Command for GitHistoryTicketSymbols {
    type Input = GitTicketSymbolsInput;
    type Output = GitTicketSymbolsAnswer;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GIT_HISTORY_TICKET_SYMBOLS,
        GIT_HISTORY_TICKET_SYMBOLS_TITLE,
        GIT_HISTORY_TICKET_SYMBOLS_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `PRJ-118` for a
    /// ticket that cannot be one.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitTicketSymbolsAnswer, CodedError> {
        let project = checked_ticket(
            &self.ports,
            *request.principal,
            request.input.project,
            &request.input.ticket,
        )?;
        let store = self.ports.store.as_ref();
        if !store.git_settings(project)?.enabled {
            return Ok(answer(false, false, Vec::new(), false));
        }
        let entries =
            store.git_ticket_ranges(project, &request.input.ticket, GIT_TICKET_RANGES_MAX)?;
        let capped = entries.len() >= usize::try_from(GIT_TICKET_RANGES_MAX).unwrap_or(usize::MAX);
        Ok(match self.symbols_of(project, &entries)? {
            None => answer(true, false, Vec::new(), false),
            Some((symbols, more)) => answer(true, true, symbols, more || capped),
        })
    }
}

fn answer(
    enabled: bool,
    scanned: bool,
    symbols: Vec<GitTicketSymbol>,
    more: bool,
) -> GitTicketSymbolsAnswer {
    GitTicketSymbolsAnswer {
        enabled,
        scanned,
        symbols,
        more,
    }
}

#[cfg(test)]
#[path = "git_history_ticket_symbols_tests.rs"]
mod tests;
