//! What the stored Git history answers (ADR 0263, package 3): the commits of a file, the tickets
//! and the commits of a ticket.

use codeskimr_application::ports::{GitCommitChanges, HotspotFile, Hotspots, ScanChange};
use codeskimr_domain::{
    ChangedLines, CommitHash, LanguageId, StoredAuthor, StoredChange, StoredCommit,
    StoredFileCommit, StoredTicket, StoredTicketRanges,
};
use rusqlite::{Connection, Row, params};

use crate::codec::{Cols, id_from, small, small_from, text_and_two_numbers};
use crate::consts::TICKET_LIST_SEPARATOR;
use crate::error::StorageResult;
use crate::hotspots::hotspot_file;
use crate::sql;

/// The columns of one row of the list of tickets, as stored.
struct RawTicket {
    ticket: String,
    commits: i64,
    last: i64,
    files: i64,
    authors: i64,
    title: String,
}

impl RawTicket {
    /// The ticket, with the counts checked.
    fn ticket(self) -> StorageResult<StoredTicket> {
        Ok(StoredTicket {
            ticket: self.ticket,
            commits: id_from(self.commits)?,
            last: self.last,
            files: id_from(self.files)?,
            authors: id_from(self.authors)?,
            title: self.title,
        })
    }
}

/// The columns of one row of the query, as stored.
struct RawRow {
    hash: String,
    committed: i64,
    subject: String,
    pseudonym: String,
    name: Option<String>,
    added: i64,
    removed: i64,
    ranges: Option<String>,
    tickets: Option<String>,
}

impl RawRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        let cols = Cols::new(row);
        Ok(Self {
            hash: cols.take()?,
            committed: cols.take()?,
            subject: cols.take()?,
            pseudonym: cols.take()?,
            name: cols.take()?,
            added: cols.take()?,
            removed: cols.take()?,
            ranges: cols.take()?,
            tickets: cols.take()?,
        })
    }

    fn commit(self) -> StorageResult<StoredFileCommit> {
        let tickets = split_tickets(self.tickets.as_deref());
        Ok(StoredFileCommit {
            hash: CommitHash::new(self.hash)?,
            committed: self.committed,
            subject: self.subject,
            author: StoredAuthor {
                pseudonym: self.pseudonym,
                name: self.name,
            },
            added: small_from(self.added)?,
            removed: small_from(self.removed)?,
            ranges: self
                .ranges
                .as_deref()
                .map(ChangedLines::parse_list)
                .unwrap_or_default(),
            tickets,
        })
    }
}

/// The ticket numbers of a joined list, sorted: the joined list has no order of its own, sorted
/// the answer does not depend on one.
fn split_tickets(list: Option<&str>) -> Vec<String> {
    let mut tickets: Vec<String> = list
        .iter()
        .flat_map(|list| list.split(TICKET_LIST_SEPARATOR))
        .map(str::to_owned)
        .collect();
    tickets.sort();
    tickets
}

/// The commits that changed `path`, newest first, at most `limit` of them.
pub(crate) fn file_commits(
    conn: &Connection,
    path: &str,
    limit: u32,
) -> StorageResult<Vec<StoredFileCommit>> {
    let mut statement = conn.prepare_cached(sql::GIT_FILE_COMMITS)?;
    let rows = statement.query_map(params![path, i64::from(limit)], RawRow::read)?;
    rows.map(|row| row?.commit()).collect()
}

/// The tickets that stored commits name, the one named last first, at most `limit` of them.
/// With `pattern` only those a pattern found, by its position in the list of patterns.
pub(crate) fn tickets(
    conn: &Connection,
    limit: u32,
    pattern: Option<u32>,
) -> StorageResult<Vec<StoredTicket>> {
    let mut statement = conn.prepare_cached(sql::GIT_TICKETS)?;
    let rows = statement.query_map(params![i64::from(limit), pattern.map(i64::from)], |row| {
        let cols = Cols::new(row);
        Ok(RawTicket {
            ticket: cols.take()?,
            commits: cols.take()?,
            last: cols.take()?,
            files: cols.take()?,
            authors: cols.take()?,
            title: cols.take()?,
        })
    })?;
    let mut found = Vec::new();
    for row in rows {
        found.push(row?.ticket()?);
    }
    Ok(found)
}

/// The commits that name `ticket`, newest first, at most `limit`, each with the files it changed.
pub(crate) fn ticket_commits(
    conn: &Connection,
    ticket: &str,
    limit: u32,
) -> StorageResult<Vec<StoredCommit>> {
    let mut statement = conn.prepare_cached(sql::GIT_TICKET_COMMITS)?;
    let rows = statement.query_map(params![ticket, i64::from(limit)], |row| {
        let cols = Cols::new(row);
        Ok(RawCommit {
            hash: cols.take()?,
            committed: cols.take()?,
            subject: cols.take()?,
            pseudonym: cols.take()?,
            name: cols.take()?,
            tickets: cols.take()?,
        })
    })?;
    let mut found = Vec::new();
    for row in rows {
        let raw = row?;
        let changes = changes_of(conn, &raw.hash)?;
        found.push(StoredCommit {
            hash: CommitHash::new(raw.hash)?,
            committed: raw.committed,
            subject: raw.subject,
            author: StoredAuthor {
                pseudonym: raw.pseudonym,
                name: raw.name,
            },
            tickets: split_tickets(raw.tickets.as_deref()),
            changes,
        });
    }
    Ok(found)
}

/// The columns of one commit of a ticket, as stored.
struct RawCommit {
    hash: String,
    committed: i64,
    subject: String,
    pseudonym: String,
    name: Option<String>,
    tickets: Option<String>,
}

fn changes_of(conn: &Connection, hash: &str) -> StorageResult<Vec<StoredChange>> {
    let mut statement = conn.prepare_cached(sql::GIT_COMMIT_CHANGES)?;
    let rows = statement.query_map(params![hash], text_and_two_numbers)?;
    let mut changes = Vec::new();
    for row in rows {
        let (path, added, removed) = row?;
        changes.push(StoredChange {
            path,
            added: small_from(added)?,
            removed: small_from(removed)?,
        });
    }
    Ok(changes)
}

/// The changed lines of the files of the commits that name `ticket`, the newest commit first, at
/// most `limit` entries.
pub(crate) fn ticket_ranges(
    conn: &Connection,
    ticket: &str,
    limit: u32,
) -> StorageResult<Vec<StoredTicketRanges>> {
    let mut statement = conn.prepare_cached(sql::GIT_TICKET_RANGES)?;
    let rows = statement.query_map(params![ticket, i64::from(limit)], |row| {
        let cols = Cols::new(row);
        Ok(RawRanges {
            path: cols.take()?,
            commit: cols.take()?,
            ranges: cols.take()?,
        })
    })?;
    rows.map(|row| row?.stored()).collect()
}

/// The columns of one row of the lines of a ticket, as stored.
struct RawRanges {
    path: String,
    commit: String,
    ranges: String,
}

impl RawRanges {
    fn stored(self) -> StorageResult<StoredTicketRanges> {
        Ok(StoredTicketRanges {
            path: self.path,
            commit: CommitHash::new(self.commit)?,
            ranges: ChangedLines::parse_list(&self.ranges),
        })
    }
}

/// The files of the newest snapshot that commits changed since `since`, the most commits times
/// complexity first, at most `limit` (ADR 0263, package 4).
pub(crate) fn git_hotspots(
    conn: &Connection,
    project: i64,
    (since, limit): (i64, u32),
    language: Option<&LanguageId>,
) -> StorageResult<Hotspots> {
    let language = language.map(ToString::to_string);
    let files: Vec<HotspotFile> = conn
        .prepare_cached(sql::GIT_HOTSPOT_FILES)?
        .query_map(
            params![project, since, i64::from(limit), language],
            hotspot_file,
        )?
        .collect::<Result<_, _>>()?;
    let total: i64 = conn.query_row(
        sql::GIT_HOTSPOT_TOTAL,
        params![project, since, language],
        |row| row.get(0),
    )?;
    Ok(Hotspots {
        scans: u32::default(),
        files,
        total: small(total),
    })
}

/// The newest commits since `since` with their files, oldest first; `truncated` says that older
/// commits of the period were left out (ADR 0263, package 4).
pub(crate) fn git_commit_changes(
    conn: &Connection,
    project: i64,
    since: i64,
    (language, limit): (Option<&LanguageId>, u32),
) -> StorageResult<GitCommitChanges> {
    let language = language.map(ToString::to_string);
    let asked = i64::from(limit).saturating_add(1);
    let mut statement = conn.prepare_cached(sql::GIT_COUPLING_COMMITS)?;
    let rows = statement.query_map(params![project, since, asked, language], |row| {
        let cols = Cols::new(row);
        Ok(CommitFile {
            hash: cols.take()?,
            committed: cols.take()?,
            path: cols.take()?,
            counts: cols.take()?,
        })
    })?;
    let mut commits: Vec<(String, ScanChange)> = Vec::new();
    for row in rows {
        add_file(&mut commits, row?);
    }
    let truncated = commits.len() > usize::try_from(limit).unwrap_or(usize::MAX);
    if truncated {
        commits.remove(0);
    }
    Ok(GitCommitChanges {
        commits: commits.into_iter().map(|(_, commit)| commit).collect(),
        truncated,
    })
}

/// One row of the files of the commits: a file of a commit, and whether it counts.
struct CommitFile {
    hash: String,
    committed: i64,
    path: String,
    counts: bool,
}

/// Puts a file to its commit, the last of `commits` if it has the hash, else a new one.
fn add_file(commits: &mut Vec<(String, ScanChange)>, file: CommitFile) {
    if commits.last().is_none_or(|(last, _)| *last != file.hash) {
        let commit = ScanChange {
            snapshot: u64::default(),
            created: file.committed,
            changed: u32::default(),
            after_update: false,
            paths: Vec::new(),
        };
        commits.push((file.hash, commit));
    }
    if let Some((_, commit)) = commits.last_mut() {
        commit.changed = commit.changed.saturating_add(1);
        if file.counts {
            commit.paths.push(file.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_separator_of_the_query_is_the_one_the_rows_are_split_at() {
        let quoted = format!("'{TICKET_LIST_SEPARATOR}'");
        assert!(sql::GIT_FILE_COMMITS.contains(&quoted));
    }
}
