//! The catalog: the list of the projects and the identity of the installation (ADR 0095).
//!
//! It holds nothing of a project but its number, its source and the mark of a removal in
//! progress; the project itself lives in its own file. It stays small and is written in short
//! transactions only.

use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use codeskimr_application::error::CodedError;
use codeskimr_application::ids::is_project_number;
use codeskimr_domain::ProjectId;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use super::consts::APPLICATION_ID;
use super::consts::{
    CHECK_OK, HIGHEST_NUMBER_EVER, INSTALLATION_ID, INSTALLATION_INSERT, INSTALLATION_SEPARATOR,
    JOB_ADD_CANCEL_COLUMN, JOB_CANCEL_COLUMN, JOB_HAS_CANCEL_COLUMN, MCP_ADD_PRELIMINARY,
    MCP_ADD_REASON, MCP_ADD_RESPONSE, MCP_ADD_RESPONSE_CUT, MCP_ADD_STALE, MCP_CALLS_TABLE,
    MCP_COLUMN_PRELIMINARY, MCP_COLUMN_REASON, MCP_COLUMN_RESPONSE, MCP_COLUMN_RESPONSE_CUT,
    MCP_COLUMN_STALE, PRAGMA_APPLICATION_ID, PROJECT_ADD_PARENT, PROJECT_ADD_SUB_PATH,
    PROJECT_BY_SOURCE, PROJECT_CLONE_PATHS, PROJECT_COLUMN_PARENT, PROJECT_COLUMN_SUB_PATH,
    PROJECT_COUNT_CLONE_USERS, PROJECT_DELETE, PROJECT_DETACH_CHILDREN, PROJECT_INSERT,
    PROJECT_INSERT_AS, PROJECT_MARK_REMOVING, PROJECT_NUMBERS, PROJECT_REMOVING,
    PROJECT_SET_SOURCE, PROJECT_SOURCE, PROJECTS_TABLE, QUICK_CHECK, REGISTRY_SCHEMA,
    TABLE_HAS_COLUMN,
};
use crate::codec::{Cols, column_int, id_from};
use crate::consts::{
    BUSY_TIMEOUT_MS, JOURNAL_MODE_WAL, NO_CREDENTIAL, PRAGMA_JOURNAL_MODE, SOURCE_GIT,
};
use crate::error::{StorageError, StorageResult};
use crate::projects::SourceColumns;
use codeskimr_domain::ProjectSource;
use std::time::Duration;

/// A project of the catalog: its number and whether its removal has begun.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) project: ProjectId,
    pub(crate) removing: bool,
}

/// The catalog database.
#[derive(Debug)]
pub(crate) struct Registry {
    conn: Mutex<Connection>,
    installation: String,
}

impl Registry {
    /// Opens the catalog at `path`, creating it with the identity of this installation.
    pub(crate) fn open(path: &Path) -> StorageResult<Self> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        Self::prepared(Connection::open(path)?)
    }

    /// A catalog in memory, for tests.
    pub(crate) fn in_memory() -> StorageResult<Self> {
        Self::prepared(Connection::open_in_memory()?)
    }

    fn prepared(conn: Connection) -> StorageResult<Self> {
        conn.busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MS))?;
        // The mode is answered with a row, which `pragma_update` reads and drops.
        let _ = conn.pragma_update(None, PRAGMA_JOURNAL_MODE, JOURNAL_MODE_WAL);
        conn.pragma_update(None, PRAGMA_APPLICATION_ID, APPLICATION_ID)?;
        conn.execute_batch(REGISTRY_SCHEMA)?;
        add_missing_job_columns(&conn)?;
        add_missing_placement_columns(&conn)?;
        let known: Option<String> = conn
            .query_row(INSTALLATION_ID, [], |row| row.get(0))
            .optional()?;
        let installation = if let Some(id) = known {
            id
        } else {
            let id = new_installation_id();
            conn.execute(INSTALLATION_INSERT, params![id])?;
            id
        };
        Ok(Self {
            conn: Mutex::new(conn),
            installation,
        })
    }

    /// Runs `work` in one transaction that takes the write lock at its start, so that no other
    /// process changes what it read before it writes (a read, a comparison and a write are one
    /// step). The transaction is undone if `work` fails.
    pub(super) fn exclusively<T>(
        &self,
        work: impl FnOnce(&Connection) -> Result<T, CodedError>,
    ) -> Result<T, CodedError> {
        let conn = self.conn();
        let database = |error: rusqlite::Error| CodedError::from(StorageError::from(error));
        let transaction =
            Transaction::new_unchecked(&conn, TransactionBehavior::Immediate).map_err(database)?;
        let done = work(&transaction)?;
        transaction.commit().map_err(database)?;
        Ok(done)
    }

    pub(super) fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The identity of this installation, written into every project file.
    pub(crate) fn installation(&self) -> &str {
        &self.installation
    }

    /// The project of `source`, if it is registered.
    pub(crate) fn find(&self, source: &ProjectSource) -> StorageResult<Option<Entry>> {
        let columns = SourceColumns::of(source);
        let found: Option<(i64, i64)> = self
            .conn()
            .query_row(
                PROJECT_BY_SOURCE,
                params![columns.kind, columns.location, columns.branch],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        found
            .map(|(number, removing)| entry(number, removing))
            .transpose()
    }

    /// Registers `source` and returns its new number. A number that ids cannot carry is refused.
    pub(crate) fn register(&self, source: &ProjectSource) -> StorageResult<ProjectId> {
        let columns = SourceColumns::of(source);
        let conn = self.conn();
        conn.execute(
            PROJECT_INSERT,
            params![columns.kind, columns.location, columns.branch],
        )?;
        let project = ProjectId::new(id_from(conn.last_insert_rowid())?);
        if is_project_number(project) {
            Ok(project)
        } else {
            conn.execute(PROJECT_DELETE, params![column_int(project.get())?])?;
            Err(StorageError::OutOfRange)
        }
    }

    /// Registers `source` under a number the caller chose, for a project that is saved with its
    /// id before the catalog knows it. A number that ids cannot carry is refused.
    pub(crate) fn register_as(
        &self,
        project: ProjectId,
        source: &ProjectSource,
    ) -> StorageResult<()> {
        if !is_project_number(project) {
            return Err(StorageError::OutOfRange);
        }
        let columns = SourceColumns::of(source);
        self.conn().execute(
            PROJECT_INSERT_AS,
            params![
                column_int(project.get())?,
                columns.kind,
                columns.location,
                columns.branch
            ],
        )?;
        Ok(())
    }

    /// Every registered project, in the order of registration.
    pub(crate) fn entries(&self) -> StorageResult<Vec<Entry>> {
        let conn = self.conn();
        let mut statement = conn.prepare_cached(PROJECT_NUMBERS)?;
        let rows =
            statement.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
        let mut all = Vec::new();
        for row in rows {
            let (number, removing) = row?;
            all.push(entry(number, removing)?);
        }
        Ok(all)
    }

    /// Whether the removal of `project` has begun; `None` for a project that is not registered.
    pub(crate) fn removing(&self, project: ProjectId) -> StorageResult<Option<bool>> {
        let mark: Option<i64> = self
            .conn()
            .query_row(
                PROJECT_REMOVING,
                params![column_int(project.get())?],
                |row| row.get(0),
            )
            .optional()?;
        Ok(mark.map(|mark| mark != 0))
    }

    /// The source the catalog holds for `project`, without a credential (the catalog keeps none);
    /// it is the index copy, the project file holds the one that counts (ADR 0095).
    pub(crate) fn source_of(&self, project: ProjectId) -> StorageResult<ProjectSource> {
        source_in(&self.conn(), project)
    }

    /// Marks `project` as being removed.
    pub(crate) fn mark_removing(&self, project: ProjectId) -> StorageResult<()> {
        self.conn()
            .execute(PROJECT_MARK_REMOVING, params![column_int(project.get())?])?;
        Ok(())
    }

    /// Gives `project` another source.
    pub(crate) fn set_source(
        &self,
        project: ProjectId,
        source: &ProjectSource,
    ) -> StorageResult<()> {
        let columns = SourceColumns::of(source);
        self.conn().execute(
            PROJECT_SET_SOURCE,
            params![
                columns.kind,
                columns.location,
                columns.branch,
                column_int(project.get())?
            ],
        )?;
        Ok(())
    }

    /// Removes the row of `project`.
    pub(crate) fn delete(&self, project: ProjectId) -> StorageResult<()> {
        let number = column_int(project.get())?;
        let conn = self.conn();
        // The sub projects of a main project stand alone when it goes (ADR 0256); removing them
        // too is a call of its own. Both statements are one step.
        let tx = rusqlite::Transaction::new_unchecked(&conn, TransactionBehavior::Immediate)?;
        tx.execute(PROJECT_DETACH_CHILDREN, params![number, SOURCE_GIT])?;
        tx.execute(PROJECT_DELETE, params![number])?;
        tx.commit()?;
        drop(conn);
        self.job_forget(project)?;
        self.instruction_forget(project)
    }

    /// The number of projects that use the clone of a Git source and are not being removed.
    pub(crate) fn clone_users(&self, source: &ProjectSource) -> StorageResult<usize> {
        let columns = SourceColumns::of(source);
        let count: i64 = self.conn().query_row(
            PROJECT_COUNT_CLONE_USERS,
            params![columns.kind, columns.location, columns.branch],
            |row| row.get(0),
        )?;
        Ok(usize::try_from(count).unwrap_or(usize::MAX))
    }

    /// The folders of the sub projects that use the clone of a Git source and are not being
    /// removed, in the order of registration.
    pub(crate) fn clone_paths(&self, source: &ProjectSource) -> StorageResult<Vec<String>> {
        let columns = SourceColumns::of(source);
        let conn = self.conn();
        let mut statement = conn.prepare_cached(PROJECT_CLONE_PATHS)?;
        let rows = statement.query_map(
            params![columns.kind, columns.location, columns.branch],
            |row| row.get::<_, String>(0),
        )?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The highest project number ever handed out; the counter survives the removal of rows.
    pub(crate) fn highest_number_ever(&self) -> StorageResult<u64> {
        let seq: Option<i64> = self
            .conn()
            .query_row(HIGHEST_NUMBER_EVER, [], |row| row.get(0))
            .optional()?;
        seq.map_or(Ok(0), id_from)
    }

    /// Whether the catalog passes the quick check of `SQLite`.
    pub(crate) fn intact(&self) -> bool {
        self.conn()
            .query_row(QUICK_CHECK, [], |row| row.get::<_, String>(0))
            .is_ok_and(|answer| answer == CHECK_OK)
    }
}

/// The source the catalog holds for `project`, read on `conn` (also inside a transaction).
pub(super) fn source_in(conn: &Connection, project: ProjectId) -> StorageResult<ProjectSource> {
    let (kind, location, branch): (String, String, String) = conn
        .query_row(PROJECT_SOURCE, params![column_int(project.get())?], |row| {
            let cols = Cols::new(row);
            Ok((cols.take()?, cols.take()?, cols.take()?))
        })
        .optional()?
        .ok_or(StorageError::ProjectNotFound)?;
    SourceColumns::source(&kind, location, branch, NO_CREDENTIAL.to_owned())
}

fn entry(number: i64, removing: i64) -> StorageResult<Entry> {
    Ok(Entry {
        project: ProjectId::new(id_from(number)?),
        removing: removing != 0,
    })
}

/// A name for this installation: the time of its first start and the process that made it. It
/// tells installations apart; it is not a secret.
fn new_installation_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("{nanos:x}{INSTALLATION_SEPARATOR}{:x}", std::process::id())
}

/// A catalog from before ADR 0256 has no columns for the main project and the sub path.
fn add_missing_placement_columns(conn: &Connection) -> StorageResult<()> {
    for (column, statement) in [
        (PROJECT_COLUMN_PARENT, PROJECT_ADD_PARENT),
        (PROJECT_COLUMN_SUB_PATH, PROJECT_ADD_SUB_PATH),
    ] {
        add_column_if_missing(conn, (PROJECTS_TABLE, column), statement)?;
    }
    Ok(())
}

/// A catalog of the first version of the register has no column `cancel_requested`, and one from
/// before ADR 0239 has no flags in the table `mcp_calls`: they are added.
fn add_missing_job_columns(conn: &Connection) -> StorageResult<()> {
    let has: bool = conn.query_row(JOB_HAS_CANCEL_COLUMN, params![JOB_CANCEL_COLUMN], |row| {
        row.get(0)
    })?;
    if !has {
        add_cancel_column(conn)?;
    }
    for (column, statement) in [
        (MCP_COLUMN_PRELIMINARY, MCP_ADD_PRELIMINARY),
        (MCP_COLUMN_STALE, MCP_ADD_STALE),
        (MCP_COLUMN_RESPONSE, MCP_ADD_RESPONSE),
        (MCP_COLUMN_RESPONSE_CUT, MCP_ADD_RESPONSE_CUT),
        (MCP_COLUMN_REASON, MCP_ADD_REASON),
    ] {
        add_column_if_missing(conn, (MCP_CALLS_TABLE, column), statement)?;
    }
    Ok(())
}

/// Adds `column` of `table` with `statement` unless it is there. Two programs may open the same
/// old catalog at once; the one that comes second finds the column added.
fn add_column_if_missing(
    conn: &Connection,
    (table, column): (&str, &str),
    statement: &str,
) -> StorageResult<()> {
    let has = |conn: &Connection| -> StorageResult<bool> {
        Ok(conn.query_row(TABLE_HAS_COLUMN, params![table, column], |row| row.get(0))?)
    };
    if has(conn)? {
        return Ok(());
    }
    match conn.execute(statement, []) {
        Ok(_) => Ok(()),
        Err(error) => {
            if has(conn)? {
                Ok(())
            } else {
                Err(error.into())
            }
        }
    }
}

/// Adds the column. Two programs may open the same old catalog at once; the one that comes second
/// finds the column added and has nothing left to do.
pub(super) fn add_cancel_column(conn: &Connection) -> StorageResult<()> {
    match conn.execute(JOB_ADD_CANCEL_COLUMN, []) {
        Ok(_) => Ok(()),
        Err(error) => {
            let has: bool =
                conn.query_row(JOB_HAS_CANCEL_COLUMN, params![JOB_CANCEL_COLUMN], |row| {
                    row.get(0)
                })?;
            if has { Ok(()) } else { Err(error.into()) }
        }
    }
}
