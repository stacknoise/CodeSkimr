//! The stored blame of the files that someone opened (ADR 0263, package 3d).
//!
//! The reader hands over the authors as written in the repository. They are turned into keys here,
//! with the salt of the project, so an address never reaches the file; a name is kept only while
//! the project shows names. The newest blames stay, the oldest are removed past a limit.

use std::collections::HashSet;

use codeskimr_domain::{CommitHash, GitBlameRead, StoredAuthor, StoredBlame, StoredBlameHunk};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::codec::{Cols, small_from};
use crate::consts::GIT_BLAME_FILES_KEPT;
use crate::error::StorageResult;
use crate::git_import::{ensure_author, salt};
use crate::sql;

/// Stores `read` as the blame of `path`, in place of an older one, at time `now`.
pub(crate) fn store_blame(
    tx: &Transaction<'_>,
    path: &str,
    read: &GitBlameRead,
    keep_names: bool,
    now: i64,
) -> StorageResult<()> {
    let salt = salt(tx)?;
    let mut known = HashSet::new();
    let mut keys = Vec::with_capacity(read.authors.len());
    for author in &read.authors {
        let identity = (author.email.as_str(), author.name.as_str());
        keys.push(ensure_author(tx, &salt, identity, keep_names, &mut known)?);
    }
    tx.execute(sql::GIT_BLAME_DELETE, params![path])?;
    tx.execute(
        sql::GIT_BLAME_FILE_INSERT,
        params![path, read.head.as_str(), read.lines, now],
    )?;
    for hunk in &read.hunks {
        let key = hunk.author.and_then(|index| keys.get(index));
        tx.execute(
            sql::GIT_BLAME_HUNK_INSERT,
            params![path, hunk.first_line, hunk.lines, key],
        )?;
    }
    tx.execute(sql::GIT_BLAME_TRIM, params![GIT_BLAME_FILES_KEPT])?;
    Ok(())
}

/// The columns of one run of lines, as stored.
struct RawHunk {
    first_line: i64,
    lines: i64,
    pseudonym: Option<String>,
    name: Option<String>,
}

impl RawHunk {
    fn stored(self) -> StorageResult<StoredBlameHunk> {
        Ok(StoredBlameHunk {
            first_line: small_from(self.first_line)?,
            lines: small_from(self.lines)?,
            author: self.pseudonym.map(|pseudonym| StoredAuthor {
                pseudonym,
                name: self.name,
            }),
        })
    }
}

/// The stored blame of `path`, if there is one.
pub(crate) fn blame(conn: &Connection, path: &str) -> StorageResult<Option<StoredBlame>> {
    let file: Option<(String, i64)> = conn
        .query_row(sql::GIT_BLAME_FILE_SELECT, params![path], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?;
    let Some((head, lines)) = file else {
        return Ok(None);
    };
    let mut statement = conn.prepare_cached(sql::GIT_BLAME_HUNKS_SELECT)?;
    let rows = statement.query_map(params![path], |row| {
        let cols = Cols::new(row);
        Ok(RawHunk {
            first_line: cols.take()?,
            lines: cols.take()?,
            pseudonym: cols.take()?,
            name: cols.take()?,
        })
    })?;
    let mut hunks = Vec::new();
    for row in rows {
        hunks.push(row?.stored()?);
    }
    Ok(Some(StoredBlame {
        head: CommitHash::new(head)?,
        lines: small_from(lines)?,
        hunks,
    }))
}
