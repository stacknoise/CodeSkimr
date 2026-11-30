//! How many scans a project keeps: the `RetentionStore` port and the number a scan prunes to
//! (ADR 0133).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::RetentionStore;
use codeskimr_domain::ProjectId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::codec::column_int;
use crate::consts::SETTING_RETENTION_COUNT;
use crate::error::StorageResult;
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// The number the project chose, if it did.
fn chosen(conn: &Connection) -> StorageResult<Option<u32>> {
    let value: Option<i64> = conn
        .query_row(
            sql::PROJECT_SETTING_SELECT,
            params![SETTING_RETENTION_COUNT],
            |row| row.get(0),
        )
        .optional()?;
    Ok(value
        .and_then(|count| u32::try_from(count).ok())
        .filter(|count| *count > 0))
}

/// How many scans a scan of this file keeps: the number of the project, else `default`.
pub(crate) fn kept(conn: &Connection, default: u32) -> StorageResult<u32> {
    Ok(chosen(conn)?.unwrap_or(default))
}

impl RetentionStore for ProjectDb {
    fn project_retention(&self, project: ProjectId) -> Result<Option<u32>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            chosen(conn)
        })
        .map_err(CodedError::from)
    }

    fn store_retention(&self, project: ProjectId, count: Option<u32>) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            match count {
                Some(count) => tx.execute(
                    sql::PROJECT_SETTING_UPSERT,
                    params![SETTING_RETENTION_COUNT, column_int(u64::from(count))?],
                ),
                None => tx.execute(
                    sql::PROJECT_SETTING_DELETE,
                    params![SETTING_RETENTION_COUNT],
                ),
            }?;
            Ok(())
        })
        .map_err(CodedError::from)
    }
}
