//! The hotspots of a project: what `file_trend` says about files across the scans (ADR 0194).

use codeskimr_application::error::CodedError;
use std::collections::{BTreeMap, HashMap};

use codeskimr_application::ports::{FileHistory, FilePoint, HotspotFile, Hotspots, ScanChange};
use codeskimr_domain::{LanguageId, ProjectId};
use rusqlite::{Connection, params};

use crate::codec::{Cols, column_int, small};
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// A number counted over the last scans: the query takes the values it names.
fn count_in_window(
    conn: &Connection,
    query: &str,
    values: &[&dyn rusqlite::ToSql],
) -> rusqlite::Result<i64> {
    conn.query_row(query, values, |row| row.get(0))
}

impl FileHistory for ProjectDb {
    fn hotspots(
        &self,
        project: ProjectId,
        window: u32,
        limit: u32,
        language: Option<&LanguageId>,
    ) -> Result<Hotspots, CodedError> {
        let language = language.map(ToString::to_string);
        self.read(|conn| {
            load_project(conn, project)?;
            let id = column_int(project.get())?;
            let window_rows = i64::from(window);
            let scans = count_in_window(conn, sql::HOTSPOT_SCANS, &[&id, &window_rows])?;
            let total = count_in_window(conn, sql::HOTSPOT_TOTAL, &[&id, &window_rows, &language])?;
            let files = conn
                .prepare_cached(sql::HOTSPOT_FILES)?
                .query_map(
                    params![id, i64::from(window), i64::from(limit), language],
                    |row| {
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
                    },
                )?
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

    fn scan_changes(
        &self,
        project: ProjectId,
        window: u32,
        language: Option<&LanguageId>,
    ) -> Result<Vec<ScanChange>, CodedError> {
        let language = language.map(ToString::to_string);
        self.read(|conn| {
            load_project(conn, project)?;
            let id = column_int(project.get())?;
            let versions = scan_versions(conn, id)?;
            let mut scans: BTreeMap<(i64, i64), ScanChange> = BTreeMap::new();
            let rows = changed_files(conn, id, window, language.as_deref())?;
            for ChangedFile {
                snapshot,
                created,
                path,
                exists,
                matches,
            } in rows
            {
                let scan = scans
                    .entry((created, snapshot))
                    .or_insert_with(|| ScanChange {
                        snapshot: u64::try_from(snapshot).unwrap_or_default(),
                        created,
                        changed: 0,
                        after_update: versions.get(&snapshot).copied().unwrap_or_default(),
                        paths: Vec::new(),
                    });
                scan.changed += 1;
                if exists && matches {
                    scan.paths.push(path);
                }
            }
            Ok(scans.into_values().collect())
        })
        .map_err(CodedError::from)
    }

    fn first_types(
        &self,
        project: ProjectId,
        paths: &[String],
    ) -> Result<Vec<(String, u64)>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            let id = column_int(project.get())?;
            let mut found = Vec::new();
            for path in paths {
                let first = conn
                    .prepare_cached(sql::FILE_FIRST_TYPE)?
                    .query_row(params![id, path], |row| row.get::<_, Option<i64>>(0))?;
                if let Some(symbol) = first.and_then(|id| u64::try_from(id).ok()) {
                    found.push((path.clone(), symbol));
                }
            }
            Ok(found)
        })
        .map_err(CodedError::from)
    }
}

/// The files that changed in each of the last `window` scans, oldest scan first.
fn changed_files(
    conn: &rusqlite::Connection,
    project: i64,
    window: u32,
    language: Option<&str>,
) -> crate::error::StorageResult<Vec<ChangedFile>> {
    let rows = conn
        .prepare_cached(sql::SCAN_CHANGES)?
        .query_map(params![project, i64::from(window), language], |row| {
            let cols = Cols::new(row);
            Ok(ChangedFile {
                snapshot: cols.take()?,
                created: cols.take()?,
                path: cols.take()?,
                exists: cols.take::<i64>()? != 0,
                matches: cols.take::<i64>()? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// One row of `SCAN_CHANGES`: a file that changed in a scan.
struct ChangedFile {
    snapshot: i64,
    created: i64,
    path: String,
    exists: bool,
    matches: bool,
}

/// Per snapshot id: whether the program version of its scan differs from the scan before it.
/// A scan of unknown version never counts as made after an update.
fn scan_versions(
    conn: &rusqlite::Connection,
    project: i64,
) -> crate::error::StorageResult<HashMap<i64, bool>> {
    let rows = conn
        .prepare_cached(sql::SCAN_VERSIONS)?
        .query_map(params![project], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, Option<String>>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut before: Option<String> = None;
    let mut after = HashMap::new();
    for (snapshot, version) in rows {
        let changed = matches!((&before, &version), (Some(old), Some(new)) if old != new);
        after.insert(snapshot, changed);
        if version.is_some() {
            before = version;
        }
    }
    Ok(after)
}
