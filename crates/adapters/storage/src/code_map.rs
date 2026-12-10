//! The files of the newest snapshot for the code map (ADR 0195).

use codeskimr_application::{
    error::CodedError,
    ports::{CodeMapRead, CodeMapRows, MapFile},
};
use codeskimr_domain::ProjectId;
use rusqlite::params;

use crate::{
    codec::{Cols, column_int, small},
    projects::load_project,
    sql,
    store::ProjectDb,
};

impl CodeMapRead for ProjectDb {
    fn code_map(&self, project: ProjectId, limit: u32) -> Result<CodeMapRows, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            let id = column_int(project.get())?;
            let (total, lines, snapshot): (i64, i64, Option<i64>) =
                conn.query_row(sql::CODE_MAP_TOTALS, params![id], |row| {
                    let cols = Cols::new(row);
                    Ok((cols.take()?, cols.take()?, cols.take()?))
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
                snapshot: snapshot.and_then(|latest| u64::try_from(latest).ok()),
                files,
                total: small(total),
                others_loc: u64::try_from(lines).unwrap_or(0).saturating_sub(shown),
            })
        })
        .map_err(CodedError::from)
    }
}
