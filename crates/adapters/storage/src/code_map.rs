//! The files of the newest snapshot for the code map (ADR 0195).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeMapRead, CodeMapRows, MapFile};
use codeskimr_domain::ProjectId;
use rusqlite::params;

use crate::codec::{Cols, column_int};
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// A count or measure from the store as `u32`; a value out of range (never stored) is the limit.
fn small(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}

impl CodeMapRead for ProjectDb {
    fn code_map(&self, project: ProjectId, limit: u32) -> Result<CodeMapRows, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            let id = column_int(project.get())?;
            let (total, lines): (i64, i64) =
                conn.query_row(sql::CODE_MAP_TOTALS, params![id], |row| {
                    let cols = Cols::new(row);
                    Ok((cols.take()?, cols.take()?))
                })?;
            let files = conn
                .prepare_cached(sql::CODE_MAP_FILES)?
                .query_map(params![id, i64::from(limit)], |row| {
                    let cols = Cols::new(row);
                    Ok(MapFile {
                        path: cols.take()?,
                        language: cols.take()?,
                        loc: small(cols.take()?),
                        complexity: small(cols.take()?),
                        first_type: cols
                            .take::<Option<i64>>()?
                            .and_then(|type_id| u64::try_from(type_id).ok()),
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            let shown: u64 = files.iter().map(|file| u64::from(file.loc)).sum();
            Ok(CodeMapRows {
                files,
                total: small(total),
                others_loc: u64::try_from(lines).unwrap_or(0).saturating_sub(shown),
            })
        })
        .map_err(CodedError::from)
    }
}
