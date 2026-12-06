//! The hotspots of a project: what `file_trend` says about files across the scans (ADR 0194).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileHistory, FilePoint, HotspotFile, Hotspots};
use codeskimr_domain::ProjectId;
use rusqlite::params;

use crate::codec::column_int;
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// A count or measure from the store as `u32`; a value out of range (never stored) is the limit.
fn small(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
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
            let scans: i64 =
                conn.query_row(sql::HOTSPOT_SCANS, params![id, i64::from(window)], |row| {
                    row.get(0)
                })?;
            let total: i64 = conn.query_row(sql::HOTSPOT_TOTAL, params![id], |row| row.get(0))?;
            let files = conn
                .prepare_cached(sql::HOTSPOT_FILES)?
                .query_map(params![id, i64::from(window), i64::from(limit)], |row| {
                    Ok(HotspotFile {
                        path: row.get(0)?,
                        changes: small(row.get(1)?),
                        complexity: small(row.get(2)?),
                        complexity_before: row.get::<_, Option<i64>>(3)?.map(small),
                        loc: small(row.get(4)?),
                        first_type: row
                            .get::<_, Option<i64>>(5)?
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
                        Ok(FilePoint {
                            created: row.get(0)?,
                            complexity: row.get::<_, Option<i64>>(1)?.map(small),
                            changed: row.get::<_, i64>(2)? != 0,
                        })
                    },
                )?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(points)
        })
        .map_err(CodedError::from)
    }
}
