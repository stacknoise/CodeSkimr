//! The `SQLite` connection and the unit of work.

use std::collections::HashMap;
use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::Duration;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::Compaction;
use codeskimr_domain::SnapshotId;
use rusqlite::{Connection, ErrorCode, OpenFlags, Transaction, TransactionBehavior};

use crate::consts::{
    BUSY_TIMEOUT_MS, CACHE_SIZE_KIB, COMPACT_SPACE_FACTOR, COMPACT_SPACE_RESERVE, FIRST_ID,
    ID_STEP, IDLE_READERS, JOURNAL_MODE_WAL, KEPT_BUILDS, LOG_READ_CONNECTION_UNAVAILABLE,
    PRAGMA_CACHE_SIZE, PRAGMA_FOREIGN_KEYS, PRAGMA_FREELIST_COUNT, PRAGMA_JOURNAL_MODE,
    PRAGMA_JOURNAL_SIZE_LIMIT, PRAGMA_MAX_PAGE_COUNT, PRAGMA_ON, PRAGMA_PAGE_COUNT,
    PRAGMA_PAGE_SIZE, PRAGMA_SECURE_DELETE, PRAGMA_SYNCHRONOUS, PRAGMA_TEMP_STORE,
    PRAGMA_WAL_CHECKPOINT, RECENT_SCANS_DEFAULT, SYNCHRONOUS_NORMAL, TEMP_STORE_MEMORY, VACUUM,
    WAL_CHECKPOINT_TRUNCATE, WAL_SIZE_LIMIT_BYTES, WAL_SWITCH_ATTEMPTS, WAL_SWITCH_PAUSE_MS,
    WAL_TRUNCATE_WAIT_MS,
};
use crate::error::{StorageError, StorageResult};
use crate::sql;
use crate::{codec, migrate};

/// Connection settings that the product leaves at their defaults. Tests and tools change them, for
/// example to reach the lock-conflict and disk-full errors quickly.
#[derive(Debug, Clone, Copy)]
pub struct StoreOptions {
    /// How long a statement waits for a lock held by another connection before it fails.
    pub busy_timeout: Duration,
    /// How many pages the file may grow by after the migrations; `None` means no limit.
    pub growth_limit_pages: Option<NonZeroU32>,
    /// How many of the newest scans a project keeps in its log unless it chose its own number
    /// (`scans.recent_count`, ADR 0155).
    pub recent_scans: NonZeroU32,
}

impl Default for StoreOptions {
    fn default() -> Self {
        Self {
            busy_timeout: Duration::from_millis(BUSY_TIMEOUT_MS),
            growth_limit_pages: None,
            recent_scans: NonZeroU32::new(RECENT_SCANS_DEFAULT).unwrap_or(NonZeroU32::MIN),
        }
    }
}

/// Caps the file at its current size plus `pages`; a write beyond that fails like a full disk.
fn limit_growth(conn: &Connection, pages: NonZeroU32) -> rusqlite::Result<()> {
    let used: u32 = conn.pragma_query_value(None, PRAGMA_PAGE_COUNT, |row| row.get(0))?;
    conn.pragma_update(
        None,
        PRAGMA_MAX_PAGE_COUNT,
        used.saturating_add(pages.get()),
    )
}

/// The `SQLite` database of one workspace. It implements the storage ports and offers the queries
/// on the read models. Share it behind an `Arc`. There is one writer at a time; a read does not wait for it, it sees
/// the state before the write (only the reads a write is built on wait, see
/// `ProjectDb::read_latest`).
#[derive(Debug)]
pub struct ProjectDb {
    conn: Mutex<Connection>,
    /// The database file, so that a long read can use a connection of its own and leave `conn`
    /// to the queries of the screens; `None` for an in-memory database.
    file: Option<PathBuf>,
    /// How long a connection waits for a lock of the file before it reports "busy".
    busy_timeout: Duration,
    retention: NonZeroU32,
    recent_scans: NonZeroU32,
    /// The namespace graphs of the snapshots that were asked about last (small).
    pub(crate) graphs: Kept<codeskimr_domain::NamespaceGraph>,
    /// The same with the dependencies that only probable references show (issue #1844).
    pub(crate) possible_graphs: Kept<codeskimr_domain::NamespaceGraph>,
    /// The owning type of every symbol of the snapshots that were asked about last, for the type
    /// focus: built from all symbols once, so a click only reads the references of one type.
    pub(crate) owners: Kept<Arc<codeskimr_domain::TypeOwners>>,
    /// The numbers of the statistics that were counted for an answer while a write of another
    /// process blocked storing them (issue 936), with the test folders they were counted for. Kept
    /// only as long as that lock lasts: dropped when the numbers can be stored, when this store
    /// writes, and when another connection has committed (the `data_version` changes).
    pub(crate) counted: Kept<(String, Arc<crate::counted_statistics::Counted>)>,
    /// One lock per snapshot and kind of build: a second caller for the same build waits for the
    /// first and finds its result; callers for other snapshots do not wait.
    pub(crate) builds: Mutex<HashMap<(i64, Build), BuildGate>>,
    /// The references read by the last walks of usages and impact, so that the reads of one
    /// question to the screen (the walk, the direct usages, the impact) read them once. A walk
    /// is served from one of these if it asks for the same symbol and direction, no more steps
    /// and no tests that the kept one left out.
    pub(crate) walks: Mutex<Vec<KeptWalk>>,
    /// Counts the writes of this store that may have changed references, so that a build that
    /// was running during one does not keep what it read before it.
    pub(crate) writes: AtomicU64,
    /// Whether a write holds the shared connection right now.
    writing: AtomicBool,
    /// Read-only connections that are not in use, kept so that a read apart does not open the
    /// file every time; at most `IDLE_READERS`.
    readers: Mutex<Vec<Connection>>,
}

/// Marks the time in which a write holds the shared connection; the mark is taken off when the
/// write ends, however it ends.
struct Writing<'store>(&'store AtomicBool);

impl<'store> Writing<'store> {
    fn begin(mark: &'store AtomicBool) -> Self {
        mark.store(true, Ordering::SeqCst);
        Self(mark)
    }
}

impl Drop for Writing<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// Runs `work` as one read transaction on `conn`.
fn in_read_transaction<T>(
    conn: &Connection,
    work: impl FnOnce(&Connection) -> StorageResult<T>,
) -> StorageResult<T> {
    let tx = conn.unchecked_transaction()?;
    let value = work(&tx)?;
    tx.commit()?;
    Ok(value)
}

/// The lock of one build.
pub(crate) type BuildGate = Arc<Mutex<()>>;

/// What a build gate guards: the namespace graph of a snapshot or the facts of its symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Build {
    /// The namespace graph.
    Graph,
    /// The namespace graph with the dependencies that only probable references show.
    PossibleGraph,
    /// The owning types of the symbols.
    Owners,
    /// The numbers of the statistics.
    Facts,
}

/// What [`ProjectDb`] keeps of a walk: the snapshot, the `data_version` it was read at, the
/// question it was read for, and the references it touched.
pub(crate) type KeptWalk = (
    SnapshotId,
    i64,
    codeskimr_domain::UsageQuery,
    Arc<codeskimr_domain::ReverseIndex>,
);

/// What [`ProjectDb`] keeps of a build that costs a pass over a snapshot: for the snapshots that
/// were asked about last, newest first, at most `KEPT_BUILDS`, the value and the `data_version` it
/// was built at. A value is kept only while no other connection has committed since: the level 2
/// import of a scan from the browser or of `codeskimr scan` replaces the references of a snapshot
/// through its own store. The lock is held for a look into the list, never during a build.
#[derive(Debug)]
pub(crate) struct Kept<T>(Mutex<Vec<(SnapshotId, i64, T)>>);

impl<T: Clone> Kept<T> {
    fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    /// The kept value of `snapshot` if it was built at `version`.
    pub(crate) fn get(&self, snapshot: SnapshotId, version: i64) -> Option<T> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.iter()
            .find(|(id, built_at, _)| *id == snapshot && *built_at == version)
            .map(|(.., value)| value.clone())
    }

    /// Keeps `value` for `snapshot` as the newest, instead of an older one of it, if `current`
    /// still holds: it is asked under the lock, so a write that came in since the build began
    /// (and cleared the list) is not undone.
    pub(crate) fn put(
        &self,
        (snapshot, version): (SnapshotId, i64),
        value: &T,
        current: impl FnOnce() -> bool,
    ) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if !current() {
            return;
        }
        kept.retain(|(id, ..)| *id != snapshot);
        kept.insert(0, (snapshot, version, value.clone()));
        kept.truncate(KEPT_BUILDS);
    }

    pub(crate) fn clear(&self) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}

impl ProjectDb {
    /// Opens the database file, creating it and its folder if needed, and applies the migrations.
    /// `retention` is the number of snapshots kept per project; the application passes the largest
    /// number, because only the user deletes snapshots (ADR 0272).
    ///
    /// # Errors
    /// `STO-301` if a migration fails, `STO-501` if the disk is full, otherwise `STO-601`.
    pub fn open(path: &Path, retention: NonZeroU32) -> Result<Self, CodedError> {
        Self::open_with(path, retention, StoreOptions::default())
    }

    /// Like [`ProjectDb::open`], with other connection settings than the defaults.
    ///
    /// # Errors
    /// `STO-301` if a migration fails, `STO-501` if the disk is full, otherwise `STO-601`.
    pub fn open_with(
        path: &Path,
        retention: NonZeroU32,
        options: StoreOptions,
    ) -> Result<Self, CodedError> {
        Self::open_checked(path, retention, options).map_err(CodedError::from)
    }

    /// Opens a private in-memory database, for tests and short-lived tools.
    ///
    /// # Errors
    /// `STO-301` if a migration fails, otherwise `STO-601`.
    pub fn open_in_memory(retention: NonZeroU32) -> Result<Self, CodedError> {
        Connection::open_in_memory()
            .map_err(Into::into)
            .and_then(|conn| Self::prepared(conn, None, retention, StoreOptions::default()))
            .map_err(CodedError::from)
    }

    pub(crate) fn open_checked(
        path: &Path,
        retention: NonZeroU32,
        options: StoreOptions,
    ) -> StorageResult<Self> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        Self::prepared(
            Connection::open(path)?,
            Some(path.to_path_buf()),
            retention,
            options,
        )
    }

    pub(crate) fn prepared(
        mut conn: Connection,
        file: Option<PathBuf>,
        retention: NonZeroU32,
        options: StoreOptions,
    ) -> StorageResult<Self> {
        conn.busy_timeout(options.busy_timeout)?;
        conn.pragma_update(None, PRAGMA_FOREIGN_KEYS, PRAGMA_ON)?;
        enable_wal(&conn)?;
        conn.pragma_update(None, PRAGMA_JOURNAL_SIZE_LIMIT, WAL_SIZE_LIMIT_BYTES)?;
        conn.pragma_update(None, PRAGMA_SYNCHRONOUS, SYNCHRONOUS_NORMAL)?;
        conn.pragma_update(None, PRAGMA_CACHE_SIZE, CACHE_SIZE_KIB)?;
        // No `temp_store = MEMORY` here: the sort of an index build over millions of rows is twice as
        // fast in temporary files than in memory (see `with_sort_cache` in snapshots.rs).
        migrate::apply(&mut conn)?;
        if let Some(pages) = options.growth_limit_pages {
            limit_growth(&conn, pages)?;
        }
        Ok(Self {
            conn: Mutex::new(conn),
            file,
            busy_timeout: options.busy_timeout,
            retention,
            recent_scans: options.recent_scans,
            graphs: Kept::new(),
            possible_graphs: Kept::new(),
            owners: Kept::new(),
            counted: Kept::new(),
            builds: Mutex::new(HashMap::new()),
            walks: Mutex::new(Vec::new()),
            writes: AtomicU64::new(0),
            writing: AtomicBool::new(false),
            readers: Mutex::new(Vec::new()),
        })
    }

    /// The lock that serialises one kind of build for one snapshot.
    pub(crate) fn build_gate(&self, snapshot: i64, what: Build) -> BuildGate {
        let mut gates = self.builds.lock().unwrap_or_else(PoisonError::into_inner);
        // A gate nobody holds is dropped, so the map does not grow with every snapshot.
        gates.retain(|_, gate| Arc::strong_count(gate) > 1);
        Arc::clone(gates.entry((snapshot, what)).or_default())
    }

    /// The number of writes so far; a build compares it before and after it reads.
    pub(crate) fn write_count(&self) -> u64 {
        self.writes.load(Ordering::SeqCst)
    }

    /// Whether no write came in since `written` was read.
    pub(crate) fn unwritten_since(&self, written: u64) -> bool {
        written == self.write_count()
    }

    /// Drops what was built from the references: a write of this store (a scan, or the import of
    /// level 2) may change the references of a snapshot. The write calls this before it commits,
    /// while it still holds the shared connection, so no caller is handed the state before the
    /// write once it is through. The count goes up first: a build takes the count before it asks
    /// for the version (see `version_if_free`), so one that began before this call does not keep
    /// what it read, and one that begins after it finds the connection taken and keeps nothing.
    pub(crate) fn forget_builds(&self) {
        self.writes.fetch_add(1, Ordering::SeqCst);
        self.graphs.clear();
        self.possible_graphs.clear();
        self.counted.clear();
        self.owners.clear();
        self.walks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    /// The number of snapshots kept per project.
    pub(crate) const fn retention(&self) -> NonZeroU32 {
        self.retention
    }

    /// The number of last scans a project keeps in its log unless it chose its own.
    pub(crate) const fn recent_scans(&self) -> NonZeroU32 {
        self.recent_scans
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs a read. It never waits for a write: while the shared connection is taken (a scan
    /// stores its snapshot through it for as long as that takes) the read runs on a read-only
    /// connection of its own and sees the state before that write. A read whose answer the next
    /// write is built on must not do that; it uses [`Self::read_latest`].
    pub(crate) fn read<T>(
        &self,
        work: impl FnOnce(&Connection) -> StorageResult<T>,
    ) -> StorageResult<T> {
        match self.conn.try_lock() {
            Ok(conn) => work(&conn),
            Err(TryLockError::Poisoned(conn)) => work(&conn.into_inner()),
            Err(TryLockError::WouldBlock) => self.read_apart(work),
        }
    }

    /// Runs `work` on the shared connection without a transaction, after the write that holds it:
    /// for the reads that a write is built on (the next free id, the files of the last scan) and
    /// for what only that connection knows (its `data_version`).
    pub(crate) fn read_latest<T>(
        &self,
        work: impl FnOnce(&Connection) -> StorageResult<T>,
    ) -> StorageResult<T> {
        work(&self.connection())
    }

    /// What `work` reads on the shared connection, or `None` while a write holds it: for what
    /// only that connection knows and what is not worth waiting for a write. A short read that
    /// holds the connection is waited for.
    pub(crate) fn unless_writing<T>(
        &self,
        work: impl FnOnce(&Connection) -> StorageResult<T>,
    ) -> StorageResult<Option<T>> {
        match self.conn.try_lock() {
            Ok(conn) => work(&conn).map(Some),
            Err(TryLockError::Poisoned(conn)) => work(&conn.into_inner()).map(Some),
            Err(TryLockError::WouldBlock) if self.writing.load(Ordering::SeqCst) => Ok(None),
            Err(TryLockError::WouldBlock) => work(&self.connection()).map(Some),
        }
    }

    /// Runs a long read on a read-only connection of its own, so that the other queries and the
    /// writers are not held up by it (the write-ahead log lets readers run side by side). The
    /// whole read is one read transaction, so it sees one consistent state even if a writer
    /// commits meanwhile. While it runs, the log cannot be checkpointed past its start, so the
    /// log file may grow until it ends. Without a file (in-memory database) it runs on the shared
    /// connection; so it does if the extra connection cannot be opened, which is logged.
    pub(crate) fn read_apart<T>(
        &self,
        work: impl FnOnce(&Connection) -> StorageResult<T>,
    ) -> StorageResult<T> {
        let Some(file) = self.file.as_deref() else {
            return self.read_latest(work);
        };
        let idle = self
            .readers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop();
        let opened = idle.map_or_else(|| self.open_reader(file), Ok);
        match opened {
            Ok(conn) => {
                let value = in_read_transaction(&conn, work)?;
                self.keep_reader(conn);
                Ok(value)
            }
            Err(cause) => {
                tracing::warn!(event = LOG_READ_CONNECTION_UNAVAILABLE, %cause);
                self.read_latest(work)
            }
        }
    }

    /// Opens a read-only connection that waits for a lock of the file as long as the shared one
    /// and has its cache settings.
    fn open_reader(&self, file: &Path) -> rusqlite::Result<Connection> {
        let conn = Connection::open_with_flags(
            file,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        conn.busy_timeout(self.busy_timeout)?;
        conn.pragma_update(None, PRAGMA_CACHE_SIZE, CACHE_SIZE_KIB)?;
        conn.pragma_update(None, PRAGMA_TEMP_STORE, TEMP_STORE_MEMORY)?;
        Ok(conn)
    }

    /// Keeps a read-only connection for the next read apart, unless enough are kept already. A
    /// connection whose read failed is not kept.
    fn keep_reader(&self, conn: Connection) {
        let mut idle = self.readers.lock().unwrap_or_else(PoisonError::into_inner);
        if idle.len() < IDLE_READERS {
            idle.push(conn);
        }
    }

    /// Runs `work` in one write transaction: committed if it succeeds, rolled back otherwise.
    pub(crate) fn write<T>(
        &self,
        work: impl FnOnce(&Transaction<'_>) -> StorageResult<T>,
    ) -> StorageResult<T> {
        let mut conn = self.connection();
        let _writing = Writing::begin(&self.writing);
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let value = work(&tx)?;
        tx.commit()?;
        Ok(value)
    }

    /// Like [`Self::write`], for work that deletes or replaces text that must not stay in the file:
    /// deleted content is overwritten with zeros while the work runs, and after the commit the
    /// write-ahead log is moved into the file and cut, so no copy of the text stays in the log. A
    /// reader that still holds the log keeps part of it; the next call gets it.
    ///
    /// # Errors
    /// The failure of the work, or `STO-601` if the pragma or the checkpoint fails.
    pub(crate) fn write_erasing<T>(
        &self,
        work: impl FnOnce(&Transaction<'_>) -> StorageResult<T>,
    ) -> StorageResult<T> {
        let value = self.write(|tx| {
            tx.pragma_update(None, PRAGMA_SECURE_DELETE, true)?;
            let done = work(tx);
            let reset = tx.pragma_update(None, PRAGMA_SECURE_DELETE, false);
            let value = done?;
            reset?;
            Ok(value)
        })?;
        self.truncate_log()?;
        Ok(value)
    }

    /// Moves what is left of the write-ahead log into the file and cuts the log file to nothing, so
    /// a file that a large scan wrote through does not keep the size of that write (ADR 0133). A
    /// reader that still holds the log keeps part of it; that is no error, the next call gets it.
    ///
    /// # Errors
    /// `STO-601` if the checkpoint fails for another reason than a busy file.
    pub(crate) fn truncate_log(&self) -> StorageResult<()> {
        let conn = self.connection();
        conn.busy_timeout(Duration::from_millis(WAL_TRUNCATE_WAIT_MS))?;
        let cut = conn.pragma_update(None, PRAGMA_WAL_CHECKPOINT, WAL_CHECKPOINT_TRUNCATE);
        conn.busy_timeout(self.busy_timeout)?;
        Ok(cut?)
    }

    /// The database file; `None` for an in-memory database.
    pub(crate) fn file_path(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    /// Writes the file anew without its free pages (`VACUUM`, ADR 0133). `available` is the free
    /// disk space; the file is not touched if it is less than twice the used bytes plus a
    /// reserve. A scan that writes, or a reader that blocks the rewrite, makes it fail as busy
    /// (`STO-302`).
    ///
    /// # Errors
    /// `STO-502` for too little space, `STO-302` for a file in use, otherwise `STO-601`.
    pub(crate) fn compact_file(&self, available: u64) -> StorageResult<Compaction> {
        let conn = match self.conn.try_lock() {
            Ok(conn) => conn,
            Err(TryLockError::Poisoned(conn)) => conn.into_inner(),
            Err(TryLockError::WouldBlock) => return Err(busy()),
        };
        let size = |pragma: &str| -> StorageResult<u64> {
            let value: i64 = conn.pragma_query_value(None, pragma, |row| row.get(0))?;
            Ok(u64::try_from(value).unwrap_or(0))
        };
        let page_bytes = size(PRAGMA_PAGE_SIZE)?;
        let pages = size(PRAGMA_PAGE_COUNT)?;
        let free = size(PRAGMA_FREELIST_COUNT)?;
        let used = pages.saturating_sub(free).saturating_mul(page_bytes);
        let needed = used
            .saturating_mul(COMPACT_SPACE_FACTOR)
            .saturating_add(COMPACT_SPACE_RESERVE);
        if available < needed {
            return Err(StorageError::NotEnoughSpaceToCompact);
        }
        conn.execute_batch(VACUUM)?;
        conn.pragma_update(None, PRAGMA_WAL_CHECKPOINT, WAL_CHECKPOINT_TRUNCATE)?;
        self.forget_builds();
        Ok(Compaction {
            before_bytes: pages.saturating_mul(page_bytes),
            after_bytes: size(PRAGMA_PAGE_COUNT)?.saturating_mul(page_bytes),
        })
    }

    /// The first id that is higher than every stored id, to start an `IdSequence` with.
    ///
    /// # Errors
    /// `STO-601` if the database cannot be read.
    pub fn next_free_id(&self) -> Result<u64, CodedError> {
        self.read_latest(|conn| {
            let highest: Option<i64> = conn.query_row(sql::MAX_ID, [], |row| row.get(0))?;
            highest.map_or(Ok(FIRST_ID), |id| {
                Ok(codec::id_from(id)?.saturating_add(ID_STEP))
            })
        })
        .map_err(CodedError::from)
    }

    /// The first free id of the rows of a file (files, symbols, references) and the first free
    /// snapshot id (ADR 0095).
    ///
    /// # Errors
    /// `STO-601` if the database cannot be read.
    pub fn next_free_ids(&self) -> Result<(u64, u64), CodedError> {
        self.read_latest(|conn| {
            let next = |query: &str| -> StorageResult<u64> {
                let highest: Option<i64> = conn.query_row(query, [], |row| row.get(0))?;
                highest.map_or(Ok(FIRST_ID), |id| {
                    Ok(codec::id_from(id)?.saturating_add(ID_STEP))
                })
            };
            Ok((next(sql::MAX_ROW_ID)?, next(sql::MAX_SNAPSHOT_ID)?))
        })
        .map_err(CodedError::from)
    }
}

/// The failure of a file that another connection holds.
fn busy() -> StorageError {
    StorageError::Sqlite(rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
        None,
    ))
}

/// Switches the file to the write-ahead log. While another connection is switching or migrating
/// the same new file, `SQLite` answers "busy" at once, so the switch is tried again for a while.
fn enable_wal(conn: &Connection) -> rusqlite::Result<()> {
    let mut attempt = 1;
    loop {
        match conn.pragma_update(None, PRAGMA_JOURNAL_MODE, JOURNAL_MODE_WAL) {
            Err(rusqlite::Error::SqliteFailure(failure, _))
                if matches!(
                    failure.code,
                    ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked
                ) && attempt < WAL_SWITCH_ATTEMPTS =>
            {
                attempt += 1;
                std::thread::sleep(Duration::from_millis(WAL_SWITCH_PAUSE_MS));
            }
            other => return other,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::ProjectDb;
    use crate::sql;

    fn file_store(name: &str) -> (ProjectDb, std::path::PathBuf) {
        let folder =
            std::env::temp_dir().join(format!("codeskimr-apart-{}-{name}", std::process::id()));
        let path = folder.join("workspace.db");
        let store = ProjectDb::open(&path, NonZeroU32::new(3).unwrap()).unwrap();
        (store, folder)
    }

    #[test]
    fn a_read_apart_does_not_hold_up_a_write_on_the_shared_connection() {
        let (store, folder) = file_store("write");
        let written = store
            .read_apart(|_| store.write(|tx| Ok(tx.execute("CREATE TABLE probe (x)", [])?)))
            .unwrap();
        assert_eq!(written, 0);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_read_apart_sees_one_state_although_a_writer_commits_meanwhile() {
        let (store, folder) = file_store("state");
        store
            .write(|tx| {
                Ok(tx.execute_batch("CREATE TABLE probe (x); INSERT INTO probe VALUES (1);")?)
            })
            .unwrap();
        let (before, after) = store
            .read_apart(|conn| {
                let count = |c: &rusqlite::Connection| -> i64 {
                    c.query_row("SELECT COUNT(*) FROM probe", [], |row| row.get(0))
                        .unwrap()
                };
                let before = count(conn);
                store.write(|tx| Ok(tx.execute("INSERT INTO probe VALUES (2)", [])?))?;
                Ok((before, count(conn)))
            })
            .unwrap();
        assert_eq!((before, after), (1, 1));
        assert_eq!(
            store
                .read(
                    |c| Ok(c.query_row("SELECT COUNT(*) FROM probe", [], |r| r.get::<_, i64>(0))?)
                )
                .unwrap(),
            2
        );
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_write_ahead_log_is_cut_back_after_a_large_write() {
        let (store, folder) = file_store("log");
        store
            .write(|tx| {
                tx.execute_batch("CREATE TABLE probe (x BLOB)")?;
                for _ in 0..200 {
                    tx.execute("INSERT INTO probe VALUES (zeroblob(65536))", [])?;
                }
                Ok(())
            })
            .unwrap();
        let log = folder.join("workspace.db-wal");
        assert!(std::fs::metadata(&log).unwrap().len() > 1_000_000);
        store.truncate_log().unwrap();
        assert_eq!(std::fs::metadata(&log).unwrap().len(), 0);
        let limit: i64 = store
            .read(|c| Ok(c.query_row("PRAGMA journal_size_limit", [], |r| r.get(0))?))
            .unwrap();
        assert_eq!(limit, crate::consts::WAL_SIZE_LIMIT_BYTES);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn compacting_returns_the_free_pages_and_refuses_without_room() {
        let (store, folder) = file_store("compact");
        store
            .write(|tx| {
                tx.execute_batch("CREATE TABLE probe (x BLOB)")?;
                for _ in 0..200 {
                    tx.execute("INSERT INTO probe VALUES (zeroblob(65536))", [])?;
                }
                tx.execute("DELETE FROM probe", [])?;
                Ok(())
            })
            .unwrap();
        let refused = store.compact_file(0).unwrap_err();
        assert_eq!(codeskimr_codes::Coded::code(&refused).id(), "STO-502");
        let done = store.compact_file(u64::MAX).unwrap();
        assert!(done.before_bytes > 10_000_000, "{done:?}");
        assert!(done.after_bytes < done.before_bytes / 10, "{done:?}");
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// The statements that read the references of one snapshot.
    const OF_ONE_SNAPSHOT: [&str; 6] = [
        sql::REFERENCE_TALLY_ROWS,
        sql::REFERENCE_ENDS_CERTAIN,
        sql::REFERENCE_TARGETS,
        sql::REFERENCES_OF_SNAPSHOT,
        sql::VERIFIED_REFERENCE_FILES,
        sql::REFERENCE_PAIRS,
    ];

    fn plan(store: &ProjectDb, statement: &str) -> String {
        store
            .read(|conn| {
                let mut explained = conn.prepare(&format!("EXPLAIN QUERY PLAN {statement}"))?;
                let filled = vec![rusqlite::types::Null; explained.parameter_count()];
                let steps = explained
                    .query_map(rusqlite::params_from_iter(filled), |row| {
                        row.get::<_, String>(3)
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(steps.join("\n"))
            })
            .unwrap()
    }

    /// The references of every project share one table. A statement that walks the whole table
    /// makes a small project wait for the references of the largest one in the database.
    #[test]
    fn the_references_of_a_snapshot_are_read_through_its_files_not_the_whole_table() {
        let store = ProjectDb::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
        for statement in OF_ONE_SNAPSHOT {
            let narrowed = format!("{statement}{}", sql::IN_FILES_OF_SNAPSHOT);
            let plan = plan(&store, &narrowed);
            assert!(
                !plan.contains("SCAN symbol_references"),
                "{statement}\n{plan}"
            );
        }
    }

    /// The symbols of every project share one table and its index on the kind. A statement that
    /// goes through that index, or walks the table, makes a small project read the symbols of the
    /// largest one.
    #[test]
    fn the_symbols_of_a_snapshot_are_read_through_its_files_or_their_parent() {
        let store = ProjectDb::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
        let of_one_snapshot = [
            sql::OUTLINE_OF_KINDS,
            sql::ANNOTATION_TARGET_EXISTS,
            sql::ANNOTATION_LOSE_TARGET,
            sql::ANNOTATION_FIND_TARGET,
            sql::STATE_CHILD_HASHES,
        ];
        for statement in of_one_snapshot {
            let plan = plan(&store, statement);
            let whole_table = ["symbols_by_kind", "SCAN s", "SCAN c", "SCAN m"];
            assert!(
                !whole_table.iter().any(|step| plan.contains(step)),
                "{statement}\n{plan}"
            );
        }
    }

    /// The member count of every node of the outline goes through the index on the parent. Through
    /// the view `symbols` it walked the files of the snapshot for each node: 86 seconds for the
    /// 7,651 nodes of a large project, against 0.03 seconds through the index.
    #[test]
    fn the_members_of_the_outline_are_counted_through_the_index_on_the_parent() {
        let store = ProjectDb::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
        let plan = plan(&store, sql::OUTLINE_OF_KINDS);
        assert!(plan.contains("symbols_by_parent"), "{plan}");
    }

    /// The first symbol inside each module (the start of the names inside it) is read through the
    /// index on the parent as well, in the rows of the whole table: a module holds no member that
    /// `member_links` moved to a type. Through the view `symbols` it walked the files of the
    /// snapshot for each module, which are as many as the files of a Rust or TypeScript project.
    #[test]
    fn the_names_inside_a_module_are_read_through_the_index_on_the_parent() {
        let store = ProjectDb::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
        let plan = plan(&store, sql::OUTLINE_OF_KINDS);
        // The one pass through the files is the outer query that lists the symbols of the snapshot.
        let by_file = plan.matches("symbols_by_file").count();
        assert_eq!(by_file, 1, "{plan}");
    }

    fn probe_count(conn: &rusqlite::Connection) -> crate::error::StorageResult<i64> {
        Ok(conn.query_row("SELECT COUNT(*) FROM probe", [], |row| row.get(0))?)
    }

    #[test]
    fn a_kept_reader_sees_what_was_written_after_its_last_read() {
        let (store, folder) = file_store("reuse");
        store
            .write(|tx| Ok(tx.execute_batch("CREATE TABLE probe (x);")?))
            .unwrap();
        assert_eq!(store.read_apart(probe_count).unwrap(), 0);
        assert_eq!(store.readers.lock().unwrap().len(), 1);
        store
            .write(|tx| Ok(tx.execute("INSERT INTO probe VALUES (1)", [])?))
            .unwrap();
        assert_eq!(store.read_apart(probe_count).unwrap(), 1);
        assert_eq!(store.readers.lock().unwrap().len(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_reader_whose_read_failed_is_not_kept() {
        let (store, folder) = file_store("failed");
        assert!(store.read_apart(probe_count).is_err());
        assert_eq!(store.readers.lock().unwrap().len(), 0);
        std::fs::remove_dir_all(folder).unwrap();
    }

    fn nested(store: &ProjectDb, depth: usize) {
        if depth > 0 {
            store
                .read_apart(|_| {
                    nested(store, depth - 1);
                    Ok(())
                })
                .unwrap();
        }
    }

    #[test]
    fn only_a_few_readers_stay_open() {
        let (store, folder) = file_store("cap");
        nested(&store, super::IDLE_READERS + 2);
        assert_eq!(store.readers.lock().unwrap().len(), super::IDLE_READERS);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
