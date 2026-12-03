//! The `ProjectCatalog` port: the project list with what the newest snapshot says.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    Compaction, DatabaseSizes, FreeSpace, LanguageShare, LeftOut, ProjectCatalog, ProjectOverview,
    ScanWarning, SpaceUse, SyntaxErrorFile, SyntaxErrorSymbol,
};
use codeskimr_codes::ErrorCode;
use std::collections::HashMap;

use codeskimr_domain::{LanguageId, Project, ProjectId, RelativePath, SnapshotId};
use rusqlite::{Connection, params};

use crate::codec::{Cols, column_int, id_from, json_labels, rows_of_snapshot, small_from};
use crate::consts::{CONTAINER_KINDS, PRAGMA_FREELIST_COUNT, PRAGMA_PAGE_SIZE};
use crate::error::StorageResult;
use crate::headers::latest_snapshot;
use crate::projects::{load_project, load_project_any};
use crate::sql;
use crate::store::ProjectDb;
use crate::syntax_problems;

fn project_ids(conn: &Connection) -> StorageResult<Vec<ProjectId>> {
    let mut statement = conn.prepare_cached(sql::PROJECT_IDS)?;
    let rows = statement.query_map([], |row| row.get::<_, i64>(0))?;
    let mut ids = Vec::new();
    for row in rows {
        ids.push(ProjectId::new(id_from(row?)?));
    }
    Ok(ids)
}

pub(crate) fn languages(
    conn: &Connection,
    snapshot: SnapshotId,
) -> StorageResult<Vec<LanguageShare>> {
    // The symbols are counted in one pass over the symbols of the snapshot, not once per language.
    let symbols: HashMap<String, i64> =
        rows_of_snapshot(conn, sql::LANGUAGE_SYMBOLS, snapshot, |cols| {
            Ok((cols.take::<String>()?, cols.take::<i64>()?))
        })?
        .into_iter()
        .collect();
    let rows = rows_of_snapshot(conn, sql::LANGUAGE_SHARES, snapshot, |cols| {
        Ok((
            cols.take::<String>()?,
            cols.take::<i64>()?,
            cols.take::<i64>()?,
        ))
    })?;
    let times: HashMap<String, i64> = rows_of_snapshot(conn, sql::PARSE_TIMES, snapshot, |cols| {
        Ok((cols.take::<String>()?, cols.take::<i64>()?))
    })?
    .into_iter()
    .collect();
    let mut shares = Vec::new();
    for (language, files, loc) in rows {
        shares.push(LanguageShare {
            parse_micros: times
                .get(&language)
                .map(|micros| u64::try_from(*micros).unwrap_or_default()),
            symbols: small_from(symbols.get(&language).copied().unwrap_or_default())?,
            language: LanguageId::new(language)?,
            files: small_from(files)?,
            loc: small_from(loc)?,
        });
    }
    Ok(shares)
}

/// The warnings of the scan that wrote `snapshot`. A code that this version does not know any more
/// is left out.
pub(crate) fn warnings(conn: &Connection, snapshot: SnapshotId) -> StorageResult<Vec<ScanWarning>> {
    let rows = rows_of_snapshot(conn, sql::WARNINGS, snapshot, |cols| {
        Ok((cols.take::<String>()?, cols.take::<i64>()?))
    })?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, count)| {
            let code = ErrorCode::ALL
                .iter()
                .copied()
                .find(|code| code.id() == id)?;
            Some(ScanWarning {
                code,
                count: u64::try_from(count).unwrap_or_default(),
                detail: None,
            })
        })
        .collect())
}

/// The files the scan that wrote `snapshot` left out by name. A path or a code that this version
/// does not know any more is left out.
pub(crate) fn left_out(conn: &Connection, snapshot: SnapshotId) -> StorageResult<Vec<LeftOut>> {
    let rows = rows_of_snapshot(conn, sql::LEFT_OUT, snapshot, |cols| {
        Ok((
            cols.take::<String>()?,
            cols.take::<String>()?,
            cols.take::<bool>()?,
        ))
    })?;
    Ok(rows
        .into_iter()
        .filter_map(|(path, id, kept)| {
            let code = ErrorCode::ALL
                .iter()
                .copied()
                .find(|code| code.id() == id)?;
            let path = RelativePath::new(path).ok()?;
            Some(LeftOut { path, code, kept })
        })
        .collect())
}

/// The files of `snapshot` that were read with syntax errors. A path or language that this version
/// does not know any more is left out.
fn syntax_error_files(
    conn: &Connection,
    snapshot: SnapshotId,
) -> StorageResult<Vec<SyntaxErrorFile>> {
    let skipped = json_labels(CONTAINER_KINDS.iter().map(|kind| kind.label()));
    let mut statement = conn.prepare_cached(sql::SYNTAX_ERROR_FILES)?;
    let rows = statement
        .query_map(params![column_int(snapshot.get())?, skipped], |row| {
            let cols = Cols::new(row);
            let file = cols.take::<i64>()?;
            let place = (cols.take::<String>()?, cols.take::<String>()?);
            let loc = cols.take::<i64>()?;
            let id = cols.take::<Option<i64>>()?;
            let name = cols.take::<Option<String>>()?;
            let kind = cols.take::<Option<String>>()?;
            let symbol = match (id, name, kind) {
                (Some(id), Some(name), Some(kind)) => u64::try_from(id)
                    .ok()
                    .map(|id| SyntaxErrorSymbol { id, name, kind }),
                _ => None,
            };
            Ok((file, place, loc, symbol))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut problems = syntax_problems::load(conn, snapshot)?;
    let mut files = Vec::new();
    for (file, (path, language), loc, symbol) in rows {
        let (Ok(path), Ok(language)) = (RelativePath::new(path), LanguageId::new(language)) else {
            continue;
        };
        files.push(SyntaxErrorFile {
            path,
            language,
            loc: small_from(loc)?,
            symbol,
            problems: problems.remove(&file).unwrap_or_default(),
        });
    }
    Ok(files)
}

fn syntax_error_files_of(conn: &Connection, id: ProjectId) -> StorageResult<Vec<SyntaxErrorFile>> {
    load_project(conn, id)?;
    latest_snapshot(conn, id)?.map_or_else(
        || Ok(Vec::new()),
        |snapshot| syntax_error_files(conn, snapshot.id),
    )
}

/// The room of every table and index of the file, and of the pages nothing uses.
fn database_sizes_of(conn: &Connection, id: ProjectId) -> StorageResult<DatabaseSizes> {
    load_project(conn, id)?;
    let page_bytes: i64 = conn.pragma_query_value(None, PRAGMA_PAGE_SIZE, |row| row.get(0))?;
    let free_pages: i64 = conn.pragma_query_value(None, PRAGMA_FREELIST_COUNT, |row| row.get(0))?;
    let mut statement = conn.prepare_cached(sql::DATABASE_SIZES)?;
    let entries = statement
        .query_map([], |row| {
            let cols = Cols::new(row);
            Ok((
                (
                    cols.take::<String>()?,
                    cols.take::<String>()?,
                    cols.take::<String>()?,
                ),
                (
                    cols.take::<i64>()?,
                    cols.take::<i64>()?,
                    cols.take::<i64>()?,
                ),
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(DatabaseSizes {
        page_bytes: id_from(page_bytes)?,
        free_bytes: id_from(page_bytes.saturating_mul(free_pages))?,
        entries: entries
            .into_iter()
            .map(|((name, kind, table), (bytes, unused, cells))| {
                Ok(SpaceUse {
                    name,
                    kind,
                    table,
                    bytes: id_from(bytes)?,
                    unused_bytes: id_from(unused)?,
                    cells: id_from(cells)?,
                })
            })
            .collect::<StorageResult<Vec<_>>>()?,
    })
}

/// A project whose removal has begun: no data to show.
fn removed_overview(project: Project) -> ProjectOverview {
    ProjectOverview {
        project,
        latest: None,
        types: u32::default(),
        languages: Vec::new(),
        warnings: Vec::new(),
        left_out: Vec::new(),
        removing: true,
        database: None,
    }
}

fn overview(conn: &Connection, id: ProjectId) -> StorageResult<ProjectOverview> {
    let removing: i64 = conn.query_row(
        sql::PROJECT_REMOVING,
        params![column_int(id.get())?],
        |row| row.get(0),
    )?;
    if removing != 0 {
        return Ok(removed_overview(load_project_any(conn, id)?));
    }
    let project = load_project(conn, id)?;
    let latest = latest_snapshot(conn, id)?;
    let (types, languages, (warnings, left_out)) = match &latest {
        Some(snapshot) => {
            let raw = column_int(snapshot.id.get())?;
            let types: i64 = conn.query_row(sql::TYPE_COUNT, params![raw], |row| row.get(0))?;
            (
                small_from(types)?,
                languages(conn, snapshot.id)?,
                (warnings(conn, snapshot.id)?, left_out(conn, snapshot.id)?),
            )
        }
        None => (u32::default(), Vec::new(), (Vec::new(), Vec::new())),
    };
    Ok(ProjectOverview {
        project,
        latest,
        types,
        languages,
        warnings,
        left_out,
        removing: false,
        database: None,
    })
}

fn languages_of(conn: &Connection, id: ProjectId) -> StorageResult<Vec<LanguageShare>> {
    load_project(conn, id)?;
    latest_snapshot(conn, id)?
        .map_or_else(|| Ok(Vec::new()), |snapshot| languages(conn, snapshot.id))
}

impl ProjectCatalog for ProjectDb {
    fn languages(&self, project: ProjectId) -> Result<Vec<LanguageShare>, CodedError> {
        self.read(|conn| languages_of(conn, project))
            .map_err(CodedError::from)
    }

    fn syntax_error_files(&self, project: ProjectId) -> Result<Vec<SyntaxErrorFile>, CodedError> {
        self.read(|conn| syntax_error_files_of(conn, project))
            .map_err(CodedError::from)
    }

    fn database_sizes(&self, project: ProjectId) -> Result<DatabaseSizes, CodedError> {
        // It reads every page, so it runs apart and holds up neither a scan nor other queries.
        self.read_apart(|conn| database_sizes_of(conn, project))
            .map_err(CodedError::from)
    }

    fn compact(
        &self,
        project: ProjectId,
        free_space: FreeSpace<'_>,
    ) -> Result<Compaction, CodedError> {
        self.read(|conn| load_project(conn, project).map(|_| ()))
            .map_err(CodedError::from)?;
        let available = match self.file_path() {
            Some(path) => {
                free_space(path).map_err(|_| CodedError::new(ErrorCode::DatabaseFailed))?
            }
            None => u64::MAX,
        };
        self.compact_file(available).map_err(CodedError::from)
    }

    fn overviews(&self) -> Result<Vec<ProjectOverview>, CodedError> {
        // One read transaction, so that a scan committed meanwhile cannot split the list.
        self.read_apart(|conn| {
            project_ids(conn)?
                .into_iter()
                .map(|id| overview(conn, id))
                .collect()
        })
        .map_err(CodedError::from)
    }
}
