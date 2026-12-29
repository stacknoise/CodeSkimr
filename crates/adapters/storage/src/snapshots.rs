//! The `SnapshotStore` port: one snapshot written atomically, with its read models.

use std::collections::HashMap;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    Confirmation, Confirmed, CrateRoot, Level2Replacement, SnapshotData, SnapshotStore, StepTime,
    SymbolFingerprints,
};
use codeskimr_application::stage::PersistStep;
use codeskimr_domain::{
    CommitHash, ProjectId, RelativePath, ScanMode, ScanOrigin, ScanRefs, Snapshot, SnapshotId,
    SnapshotStats, SourceFile, SymbolId,
};
use std::cell::RefCell;
use std::time::{Duration, Instant};

use rusqlite::{Connection, params};

use crate::catalog::{left_out, warnings};
use crate::codec::column_int;
use crate::consts::{
    BULK_FINGERPRINTS_MIN, BULK_REFERENCES_MIN, BULK_REFERENCES_SHARE_DIVISOR,
    LARGE_LOAD_REFERENCES_MIN, LOAD_CACHE_SIZE_KIB, LOG_CACHE_NOT_RESTORED,
    LOG_COMMIT_TIME_NOT_STORED, LOG_PERSIST_STEP, LOG_WAL_NOT_TRUNCATED, PRAGMA_CACHE_SIZE,
    PRAGMA_DEFER_FOREIGN_KEYS, PRAGMA_ON, SORT_CACHE_SIZE_KIB,
};
use crate::error::{StorageError, StorageResult};
use crate::headers::{
    insert_metric, insert_reference, insert_symbol, latest_snapshot, set_totals, totals,
};
use crate::integrity;
use crate::pending;
use crate::projects::load_layers;
use crate::read_models;
use crate::similarity;
use crate::sql;
use crate::store::ProjectDb;
use crate::syntax_problems;

impl ProjectDb {
    /// Stores a level 2 replacement or extension with `apply` in one transaction and forgets the
    /// builds that read the old references.
    fn write_replacement(
        &self,
        replacement: &Level2Replacement,
        apply: fn(&Connection, &Level2Replacement) -> StorageResult<Snapshot>,
    ) -> Result<Snapshot, CodedError> {
        self.write(|tx| {
            let stored = apply(tx, replacement)?;
            self.forget_builds();
            Ok(stored)
        })
        .map_err(CodedError::from)
    }
}

impl SnapshotStore for ProjectDb {
    fn persist(&self, data: SnapshotData) -> Result<Snapshot, CodedError> {
        self.persist_with_steps(data, &|_| {})
    }

    fn persist_with_steps(
        &self,
        data: SnapshotData,
        step: &dyn Fn(PersistStep),
    ) -> Result<Snapshot, CodedError> {
        let started = Instant::now();
        let mut inside = Duration::ZERO;
        let clock = StepClock::new(step);
        let stored = self
            .write(|tx| {
                let stored = write_snapshot(tx, &data, self.retention().get(), &clock)?;
                let recent = crate::retention::recent(tx, self.recent_scans().get())?;
                crate::scan_log::trim(tx, data.snapshot.project, recent)?;
                self.forget_builds();
                inside = started.elapsed();
                clock.begin(PersistStep::Commit);
                Ok(stored)
            })
            .map_err(CodedError::from)?;
        // What the commit took (it moves the write-ahead log into the file), so a slow end of a
        // large write can be told from the steps before it.
        let elapsed_ms =
            u64::try_from(started.elapsed().saturating_sub(inside).as_millis()).unwrap_or(u64::MAX);
        tracing::info!(
            event = LOG_PERSIST_STEP,
            step = PersistStep::Commit.label(),
            elapsed_ms
        );
        // The commit is over only now, so its time is stored with the scan afterwards. The snapshot
        // is stored for good by then, so a failure here costs the time and not the scan.
        if let Err(cause) =
            self.write(|tx| crate::scan_log::record_commit(tx, stored.id, elapsed_ms))
        {
            tracing::warn!(event = LOG_COMMIT_TIME_NOT_STORED, %cause);
        }
        // A large write leaves a write-ahead log as big as itself; cut it so the file shrinks.
        if let Err(cause) = self.truncate_log() {
            tracing::warn!(event = LOG_WAL_NOT_TRUNCATED, %cause);
        }
        Ok(stored)
    }

    fn ambiguous_places_of(&self, snapshot: SnapshotId) -> Result<Option<u64>, CodedError> {
        self.read(|conn| crate::replace::ambiguous_places(conn, column_int(snapshot.get())?))
            .map(Some)
            .map_err(CodedError::from)
    }

    fn replace_level2(&self, replacement: Level2Replacement) -> Result<Snapshot, CodedError> {
        self.write_replacement(&replacement, crate::replace::replace_level2)
    }

    fn extend_level2(&self, replacement: Level2Replacement) -> Result<Snapshot, CodedError> {
        self.write_replacement(&replacement, crate::replace::extend_level2)
    }

    fn label_scan(&self, snapshot: SnapshotId, refs: &ScanRefs) -> Result<(), CodedError> {
        self.write(|tx| crate::scan_log::label(tx, snapshot, refs))
            .map_err(CodedError::from)
    }

    fn label_origin(&self, snapshot: SnapshotId, origin: ScanOrigin) -> Result<(), CodedError> {
        self.write(|tx| crate::scan_log::mark_origin(tx, snapshot, origin))
            .map_err(CodedError::from)
    }

    fn confirm(&self, scan: &Confirmation) -> Result<Option<Confirmed>, CodedError> {
        self.write(|tx| {
            let recent = crate::retention::recent(tx, self.recent_scans().get())?;
            confirm(tx, scan, (self.retention().get(), recent))
        })
        .map_err(CodedError::from)
    }

    fn next_free_ids(&self, _project: ProjectId) -> Result<(u64, u64), CodedError> {
        Self::next_free_ids(self)
    }

    fn save_crate_roots(
        &self,
        snapshot: SnapshotId,
        roots: &[CrateRoot],
    ) -> Result<(), CodedError> {
        Self::save_crate_roots(self, snapshot, roots)
    }
}

/// Marks the snapshot of `scan` as the result of a scan that found nothing changed, if it still
/// is the newest of its project, and logs the scan (ADR 0093).
fn confirm(
    conn: &Connection,
    scan: &Confirmation,
    (keep, recent): (u32, u32),
) -> StorageResult<Option<Confirmed>> {
    let Some(latest) = latest_snapshot(conn, scan.project)?.filter(|it| it.id == scan.snapshot)
    else {
        return Ok(None);
    };
    conn.execute(
        sql::SNAPSHOT_CONFIRM,
        params![
            scan.at.0,
            scan.commit.as_ref().map(CommitHash::as_str),
            scan.mode.label(),
            column_int(latest.id.get())?,
        ],
    )?;
    crate::scan_log::record_confirmed(conn, scan)?;
    crate::trend::record_confirmed(conn, scan)?;
    // A lower number of kept scans (ADR 0133) also takes effect when the scan found nothing to
    // write: the snapshots beyond it go now, not only with the next scan that changes something.
    expire(conn, column_int(scan.project.get())?, keep)?;
    crate::scan_log::trim(conn, scan.project, recent)?;
    Ok(Some(Confirmed {
        warnings: warnings(conn, latest.id)?,
        left_out: left_out(conn, latest.id)?,
        snapshot: Snapshot {
            created: scan.at,
            commit: scan.commit.clone(),
            mode: ScanMode::Incremental,
            ..latest
        },
    }))
}

pub(crate) fn write_snapshot(
    conn: &Connection,
    data: &SnapshotData,
    keep: u32,
    clock: &StepClock<'_>,
) -> StorageResult<Snapshot> {
    let header = &data.snapshot;
    let project = column_int(header.project.get())?;
    let known: i64 = conn.query_row(sql::PROJECT_EXISTS, params![project], |row| row.get(0))?;
    if known == 0 {
        return Err(StorageError::ProjectNotFound);
    }
    conn.pragma_update(None, PRAGMA_DEFER_FOREIGN_KEYS, PRAGMA_ON)?;
    let _cache = LoadCache::raise(conn, data.references.len())?;
    timed(PersistStep::Header, clock, || {
        insert_header(conn, header)?;
        mark_base(conn, header.id, data.base_kept)
    })?;
    timed(PersistStep::Facts, clock, || {
        insert_facts(conn, data, clock)
    })?;
    timed(PersistStep::Details, clock, || insert_details(conn, data))?;
    carry_names(conn, data)?;
    timed(PersistStep::Integrity, clock, || {
        integrity::check(conn, data)
    })?;
    let stats = timed(PersistStep::ReadModels, clock, || {
        finish_read_models(conn, data)
    })?;
    timed(PersistStep::Prune, clock, || {
        prune(conn, project, (data.base_kept, keep))
    })?;
    record_scan(conn, data)?;
    crate::scan_log::record_written(conn, data, &clock.times())?;
    crate::trend::record_written(conn, header.id)?;
    Ok(Snapshot {
        stats,
        ..header.clone()
    })
}

/// A larger page cache for the write of a large scan. The rows of a large scan land in three
/// indexes of all the stored references; with the usual cache every insert reads and writes pages
/// of the file. The cache is only a limit (pages are taken as they are used), and it goes back to
/// the size it had when the guard is dropped, also when the write fails or is rolled back: the
/// cache size is a setting of the connection, not part of the transaction.
pub(crate) struct LoadCache<'a> {
    /// The connection whose cache was raised, with the size it had, if it was raised.
    raised: Option<(&'a Connection, i64)>,
}

impl<'a> LoadCache<'a> {
    /// Raises the cache of `conn` when `references` is a large load.
    pub(crate) fn raise(conn: &'a Connection, references: usize) -> StorageResult<Self> {
        if references < LARGE_LOAD_REFERENCES_MIN {
            return Ok(Self { raised: None });
        }
        let before: i64 = conn.pragma_query_value(None, PRAGMA_CACHE_SIZE, |row| row.get(0))?;
        conn.pragma_update(None, PRAGMA_CACHE_SIZE, LOAD_CACHE_SIZE_KIB)?;
        Ok(Self {
            raised: Some((conn, before)),
        })
    }
}

impl Drop for LoadCache<'_> {
    fn drop(&mut self) {
        if let Some((conn, before)) = self.raised {
            // Not being able to shrink the cache again costs memory, not correctness.
            if let Err(cause) = conn.pragma_update(None, PRAGMA_CACHE_SIZE, before) {
                tracing::warn!(event = LOG_CACHE_NOT_RESTORED, %cause);
            }
        }
    }
}

/// Runs the build of an index with the small page cache that sorts fastest. `SQLite` sorts the keys
/// of a new index in runs as large as the page cache; with the large cache of a big load the runs
/// no longer fit the CPU caches and the build takes twice as long (6 million rows: 3 s with 2 MiB,
/// 7 s with 1 GiB), and the gap grows with the table. The size it had comes back afterwards.
pub(crate) fn with_sort_cache<T>(
    conn: &Connection,
    run: impl FnOnce() -> StorageResult<T>,
) -> StorageResult<T> {
    let before: i64 = conn.pragma_query_value(None, PRAGMA_CACHE_SIZE, |row| row.get(0))?;
    conn.pragma_update(None, PRAGMA_CACHE_SIZE, SORT_CACHE_SIZE_KIB)?;
    let result = run();
    if let Err(cause) = conn.pragma_update(None, PRAGMA_CACHE_SIZE, before) {
        tracing::warn!(event = LOG_CACHE_NOT_RESTORED, %cause);
    }
    result
}

/// Writes what belongs to the snapshot besides the facts: the naming rules, parse times,
/// warnings, left-out and skipped files, and for an incremental scan the carried-over rows.
fn insert_details(conn: &Connection, data: &SnapshotData) -> StorageResult<()> {
    let header = &data.snapshot;
    conn.execute(
        sql::SNAPSHOT_NAMING_SET,
        params![data.naming_rules, column_int(header.id.get())?],
    )?;
    let ambiguous = data.ambiguous_places.map(column_int).transpose()?;
    conn.execute(
        sql::SNAPSHOT_AMBIGUOUS_SET,
        params![ambiguous, column_int(header.id.get())?],
    )?;
    insert_parse_times(conn, data)?;
    insert_warnings(conn, data)?;
    insert_left_out(conn, data)?;
    insert_skipped(conn, data)?;
    if header.mode == ScanMode::Incremental {
        carry_over(conn, header.project, header.id, &data.removed)?;
    }
    Ok(())
}

/// Tells the caller that a step of the write begins and keeps how long each step took, so that
/// the times can be stored with the scan.
pub(crate) struct StepClock<'a> {
    report: &'a dyn Fn(PersistStep),
    times: RefCell<Vec<StepTime>>,
}

impl<'a> StepClock<'a> {
    /// A clock that tells `report` about each step.
    pub(crate) fn new(report: &'a dyn Fn(PersistStep)) -> Self {
        Self {
            report,
            times: RefCell::new(Vec::new()),
        }
    }

    /// Tells the caller that `step` begins.
    pub(crate) fn begin(&self, step: PersistStep) {
        (self.report)(step);
    }

    /// The times of the steps that are over, in the order they ended. `Facts` is the time of the
    /// whole step, with the steps inside it (`PersistStep::INSIDE_FACTS`) included.
    pub(crate) fn times(&self) -> Vec<StepTime> {
        self.times.borrow().clone()
    }
}

/// Tells `clock` that `step` of the write begins, runs it, keeps how long it took and logs it
/// (`CODESKIMR_LOG=info`), so that the slow step of a large write can be found on real data.
fn timed<T>(
    step: PersistStep,
    clock: &StepClock<'_>,
    run: impl FnOnce() -> StorageResult<T>,
) -> StorageResult<T> {
    clock.begin(step);
    let started = Instant::now();
    let result = run();
    let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    tracing::info!(event = LOG_PERSIST_STEP, step = step.label(), elapsed_ms);
    clock.times.borrow_mut().push(StepTime {
        step,
        duration_ms: elapsed_ms,
    });
    result
}

/// Builds the read models and sets the totals of the snapshot. The totals count the references
/// from the usage counts, so the read models come first. A full scan holds all its references,
/// so they are counted from memory.
fn finish_read_models(conn: &Connection, data: &SnapshotData) -> StorageResult<SnapshotStats> {
    let header = &data.snapshot;
    let layers = load_layers(conn, header.project)?;
    let tests = if header.mode == ScanMode::Full && data.dropped_references.is_empty() {
        read_models::rebuild_loaded(conn, header.id, &layers, &data.references)?
    } else {
        read_models::rebuild(conn, header.id, &layers)?
    };
    let stats = totals(conn, header.id, tests)?;
    set_totals(conn, header.id, stats)?;
    Ok(stats)
}

/// Hides all but the newest `keep` snapshots of the project: no list, history or comparison shows
/// them any more, and `sweep_expired` deletes their rows afterwards (ADR 0179). The rows of their
/// scans in the log go now, so the history does not show a scan whose snapshot is gone.
fn expire(conn: &Connection, project: i64, keep: u32) -> StorageResult<()> {
    conn.execute(sql::SNAPSHOTS_EXPIRE, params![project, keep])?;
    conn.execute(sql::SCAN_LOG_OF_EXPIRED_DELETE, params![project])?;
    Ok(())
}

/// Hides all but the newest `keep` base snapshots of the project (ADR 0305); the history stays as
/// it is. `sweep_expired` deletes their rows afterwards.
pub(crate) fn expire_base(conn: &Connection, project: i64, keep: u32) -> StorageResult<()> {
    conn.execute(sql::BASE_SNAPSHOTS_EXPIRE, params![project, keep])?;
    conn.execute(sql::SCAN_LOG_OF_EXPIRED_DELETE, params![project])?;
    Ok(())
}

/// Hides the chosen snapshots of the project, but never the newest one; returns how many it hid.
/// `sweep_expired` deletes their rows afterwards (ADR 0272).
pub(crate) fn expire_chosen(conn: &Connection, project: i64, ids: &[i64]) -> StorageResult<usize> {
    let list = crate::codec::json_list(ids.iter().copied());
    let hidden = conn.execute(sql::SNAPSHOTS_EXPIRE_CHOSEN, params![project, list])?;
    conn.execute(sql::SCAN_LOG_OF_EXPIRED_DELETE, params![project])?;
    Ok(hidden)
}

/// Deletes the shared rows of the files of a snapshot whose ids lie from `lowest` to `highest`.
pub(crate) fn delete_shared_rows(
    conn: &Connection,
    snapshot: i64,
    lowest: i64,
    highest: i64,
) -> StorageResult<()> {
    for delete in sql::SHARED_ROWS_DELETE {
        conn.prepare_cached(delete)?
            .execute(params![snapshot, lowest, highest])?;
    }
    Ok(())
}

fn insert_header(conn: &Connection, snapshot: &Snapshot) -> StorageResult<()> {
    conn.execute(
        sql::SNAPSHOT_INSERT,
        params![
            column_int(snapshot.id.get())?,
            column_int(snapshot.project.get())?,
            snapshot.commit.as_ref().map(CommitHash::as_str),
            snapshot.created.0,
            snapshot.mode.label(),
            i64::from(snapshot.stats.files),
            i64::from(snapshot.stats.symbols),
            i64::from(snapshot.stats.references),
        ],
    )?;
    Ok(())
}

/// Takes the names of the history over, except for a base scan, whose names come from its own tree
/// (ADR 0305).
fn carry_names(conn: &Connection, data: &SnapshotData) -> StorageResult<()> {
    if data.base_kept.is_some() {
        return Ok(());
    }
    crate::name_carry_over::carry_over(
        conn,
        column_int(data.snapshot.project.get())?,
        column_int(data.snapshot.id.get())?,
        &data.naming_rules,
    )
}

/// Hides the snapshots beyond the retention: the base ones for a base scan, the history otherwise.
fn prune(
    conn: &Connection,
    project: i64,
    (base_kept, keep): (Option<u32>, u32),
) -> StorageResult<()> {
    match base_kept {
        Some(kept) => expire_base(conn, project, kept),
        None => expire(conn, project, keep),
    }
}

/// Marks the snapshot as the base of a comparison, if it is one (ADR 0305).
fn mark_base(conn: &Connection, snapshot: SnapshotId, kept: Option<u32>) -> StorageResult<()> {
    if kept.is_some() {
        conn.execute(
            sql::SNAPSHOT_BASE_MARK,
            params![column_int(snapshot.get())?],
        )?;
    }
    Ok(())
}

/// Stores how long the scan took and how many files it changed (ADR 0097).
fn record_scan(conn: &Connection, data: &SnapshotData) -> StorageResult<()> {
    let duration = data
        .began
        .map(|began| i64::try_from(began.elapsed().as_millis()).unwrap_or(i64::MAX));
    conn.execute(
        sql::SNAPSHOT_SCAN_SET,
        params![
            duration,
            data.files_changed.map(i64::from),
            column_int(data.snapshot.id.get())?,
        ],
    )?;
    Ok(())
}

fn insert_facts(
    conn: &Connection,
    data: &SnapshotData,
    clock: &StepClock<'_>,
) -> StorageResult<()> {
    let snapshot = column_int(data.snapshot.id.get())?;
    for file in &data.files {
        insert_file(conn, snapshot, file)?;
    }
    let hashes: HashMap<SymbolId, &str> = data
        .hashes
        .iter()
        .map(|found| (found.symbol, found.hash.as_str()))
        .collect();
    for symbol in &data.symbols {
        insert_symbol(conn, symbol, hashes.get(&symbol.id).copied())?;
    }
    let bulk = bulk_load_starts(conn, data.references.len())?;
    timed(PersistStep::References, clock, || {
        insert_references(conn, data, snapshot)
    })?;
    if bulk {
        timed(PersistStep::ReferenceIndexes, clock, || {
            with_sort_cache(conn, || create_reference_indexes(conn))
        })?;
    }
    for metric in &data.metrics {
        insert_metric(conn, snapshot, metric)?;
    }
    timed(PersistStep::Fingerprints, clock, || {
        insert_fingerprints(conn, &data.fingerprints)
    })?;
    pending::insert_all(conn, &data.pending)?;
    pending::mark_stored(conn, snapshot)?;
    let mut dropped = conn.prepare_cached(sql::REFERENCE_DELETE)?;
    for id in &data.dropped_references {
        dropped.execute(params![column_int(id.get())?])?;
    }
    Ok(())
}

/// Inserts the references of the snapshot.
fn insert_references(conn: &Connection, data: &SnapshotData, snapshot: i64) -> StorageResult<()> {
    let mut references = conn.prepare_cached(sql::REFERENCE_INSERT)?;
    for reference in &data.references {
        insert_reference(&mut references, snapshot, reference)?;
    }
    Ok(())
}

/// Builds the reference indexes that a bulk load left out.
fn create_reference_indexes(conn: &Connection) -> StorageResult<()> {
    for create in sql::REFERENCE_INDEXES_CREATE {
        conn.execute(create, [])?;
    }
    Ok(())
}

/// Drops the reference indexes when so many rows arrive that building them afterwards is cheaper
/// than keeping them current; the caller builds them again. Returns whether it did. The first
/// rows of a project always load this way: nothing is stored that the indexes would have to
/// be kept in order with.
fn bulk_load_starts(conn: &Connection, incoming: usize) -> StorageResult<bool> {
    let first = incoming > 0 && holds_nothing(conn, sql::REFERENCE_ANY)?;
    let large =
        incoming >= BULK_REFERENCES_MIN && is_large_share(conn, sql::REFERENCE_COUNT, incoming)?;
    if !first && !large {
        return Ok(false);
    }
    for drop in sql::REFERENCE_INDEXES_DROP {
        conn.execute(drop, [])?;
    }
    Ok(true)
}

/// Whether the table that `any` asks about holds no row.
fn holds_nothing(conn: &Connection, any: &str) -> StorageResult<bool> {
    let found: bool = conn.query_row(any, [], |row| row.get(0))?;
    Ok(!found)
}

/// Whether `incoming` new rows are at least the share of the rows that `count` finds that makes
/// building the indexes afterwards cheaper.
fn is_large_share(conn: &Connection, count: &str, incoming: usize) -> StorageResult<bool> {
    let stored: i64 = conn.query_row(count, [], |row| row.get(0))?;
    let stored = usize::try_from(stored).unwrap_or(usize::MAX);
    Ok(incoming >= stored / BULK_REFERENCES_SHARE_DIVISOR)
}

/// Writes the fingerprints, with the index by hash built after the load when many arrive.
fn insert_fingerprints(conn: &Connection, found: &[SymbolFingerprints]) -> StorageResult<()> {
    let bulk = bulk_fingerprints_start(conn, found)?;
    similarity::insert_all(conn, found)?;
    if bulk {
        with_sort_cache(conn, || {
            conn.execute(sql::FINGERPRINT_INDEX_CREATE, [])?;
            Ok(())
        })?;
    }
    Ok(())
}

/// Drops the index of the fingerprints when so many arrive that building it afterwards is cheaper
/// than keeping it current; the caller builds it again. Returns whether it did.
fn bulk_fingerprints_start(
    conn: &Connection,
    incoming: &[SymbolFingerprints],
) -> StorageResult<bool> {
    let incoming: usize = incoming
        .iter()
        .map(|found| found.fingerprints.entries().len())
        .sum();
    let first = incoming > 0 && holds_nothing(conn, sql::FINGERPRINT_ANY)?;
    let large = incoming >= BULK_FINGERPRINTS_MIN
        && is_large_share(conn, sql::FINGERPRINT_COUNT, incoming)?;
    if !first && !large {
        return Ok(false);
    }
    conn.execute(sql::FINGERPRINT_INDEX_DROP, [])?;
    Ok(true)
}

/// The parse times of a full scan; an incremental scan has none of its own and copies the
/// previous ones in `carry_over`.
fn insert_parse_times(conn: &Connection, data: &SnapshotData) -> StorageResult<()> {
    let snapshot = column_int(data.snapshot.id.get())?;
    let mut insert = conn.prepare_cached(sql::PARSE_TIME_INSERT)?;
    for (language, micros) in &data.parse_micros {
        insert.execute(params![snapshot, language.as_str(), column_int(*micros)?])?;
    }
    Ok(())
}

/// The warnings of the scan, counted over the whole snapshot.
fn insert_warnings(conn: &Connection, data: &SnapshotData) -> StorageResult<()> {
    let snapshot = column_int(data.snapshot.id.get())?;
    let mut insert = conn.prepare_cached(sql::WARNING_INSERT)?;
    for warning in &data.warnings {
        insert.execute(params![
            snapshot,
            warning.code.id(),
            column_int(warning.count)?
        ])?;
    }
    Ok(())
}

/// The files the scan left out by name.
fn insert_left_out(conn: &Connection, data: &SnapshotData) -> StorageResult<()> {
    let snapshot = column_int(data.snapshot.id.get())?;
    let mut insert = conn.prepare_cached(sql::LEFT_OUT_INSERT)?;
    for left in &data.left_out {
        insert.execute(params![
            snapshot,
            left.path.as_str(),
            left.code.id(),
            left.kept
        ])?;
    }
    Ok(())
}

/// The files the scan left out for good, with the hash they had.
fn insert_skipped(conn: &Connection, data: &SnapshotData) -> StorageResult<()> {
    let snapshot = column_int(data.snapshot.id.get())?;
    let mut insert = conn.prepare_cached(sql::SKIPPED_FILE_INSERT)?;
    for file in &data.skipped {
        insert.execute(params![
            snapshot,
            file.path.as_str(),
            file.language.as_str(),
            file.content_hash.as_str(),
            file.code.id()
        ])?;
    }
    Ok(())
}

fn insert_file(conn: &Connection, snapshot: i64, file: &SourceFile) -> StorageResult<()> {
    conn.prepare_cached(sql::FILE_INSERT)?.execute(params![
        snapshot,
        column_int(file.id.get())?,
        file.path.as_str(),
        file.language.as_str(),
        file.content_hash.as_str(),
        i64::from(file.loc.0),
        file.has_syntax_errors(),
        file.legacy_text,
    ])?;
    syntax_problems::insert(conn, snapshot, file)
}

/// Takes over what an incremental scan did not analyse again from the previous snapshot, except
/// the files that were removed; their symbols and references stay behind with them.
fn carry_over(
    conn: &Connection,
    project: ProjectId,
    snapshot: SnapshotId,
    removed: &[RelativePath],
) -> StorageResult<()> {
    let new = column_int(snapshot.get())?;
    let previous: Option<i64> = conn.query_row(
        sql::PREVIOUS_SNAPSHOT,
        params![column_int(project.get())?, new],
        |row| row.get(0),
    )?;
    let Some(previous) = previous else {
        return Ok(());
    };
    conn.execute(sql::CARRY_FILES, params![previous, new])?;
    conn.execute(sql::CARRY_SYNTAX_PROBLEMS, params![previous, new])?;
    for path in removed {
        conn.execute(sql::FILE_REMOVE, params![new, path.as_str()])?;
    }
    conn.execute(sql::PARSE_TIME_CARRY, params![previous, new])?;
    // Symbols, metrics, references and fingerprints are shared and need no copy (ADR 0032).
    Ok(())
}
