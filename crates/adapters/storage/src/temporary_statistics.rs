//! Answers of the statistics screen while the counted numbers cannot be stored.
//!
//! The numbers of a snapshot are stored with a write. While a scan of another process holds the
//! write lock longer than the busy timeout, that write fails with `STO-302` (issue 903). Reading
//! needs no write lock (write-ahead log), so the question is answered without storing: the
//! numbers are counted on a read connection of their own and kept as temporary tables of that
//! connection, which hide the stored ones for the questions of this read and live in memory
//! only. They are dropped when the answer is there, so nothing is kept for a large project, and
//! the next question stores them as soon as the lock is free.

use rusqlite::{Connection, params};

use crate::consts::{
    CREATE_TABLE_PREFIX, CREATE_TEMP_TABLE_PREFIX, DROP_TEMP_TABLE_PREFIX, STATISTICS_TABLES,
};
use crate::error::StorageResult;
use crate::sql;

/// Creates the temporary tables of `conn`, fills them with `fill`, answers with `work` and drops
/// them again, also if one of the two failed.
pub(crate) fn with_temporary_tables<T>(
    conn: &Connection,
    fill: impl FnOnce(&Connection) -> StorageResult<()>,
    work: impl FnOnce(&Connection) -> StorageResult<T>,
) -> StorageResult<T> {
    copy_tables(conn)?;
    let answer = fill(conn).and_then(|()| work(conn));
    let dropped = drop_tables(conn);
    let value = answer?;
    dropped?;
    Ok(value)
}

/// Creates a temporary table for each table of the numbers, with the indexes of the file, so
/// the questions find them first.
fn copy_tables(conn: &Connection) -> StorageResult<()> {
    for table in STATISTICS_TABLES {
        let statements: Vec<String> = conn
            .prepare_cached(sql::SCHEMA_OF_TABLE)?
            .query_map(params![table], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        for statement in statements {
            conn.execute_batch(&statement.replacen(
                CREATE_TABLE_PREFIX,
                CREATE_TEMP_TABLE_PREFIX,
                1,
            ))?;
        }
    }
    Ok(())
}

/// Drops the temporary tables (and with them their indexes).
fn drop_tables(conn: &Connection) -> StorageResult<()> {
    for table in STATISTICS_TABLES {
        conn.execute_batch(&[DROP_TEMP_TABLE_PREFIX, table].concat())?;
    }
    Ok(())
}
