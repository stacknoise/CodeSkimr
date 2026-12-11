//! The hotspots of a project: what `file_trend` says about files across the scans (ADR 0194).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileHistory, FilePoint, HotspotFile, Hotspots};
use codeskimr_domain::ProjectId;
use rusqlite::{Connection, params};

use crate::codec::{Cols, column_int, small};
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// A number counted over the last scans: the query takes the project and the window.
fn count_in_window(
    conn: &Connection,
    query: &str,
    project: i64,
    window: u32,
) -> rusqlite::Result<i64> {
    conn.query_row(query, params![project, i64::from(window)], |row| row.get(0))
}

impl FileHistory for ProjectDb {
    fn hotspots(
        &self,
        project: ProjectId,
        window: u32,
        limit: u32,
    ) -> Result<Hotspots, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            let id = column_int(project.get())?;
            let scans = count_in_window(conn, sql::HOTSPOT_SCANS, id, window)?;
            let total = count_in_window(conn, sql::HOTSPOT_TOTAL, id, window)?;
            let files = conn
                .prepare_cached(sql::HOTSPOT_FILES)?
                .query_map(params![id, i64::from(window), i64::from(limit)], |row| {
                    let cols = Cols::new(row);
                    Ok(HotspotFile {
                        path: cols.take()?,
                        changes: small(cols.take()?),
                        complexity: small(cols.take()?),
                        complexity_before: cols.take::<Option<i64>>()?.map(small),
                        loc: small(cols.take()?),
                        first_type: cols
                            .take::<Option<i64>>()?
                            .and_then(|id| u64::try_from(id).ok()),
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Hotspots {
                scans: small(scans),
                files,
                total: small(total),
            })
        })
        .map_err(CodedError::from)
    }

    fn file_series(
        &self,
        project: ProjectId,
        path: &str,
        window: u32,
    ) -> Result<Vec<FilePoint>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            let points = conn
                .prepare_cached(sql::FILE_SERIES)?
                .query_map(
                    params![column_int(project.get())?, path, i64::from(window)],
                    |row| {
                        let cols = Cols::new(row);
                        Ok(FilePoint {
                            created: cols.take()?,
                            complexity: cols.take::<Option<i64>>()?.map(small),
                            changed: cols.take::<i64>()? != 0,
                        })
                    },
                )?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(points)
        })
        .map_err(CodedError::from)
    }
}
