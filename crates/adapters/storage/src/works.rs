//! The `WorkStore` port: the pieces of work that an agent does and the retention of their states
//! (ADR 0315). A work belongs to the project; its states are base snapshots that carry its id.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ScanEntry, WorkStore};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    CommitHash, ProjectId, SnapshotId, TaskSource, Timestamp, Work, WorkId, WorkKind, WorkName,
    WorkPhase, WorkTask,
};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::codec::{Cols, column_int, id_from, label_from};
use crate::error::{StorageError, StorageResult};
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// The columns of a work as the database holds them.
struct WorkRow {
    id: i64,
    project: i64,
    kind: String,
    name: String,
    phase: String,
    fork_commit: Option<String>,
    task_text: Option<String>,
    task_source: Option<String>,
    created: i64,
    updated: i64,
    ended: Option<i64>,
    end_commit: Option<String>,
}

fn work_row(row: &Row<'_>) -> rusqlite::Result<WorkRow> {
    let cols = Cols::new(row);
    Ok(WorkRow {
        id: cols.take()?,
        project: cols.take()?,
        kind: cols.take()?,
        name: cols.take()?,
        phase: cols.take()?,
        fork_commit: cols.take()?,
        task_text: cols.take()?,
        task_source: cols.take()?,
        created: cols.take()?,
        updated: cols.take()?,
        ended: cols.take()?,
        end_commit: cols.take()?,
    })
}

fn work_of(row: WorkRow) -> StorageResult<Work> {
    let task = match (row.task_text, row.task_source) {
        (Some(text), Some(source)) => Some((WorkTask::restore(text)?, label_from(&source)?)),
        _ => None,
    };
    Ok(Work {
        id: WorkId::new(id_from(row.id)?),
        project: ProjectId::new(id_from(row.project)?),
        kind: label_from(&row.kind)?,
        name: WorkName::new(row.name)?,
        phase: label_from(&row.phase)?,
        fork_commit: row.fork_commit.map(CommitHash::new).transpose()?,
        task,
        created: Timestamp(row.created),
        updated: Timestamp(row.updated),
        ended: row.ended.map(Timestamp),
        end_commit: row.end_commit.map(CommitHash::new).transpose()?,
    })
}

/// The work that one statement finds, if any.
fn work_by(
    conn: &Connection,
    statement: &str,
    values: &[&dyn rusqlite::ToSql],
) -> StorageResult<Option<Work>> {
    conn.query_row(statement, values, work_row)
        .optional()?
        .map(work_of)
        .transpose()
}

fn find_work(conn: &Connection, project: ProjectId, id: WorkId) -> StorageResult<Work> {
    let values: &[&dyn rusqlite::ToSql] = &[&column_int(project.get())?, &column_int(id.get())?];
    work_by(conn, sql::WORK_BY_ID, values)?.ok_or(StorageError::WorkRule(ErrorCode::WorkNotFound))
}

/// The running work of a name, else the newest one.
fn named(
    conn: &Connection,
    (project, kind, name): (ProjectId, WorkKind, &WorkName),
) -> StorageResult<Option<Work>> {
    let project_id = column_int(project.get())?;
    let values: &[&dyn rusqlite::ToSql] = &[&project_id, &kind.label(), &name.as_str()];
    work_by(conn, sql::WORK_BY_NAME, values)
}

fn follow(
    conn: &Connection,
    key: (ProjectId, WorkKind, &WorkName),
    now: Timestamp,
) -> StorageResult<Work> {
    match named(conn, key)? {
        Some(work) => Ok(work),
        None => insert_work(conn, key, now),
    }
}

/// Adds a work in the phase `work`.
fn insert_work(
    conn: &Connection,
    (project, kind, name): (ProjectId, WorkKind, &WorkName),
    now: Timestamp,
) -> StorageResult<Work> {
    conn.execute(
        sql::WORK_INSERT,
        params![
            column_int(project.get())?,
            kind.label(),
            name.as_str(),
            now.0
        ],
    )?;
    find_work(
        conn,
        project,
        WorkId::new(id_from(conn.last_insert_rowid())?),
    )
}

/// A new work for a name whose newest work ended as `done`; the work that `follow` finds otherwise.
fn renew(
    conn: &Connection,
    key: (ProjectId, WorkKind, &WorkName),
    now: Timestamp,
) -> StorageResult<Work> {
    match named(conn, key)? {
        Some(work) if work.phase != WorkPhase::Done => Ok(work),
        _ => insert_work(conn, key, now),
    }
}

/// Sets one of the commit columns of a work with `statement` (commit, time, project id, work id).
fn set_commit(
    db: &ProjectDb,
    statement: &str,
    (project, id): (ProjectId, WorkId),
    (commit, now): (&CommitHash, Timestamp),
) -> Result<(), CodedError> {
    db.write(|tx| {
        load_project(tx, project)?;
        update_work(
            tx,
            statement,
            params![
                commit.as_str(),
                now.0,
                column_int(project.get())?,
                column_int(id.get())?
            ],
        )
    })
    .map_err(CodedError::from)
}

/// Runs one update of a work and fails with `WRK-201` if no row was changed.
fn update_work(
    conn: &Connection,
    statement: &str,
    values: &[&dyn rusqlite::ToSql],
) -> StorageResult<()> {
    if conn.execute(statement, values)? == 0 {
        return Err(StorageError::WorkRule(ErrorCode::WorkNotFound));
    }
    Ok(())
}

/// What one lookup by name does with the key, at a time.
type NameStep = (
    fn(&Connection, (ProjectId, WorkKind, &WorkName), Timestamp) -> StorageResult<Work>,
    Timestamp,
);

impl ProjectDb {
    /// Runs a lookup by name in a transaction of its own.
    fn work_named(
        &self,
        project: ProjectId,
        (kind, name): (WorkKind, &WorkName),
        (step, now): NameStep,
    ) -> Result<Work, CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            step(tx, (project, kind, name), now)
        })
        .map_err(CodedError::from)
    }
}

impl WorkStore for ProjectDb {
    fn follow_work(
        &self,
        project: ProjectId,
        kind: WorkKind,
        name: &WorkName,
        now: Timestamp,
    ) -> Result<Work, CodedError> {
        self.work_named(project, (kind, name), (follow, now))
    }

    fn renew_work(
        &self,
        project: ProjectId,
        kind: WorkKind,
        name: &WorkName,
        now: Timestamp,
    ) -> Result<Work, CodedError> {
        self.work_named(project, (kind, name), (renew, now))
    }

    fn set_end_commit(
        &self,
        project: ProjectId,
        id: WorkId,
        commit: &CommitHash,
        now: Timestamp,
    ) -> Result<(), CodedError> {
        set_commit(self, sql::WORK_END_SET, (project, id), (commit, now))
    }

    fn works(&self, project: ProjectId) -> Result<Vec<Work>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            let mut statement = conn.prepare_cached(sql::WORKS)?;
            let mut rows = statement.query(params![column_int(project.get())?])?;
            let mut found = Vec::new();
            while let Some(row) = rows.next()? {
                found.push(work_of(work_row(row)?)?);
            }
            Ok(found)
        })
        .map_err(CodedError::from)
    }

    fn work(&self, project: ProjectId, id: WorkId) -> Result<Work, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            find_work(conn, project, id)
        })
        .map_err(CodedError::from)
    }

    fn set_phase(
        &self,
        project: ProjectId,
        id: WorkId,
        phase: WorkPhase,
        now: Timestamp,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            let ended = phase.is_ended().then_some(now.0);
            update_work(
                tx,
                sql::WORK_PHASE_SET,
                params![
                    phase.label(),
                    ended,
                    now.0,
                    column_int(project.get())?,
                    column_int(id.get())?
                ],
            )
        })
        .map_err(CodedError::from)
    }

    fn set_fork_commit(
        &self,
        project: ProjectId,
        id: WorkId,
        commit: &CommitHash,
        now: Timestamp,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            update_work(
                tx,
                sql::WORK_FORK_SET,
                params![
                    commit.as_str(),
                    now.0,
                    column_int(project.get())?,
                    column_int(id.get())?
                ],
            )
        })
        .map_err(CodedError::from)
    }

    fn set_task(
        &self,
        project: ProjectId,
        id: WorkId,
        task: Option<(&WorkTask, TaskSource)>,
        now: Timestamp,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            let text = task.map(|(text, _)| text.as_str());
            let source = task.map(|(_, source)| source.label());
            update_work(
                tx,
                sql::WORK_TASK_SET,
                params![
                    text,
                    source,
                    now.0,
                    column_int(project.get())?,
                    column_int(id.get())?
                ],
            )
        })
        .map_err(CodedError::from)
    }

    fn mark_work_state(
        &self,
        project: ProjectId,
        snapshot: SnapshotId,
        work: WorkId,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            find_work(tx, project, work)?;
            let changed = tx.execute(
                sql::WORK_STATE_MARK,
                params![
                    column_int(work.get())?,
                    column_int(snapshot.get())?,
                    column_int(project.get())?
                ],
            )?;
            if changed == 0 {
                return Err(StorageError::WorkRule(ErrorCode::SnapshotNotFound));
            }
            Ok(())
        })
        .map_err(CodedError::from)
    }

    fn work_scans(&self, project: ProjectId, work: WorkId) -> Result<Vec<ScanEntry>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            find_work(conn, project, work)?;
            crate::scan_log::work_history(conn, project, work)
        })
        .map_err(CodedError::from)
    }

    fn expire_work_states(
        &self,
        project: ProjectId,
        work: WorkId,
        keep: u32,
    ) -> Result<u64, CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            find_work(tx, project, work)?;
            let hidden = tx.execute(
                sql::WORK_STATES_EXPIRE,
                params![column_int(work.get())?, keep],
            )?;
            u64::try_from(hidden).map_err(|_| StorageError::OutOfRange)
        })
        .map_err(CodedError::from)
    }

    fn expire_ended_work_states(
        &self,
        project: ProjectId,
        ended_before: Timestamp,
    ) -> Result<u64, CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            let hidden = tx.execute(
                sql::WORK_STATES_EXPIRE_ENDED,
                params![column_int(project.get())?, ended_before.0],
            )?;
            u64::try_from(hidden).map_err(|_| StorageError::OutOfRange)
        })
        .map_err(CodedError::from)
    }
}
