//! The log of the scans of a project: one row for every scan, also one that found nothing changed
//! (ADR 0093, ADR 0097). A scan that writes a snapshot logs it as its own; a scan that confirms the
//! newest snapshot logs the snapshot it confirmed, so several rows can share one snapshot. The rows
//! go with their snapshot (`ON DELETE CASCADE`). A project keeps the newest `scans.recent_count`
//! rows besides the row of the scan that wrote each kept snapshot (ADR 0155). That writer row is
//! the detail of the snapshot list; the list of the last scans cuts to the newest `recent` rows
//! itself, so it never shows more.

use std::collections::HashMap;

use codeskimr_application::ports::{Confirmation, ScanEntry, SnapshotData, StepTime};
use codeskimr_application::stage::PersistStep;
use codeskimr_domain::{
    CommitHash, ProjectId, RefLabel, ScanMode, ScanOrigin, ScanRefs, SnapshotId, Timestamp, WorkId,
};
use rusqlite::{Connection, params};
use std::time::Instant;

use crate::codec::{Cols, column_int, id_from, label_from, small_from};
use crate::consts::{PROGRAM_VERSION, UNCHANGED_FILES};
use crate::error::StorageResult;
use crate::sql;

/// How long a scan that began at `began` has taken, in milliseconds, saturating.
fn elapsed_ms(began: Instant) -> i64 {
    i64::try_from(began.elapsed().as_millis()).unwrap_or(i64::MAX)
}

/// One scan as the log stores it.
struct Logged<'a> {
    snapshot: SnapshotId,
    created: Timestamp,
    commit: Option<&'a CommitHash>,
    mode: ScanMode,
    began: Option<Instant>,
    files_changed: Option<u32>,
}

/// Inserts the row of `scan` and returns its id.
fn insert(conn: &Connection, scan: &Logged<'_>) -> StorageResult<i64> {
    conn.prepare_cached(sql::SCAN_LOG_INSERT)?.execute(params![
        column_int(scan.snapshot.get())?,
        scan.created.0,
        scan.commit.map(CommitHash::as_str),
        scan.mode.label(),
        scan.began.map(elapsed_ms),
        scan.files_changed.map(i64::from),
        PROGRAM_VERSION,
    ])?;
    Ok(conn.last_insert_rowid())
}

/// Logs the scan that wrote the snapshot of `data`, with the times of the steps of the write.
pub(crate) fn record_written(
    conn: &Connection,
    data: &SnapshotData,
    steps: &[StepTime],
) -> StorageResult<()> {
    let header = &data.snapshot;
    let scan = insert(
        conn,
        &Logged {
            snapshot: header.id,
            created: header.created,
            commit: header.commit.as_ref(),
            mode: header.mode,
            began: data.began,
            files_changed: data.files_changed,
        },
    )?;
    for time in steps {
        insert_step(conn, scan, time)?;
    }
    Ok(())
}

fn insert_step(conn: &Connection, scan: i64, time: &StepTime) -> StorageResult<()> {
    conn.prepare_cached(sql::SCAN_STEP_INSERT)?
        .execute(params![
            scan,
            time.step.label(),
            column_int(time.duration_ms)?,
        ])?;
    Ok(())
}

/// Stores the time of the commit with the scan that wrote `snapshot`: the commit ends after the
/// transaction that holds the other steps, so its time is known only afterwards.
pub(crate) fn record_commit(
    conn: &Connection,
    snapshot: SnapshotId,
    duration_ms: u64,
) -> StorageResult<()> {
    let scan: i64 = conn.query_row(
        sql::SCAN_LOG_WRITER,
        params![column_int(snapshot.get())?],
        |row| row.get(0),
    )?;
    insert_step(
        conn,
        scan,
        &StepTime {
            step: PersistStep::Commit,
            duration_ms,
        },
    )
}

/// Logs a scan that found nothing changed against the snapshot it confirmed (no file changed).
pub(crate) fn record_confirmed(conn: &Connection, scan: &Confirmation) -> StorageResult<()> {
    insert(
        conn,
        &Logged {
            snapshot: scan.snapshot,
            created: scan.at,
            commit: scan.commit.as_ref(),
            mode: scan.mode,
            began: scan.began,
            files_changed: Some(UNCHANGED_FILES),
        },
    )?;
    Ok(())
}

/// Stores the branch and the tag of the newest scan of `snapshot` (ADR 0263).
pub(crate) fn label(conn: &Connection, snapshot: SnapshotId, refs: &ScanRefs) -> StorageResult<()> {
    conn.prepare_cached(sql::SCAN_LOG_LABEL)?.execute(params![
        refs.branch.as_ref().map(RefLabel::as_str),
        refs.tag.as_ref().map(RefLabel::as_str),
        column_int(snapshot.get())?,
    ])?;
    Ok(())
}

/// Stores the channel that started the newest scan of `snapshot` (issue #2355).
pub(crate) fn mark_origin(
    conn: &Connection,
    snapshot: SnapshotId,
    origin: ScanOrigin,
) -> StorageResult<()> {
    conn.prepare_cached(sql::SCAN_LOG_ORIGIN)?
        .execute(params![origin.label(), column_int(snapshot.get())?])?;
    Ok(())
}

/// Drops the rows of the log of `project` that are not among its newest `keep` and are not the
/// row of the scan that wrote a kept snapshot, so the detail of a snapshot stays complete.
pub(crate) fn trim(conn: &Connection, project: ProjectId, keep: u32) -> StorageResult<()> {
    conn.prepare_cached(sql::SCAN_LOG_TRIM)?
        .execute(params![column_int(project.get())?, keep])?;
    Ok(())
}

/// The retained scans of `project`, newest first, with the totals of the snapshot each names.
pub(crate) fn history(conn: &Connection, project: ProjectId) -> StorageResult<Vec<ScanEntry>> {
    read_history(conn, project, (sql::SCAN_HISTORY, &[]))
}

/// The scans of the states of one work (ADR 0315), newest first: its fork state and the newest
/// states that are not hidden yet. They are no part of the history of the project.
pub(crate) fn work_history(
    conn: &Connection,
    project: ProjectId,
    work: WorkId,
) -> StorageResult<Vec<ScanEntry>> {
    let work = column_int(work.get())?;
    read_history(conn, project, (sql::SCAN_HISTORY_WORK, &[&work]))
}

/// The scans that `query` selects (project id first, then `more`), with their totals and step times.
fn read_history(
    conn: &Connection,
    project: ProjectId,
    (query, more): (&str, &[&dyn rusqlite::ToSql]),
) -> StorageResult<Vec<ScanEntry>> {
    let mut statement = conn.prepare_cached(query)?;
    let project_id = column_int(project.get())?;
    let mut values: Vec<&dyn rusqlite::ToSql> = vec![&project_id];
    values.extend_from_slice(more);
    let rows = statement.query_map(values.as_slice(), |row| {
        let cols = Cols::new(row);
        Ok(Stored {
            scan: cols.take()?,
            snapshot: cols.take()?,
            commit: cols.take()?,
            created: cols.take()?,
            mode: cols.take()?,
            totals: (cols.take()?, cols.take()?, cols.take()?),
            timing: (cols.take()?, cols.take()?),
            version: cols.take()?,
            labels: (cols.take()?, cols.take()?),
            origin: cols.take()?,
            release: cols.take()?,
            base_scan: cols.take::<i64>()? != 0,
        })
    })?;
    let stored = rows.collect::<Result<Vec<_>, _>>()?;
    let mut steps = steps_of(conn, project)?;
    let writers = writers_of(&stored);
    stored
        .into_iter()
        .map(|row| {
            let times = steps.remove(&row.scan).unwrap_or_default();
            let wrote = writers.get(&row.snapshot) == Some(&row.scan);
            entry(row, times, wrote)
        })
        .collect()
}

/// The scan that wrote each snapshot of `stored`: its oldest row, by snapshot.
fn writers_of(stored: &[Stored]) -> HashMap<i64, i64> {
    let mut writers: HashMap<i64, i64> = HashMap::new();
    for row in stored {
        let oldest = writers.entry(row.snapshot).or_insert(row.scan);
        *oldest = (*oldest).min(row.scan);
    }
    writers
}

/// The times of the steps of the scans of `project`, by scan, each list in the order of the write.
fn steps_of(conn: &Connection, project: ProjectId) -> StorageResult<HashMap<i64, Vec<StepTime>>> {
    let mut statement = conn.prepare_cached(sql::SCAN_STEPS)?;
    let rows = statement.query_map(params![column_int(project.get())?], |row| {
        let cols = Cols::new(row);
        Ok((
            cols.take::<i64>()?,
            cols.take::<String>()?,
            cols.take::<i64>()?,
        ))
    })?;
    let mut by_scan: HashMap<i64, Vec<StepTime>> = HashMap::new();
    for row in rows {
        let (scan, label, millis) = row?;
        // A step that this version does not know came from a newer one; it is left out.
        if let Some(step) = PersistStep::ALL.iter().find(|step| step.label() == label) {
            by_scan.entry(scan).or_default().push(StepTime {
                step: *step,
                duration_ms: id_from(millis)?,
            });
        }
    }
    for times in by_scan.values_mut() {
        times.sort_by_key(|time| time.step);
        own_facts(times);
    }
    Ok(by_scan)
}

/// Takes the steps inside `Facts` (references, their indexes, fingerprints) out of its time, which
/// is stored as the time of the whole step: afterwards the times of a scan add up to the time of
/// its write, also for scans stored by earlier versions.
pub(crate) fn own_facts(times: &mut [StepTime]) {
    let nested: u64 = times
        .iter()
        .filter(|time| PersistStep::INSIDE_FACTS.contains(&time.step))
        .map(|time| time.duration_ms)
        .sum();
    for time in times
        .iter_mut()
        .filter(|time| time.step == PersistStep::Facts)
    {
        time.duration_ms = time.duration_ms.saturating_sub(nested);
    }
}

/// A row of the history as stored.
struct Stored {
    scan: i64,
    snapshot: i64,
    commit: Option<String>,
    created: i64,
    mode: String,
    /// Files, symbols and references of the snapshot.
    totals: (i64, i64, i64),
    /// Duration in milliseconds and changed files.
    timing: (Option<i64>, Option<i64>),
    /// The version of the program that made the scan; `None` for a scan stored before it was kept.
    version: Option<String>,
    /// Branch and tag of the commit (ADR 0263); `None` for a scan stored before they were kept.
    labels: (Option<String>, Option<String>),
    /// The channel that started the scan; `None` for a scan stored before it was kept.
    origin: Option<String>,
    /// The name of the snapshot if it is a release (ADR 0290).
    release: Option<String>,
    /// Whether the snapshot is only the base of a comparison (ADR 0305).
    base_scan: bool,
}

fn entry(row: Stored, steps: Vec<StepTime>, wrote: bool) -> StorageResult<ScanEntry> {
    Ok(ScanEntry {
        scan: id_from(row.scan)?,
        snapshot: SnapshotId::new(id_from(row.snapshot)?),
        created: Timestamp(row.created),
        commit: row.commit.map(CommitHash::new).transpose()?,
        refs: ScanRefs {
            branch: row.labels.0.map(RefLabel::new).transpose()?,
            tag: row.labels.1.map(RefLabel::new).transpose()?,
        },
        release: row.release,
        base_scan: row.base_scan,
        mode: label_from(&row.mode)?,
        files: small_from(row.totals.0)?,
        symbols: small_from(row.totals.1)?,
        duration_ms: row.timing.0.map(id_from).transpose()?,
        files_changed: row.timing.1.map(small_from).transpose()?,
        program_version: row.version,
        origin: row.origin.and_then(|label| label_from(&label).ok()),
        steps,
        wrote,
    })
}
