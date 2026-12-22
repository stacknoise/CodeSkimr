//! What the stored Git history answers (ADR 0263, package 3): the commits of a file.

use codeskimr_domain::{ChangedLines, CommitHash, StoredAuthor, StoredFileCommit};
use rusqlite::{Connection, Row, params};

use crate::codec::{Cols, small_from};
use crate::consts::TICKET_LIST_SEPARATOR;
use crate::error::StorageResult;
use crate::sql;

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
        let mut tickets: Vec<String> = self
            .tickets
            .iter()
            .flat_map(|list| list.split(TICKET_LIST_SEPARATOR))
            .map(str::to_owned)
            .collect();
        // The joined list has no order of its own; sorted, the answer does not depend on one.
        tickets.sort();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_separator_of_the_query_is_the_one_the_rows_are_split_at() {
        let quoted = format!("'{TICKET_LIST_SEPARATOR}'");
        assert!(sql::GIT_FILE_COMMITS.contains(&quoted));
    }
}
