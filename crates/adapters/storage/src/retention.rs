//! How many scans a project keeps and lists: the `RetentionStore` port and the numbers a scan
//! prunes to (ADR 0133, ADR 0155).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::RetentionStore;
use codeskimr_domain::ProjectId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::codec::column_int;
use crate::consts::{SETTING_RECENT_COUNT, SETTING_RETENTION_COUNT};
use crate::error::StorageResult;
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// The number the project chose under `key`, if it did.
fn chosen(conn: &Connection, key: &str) -> StorageResult<Option<u32>> {
    let value: Option<i64> = conn
        .query_row(sql::PROJECT_SETTING_SELECT, params![key], |row| row.get(0))
        .optional()?;
    Ok(value
        .and_then(|count| u32::try_from(count).ok())
        .filter(|count| *count > 0))
}

/// How many scans a scan of this file keeps: the number of the project, else `default`.
pub(crate) fn kept(conn: &Connection, default: u32) -> StorageResult<u32> {
    Ok(chosen(conn, SETTING_RETENTION_COUNT)?.unwrap_or(default))
}

/// How many of the newest scans the log of this file keeps: the number of the project, else
/// `default`.
pub(crate) fn recent(conn: &Connection, default: u32) -> StorageResult<u32> {
    Ok(chosen(conn, SETTING_RECENT_COUNT)?.unwrap_or(default))
}

/// Stores the number under `key`, or forgets it for `None`.
fn store(conn: &Connection, key: &str, count: Option<u32>) -> StorageResult<()> {
    match count {
        Some(count) => conn.execute(
            sql::PROJECT_SETTING_UPSERT,
            params![key, column_int(u64::from(count))?],
        ),
        None => conn.execute(sql::PROJECT_SETTING_DELETE, params![key]),
    }?;
    Ok(())
}

impl RetentionStore for ProjectDb {
    fn project_retention(&self, project: ProjectId) -> Result<Option<u32>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            chosen(conn, SETTING_RETENTION_COUNT)
        })
        .map_err(CodedError::from)
    }

    fn store_retention(&self, project: ProjectId, count: Option<u32>) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            store(tx, SETTING_RETENTION_COUNT, count)
        })
        .map_err(CodedError::from)
    }

    fn delete_snapshots(&self, project: ProjectId, snapshots: &[u64]) -> Result<u32, CodedError> {
        self.expire_snapshots(project, snapshots)
            .map(|hidden| u32::try_from(hidden).unwrap_or(u32::MAX))
    }

    fn project_recent_scans(&self, project: ProjectId) -> Result<Option<u32>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            chosen(conn, SETTING_RECENT_COUNT)
        })
        .map_err(CodedError::from)
    }

    fn store_recent_scans(&self, project: ProjectId, count: Option<u32>) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            store(tx, SETTING_RECENT_COUNT, count)
        })
        .map_err(CodedError::from)
    }
}
