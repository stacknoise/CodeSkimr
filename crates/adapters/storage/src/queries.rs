//! Queries on the read models.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileHit, ScanEntry, SearchHit};
use codeskimr_domain::{
    LayerEdge, LayerName, ProjectId, QualifiedName, RelativePath, Snapshot, SnapshotId, SymbolId,
    SymbolName,
};
use rusqlite::{Connection, OptionalExtension, params};

use crate::codec::{Cols, column_int, id_from, label_from, small_from};
use crate::consts::{LIKE_ANY, LIKE_ESCAPE, LIKE_ONE, QUALIFIED_SEPARATORS};
use crate::error::StorageResult;
use crate::sql;
use crate::store::ProjectDb;

/// The metric strip of a type: members and the metrics of the type and its members.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeSummary {
    /// Number of direct members.
    pub members: u32,
    /// Lines of code of the type, if measured.
    pub loc: Option<f64>,
    /// Highest cyclomatic complexity among the members, if measured.
    pub max_complexity: Option<f64>,
    /// Maintainability index of the type, if measured.
    pub maintainability: Option<f64>,
}

/// Escapes the wildcards of `LIKE` in `text`.
fn escape_like(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if [LIKE_ESCAPE, LIKE_ANY, LIKE_ONE].contains(&character) {
            out.push(LIKE_ESCAPE);
        }
        out.push(character);
    }
    out
}

/// `LIKE` patterns for a query: every character in order (fuzzy), and the plain prefix.
fn patterns(query: &str) -> (String, String) {
    let mut fuzzy = String::from(LIKE_ANY);
    for character in query.chars() {
        fuzzy.push_str(&escape_like(&character.to_string()));
        fuzzy.push(LIKE_ANY);
    }
    (fuzzy, format!("{}{LIKE_ANY}", escape_like(query)))
}

/// The part of a search text after its last qualified-name separator (`.` or `::`), if it has one.
fn last_name_part(query: &str) -> Option<&str> {
    QUALIFIED_SEPARATORS
        .iter()
        .filter_map(|separator| {
            query
                .rfind(separator)
                .map(|at| (at, &query[at + separator.len()..]))
        })
        .max_by_key(|(at, _)| *at)
        .map(|(_, name)| name)
}

/// The columns of one row of the symbol search, in the order of `sql::SEARCH`.
type SearchRow = (i64, String, String, String, String, Option<i64>);

/// Reads one row of the symbol search.
fn read_search_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SearchRow> {
    let cols = Cols::new(row);
    Ok((
        cols.take::<i64>()?,
        cols.take::<String>()?,
        cols.take::<String>()?,
        cols.take::<String>()?,
        cols.take::<String>()?,
        cols.take::<Option<i64>>()?,
    ))
}

/// Turns a row of the symbol search into a hit.
fn hit_of(row: SearchRow) -> StorageResult<SearchHit> {
    let (symbol, name, qualified, kind, path, parent) = row;
    Ok(SearchHit {
        symbol: SymbolId::new(id_from(symbol)?),
        name: SymbolName::new(name)?,
        qualified_name: QualifiedName::new(qualified)?,
        kind: label_from(&kind)?,
        path: RelativePath::new(path)?,
        parent: parent
            .map(|id| id_from(id).map(SymbolId::new))
            .transpose()?,
    })
}

fn search(
    conn: &Connection,
    snapshot: i64,
    query: &str,
    limit: u32,
) -> StorageResult<Vec<SearchHit>> {
    let query = query.to_ascii_lowercase();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    if let Some(name) = last_name_part(&query) {
        return search_qualified(conn, snapshot, (&query, name), limit);
    }
    let (fuzzy, prefix) = patterns(&query);
    let mut statement = conn.prepare_cached(sql::SEARCH)?;
    let rows = statement.query_map(
        params![snapshot, fuzzy, query, prefix, query, i64::from(limit)],
        read_search_row,
    )?;
    rows.map(|row| hit_of(row?)).collect()
}

/// The search for a query such as `Money.Of`: the part after the last dot ranks the names and the
/// whole query must occur in the qualified name.
fn search_qualified(
    conn: &Connection,
    snapshot: i64,
    (query, name): (&str, &str),
    limit: u32,
) -> StorageResult<Vec<SearchHit>> {
    let (fuzzy, prefix) = patterns(name);
    let mut statement = conn.prepare_cached(sql::SEARCH_QUALIFIED)?;
    let rows = statement.query_map(
        params![snapshot, fuzzy, name, prefix, name, i64::from(limit), query],
        read_search_row,
    )?;
    rows.map(|row| hit_of(row?)).collect()
}

fn search_files(
    conn: &Connection,
    snapshot: i64,
    query: &str,
    limit: u32,
) -> StorageResult<Vec<FileHit>> {
    let query = query.to_lowercase();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let (fuzzy, _) = patterns(&query);
    let mut statement = conn.prepare_cached(sql::SEARCH_FILES)?;
    let rows = statement.query_map(params![snapshot, fuzzy, query, i64::from(limit)], |row| {
        let cols = Cols::new(row);
        Ok((
            cols.take::<String>()?,
            cols.take::<i64>()?,
            cols.take::<i64>()?,
        ))
    })?;
    let mut hits = Vec::new();
    for row in rows {
        let (path, loc, first) = row?;
        hits.push(FileHit {
            path: RelativePath::new(path)?,
            loc: small_from(loc)?,
            first_type: SymbolId::new(id_from(first)?),
        });
    }
    Ok(hits)
}

fn layer_edges(conn: &Connection, snapshot: i64) -> StorageResult<Vec<LayerEdge>> {
    let mut statement = conn.prepare_cached(sql::EDGES)?;
    let rows = statement.query_map(params![snapshot], |row| {
        let cols = Cols::new(row);
        Ok((
            cols.take::<String>()?,
            cols.take::<String>()?,
            cols.take::<i64>()?,
            cols.take::<bool>()?,
            cols.take::<bool>()?,
        ))
    })?;
    let mut edges = Vec::new();
    for row in rows {
        let (from, to, count, violates_layering, in_cycle) = row?;
        edges.push(LayerEdge {
            from: LayerName::new(from)?,
            to: LayerName::new(to)?,
            count: small_from(count)?,
            violates_layering,
            in_cycle,
        });
    }
    Ok(edges)
}

fn type_summary(
    conn: &Connection,
    snapshot: i64,
    symbol: i64,
) -> StorageResult<Option<TypeSummary>> {
    let row = conn
        .query_row(sql::TYPE_SUMMARY, params![snapshot, symbol], |row| {
            let cols = Cols::new(row);
            Ok((
                cols.take::<i64>()?,
                cols.take::<Option<f64>>()?,
                cols.take::<Option<f64>>()?,
                cols.take::<Option<f64>>()?,
            ))
        })
        .optional()?;
    row.map(|(members, loc, max_complexity, maintainability)| {
        Ok(TypeSummary {
            members: small_from(members)?,
            loc,
            max_complexity,
            maintainability,
        })
    })
    .transpose()
}

impl ProjectDb {
    /// Number of references to a symbol, the "Usages" column; zero if nothing refers to it.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn usage_count(&self, snapshot: SnapshotId, symbol: SymbolId) -> Result<u32, CodedError> {
        self.read(|conn| {
            let found: Option<i64> = conn
                .query_row(
                    sql::USAGES_OF,
                    params![column_int(snapshot.get())?, column_int(symbol.get())?],
                    |row| row.get(0),
                )
                .optional()?;
            found.map_or(Ok(u32::default()), small_from)
        })
        .map_err(CodedError::from)
    }

    /// Fuzzy search over the symbol names of a snapshot: the characters of `query` must appear in
    /// the name in that order, case-insensitively. Exact matches come first, then prefix and
    /// substring matches, shorter names before longer ones. Parameters are not indexed.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn search(
        &self,
        snapshot: SnapshotId,
        query: &str,
        limit: u32,
    ) -> Result<Vec<SearchHit>, CodedError> {
        self.read(|conn| search(conn, column_int(snapshot.get())?, query, limit))
            .map_err(CodedError::from)
    }

    /// Fuzzy search over the paths of the files that declare a type: the characters of `query`
    /// must appear in the path in that order, case-insensitively.
    ///
    /// # Errors
    /// A coded `STO` failure.
    // codeskimr: allow CHK-102 hands the arguments to the read of the file search
    pub fn search_files(
        &self,
        snapshot: SnapshotId,
        query: &str,
        limit: u32,
    ) -> Result<Vec<FileHit>, CodedError> {
        self.read(|conn| search_files(conn, column_int(snapshot.get())?, query, limit))
            .map_err(CodedError::from)
    }

    /// The dependency map of a snapshot: references aggregated per pair of layers.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn layer_edges(&self, snapshot: SnapshotId) -> Result<Vec<LayerEdge>, CodedError> {
        self.read(|conn| layer_edges(conn, column_int(snapshot.get())?))
            .map_err(CodedError::from)
    }

    /// The metric strip of a type, `None` for symbols that are not types.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn type_summary(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
    ) -> Result<Option<TypeSummary>, CodedError> {
        self.read(|conn| type_summary(conn, column_int(snapshot.get())?, column_int(symbol.get())?))
            .map_err(CodedError::from)
    }

    /// The newest snapshot of a project, `None` before the first scan.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn latest_snapshot(&self, project: ProjectId) -> Result<Option<Snapshot>, CodedError> {
        self.read(|conn| crate::headers::latest_snapshot(conn, project))
            .map_err(CodedError::from)
    }

    /// The languages of the files of a snapshot, the one with most lines first (ADR 0155).
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn snapshot_languages(
        &self,
        snapshot: SnapshotId,
    ) -> Result<Vec<codeskimr_application::ports::LanguageShare>, CodedError> {
        self.read(|conn| crate::catalog::languages(conn, snapshot))
            .map_err(CodedError::from)
    }

    /// The retained snapshots of a project, newest first (ADR 0097).
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn scan_history(&self, project: ProjectId) -> Result<Vec<ScanEntry>, CodedError> {
        self.read(|conn| crate::scan_log::history(conn, project))
            .map_err(CodedError::from)
    }
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use crate::{migrate, sql};

    /// The plan of the symbol search must not read the wide rows of `search_index` while it ranks
    /// (budget `search_keystroke_ms`): only its name index may be scanned.
    #[test]
    fn the_symbol_search_ranks_over_the_covering_name_index() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate::apply(&mut conn).unwrap();
        let mut statement = conn
            .prepare(&format!("EXPLAIN QUERY PLAN {}", sql::SEARCH))
            .unwrap();
        let plan: Vec<String> = statement
            .query_map(rusqlite::params![1, "%a%", "a", "a%", "a", 20], |row| {
                row.get::<_, String>(3)
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert!(
            plan.iter()
                .any(|step| step.contains("COVERING INDEX search_by_name")),
            "{plan:?}"
        );
    }
}
