//! Carrying the names that annotations and instructions point at over to the names of a scan that
//! names Rust symbols after their package (ADR 0287, decision 5).

use codeskimr_application::name_migration::NameMigration;
use codeskimr_domain::SymbolKind;
use rusqlite::{Connection, OptionalExtension, params};

use crate::consts::LOG_NAMES_CARRIED_OVER;
use crate::error::StorageResult;
use crate::sql;

/// The naming rules of the newest snapshot of the project before `snapshot`: `None` if there is
/// none, an empty record for one written before the rules were stored.
fn rules_before(conn: &Connection, project: i64, snapshot: i64) -> StorageResult<Option<String>> {
    let found: Option<Option<String>> = conn
        .query_row(
            sql::SNAPSHOT_NAMING_BEFORE,
            params![project, snapshot],
            |row| row.get(0),
        )
        .optional()?;
    Ok(found.map(Option::unwrap_or_default))
}

/// Rewrites the names that the rows of `select` hold in their second and third column, and
/// returns how many it changed. `update` takes the new name and the id. A row that would clash
/// with another one keeps its old name.
fn rewrite(
    conn: &Connection,
    (select, bind): (&str, impl rusqlite::Params),
    update: &str,
    migration: &NameMigration,
    skip_kind: &[&str],
) -> StorageResult<usize> {
    let mut statement = conn.prepare_cached(select)?;
    let rows = statement
        .query_map(bind, |row| <(i64, String, String)>::try_from(row))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut changed = 0;
    for (id, kind, name) in rows {
        let Some(new) = skip_kind
            .iter()
            .all(|skipped| *skipped != kind)
            .then(|| migration.map(&name))
            .flatten()
        else {
            continue;
        };
        changed += conn.execute(update, params![new, id])?;
    }
    Ok(changed)
}

/// Rewrites the annotations of every project of the file and the instructions about a symbol or
/// a module, if the scan with `rules` is the first one that names symbols after packages. The
/// module symbol of a file keeps its name, so annotations on one are left as they are.
pub(crate) fn carry_over(
    conn: &Connection,
    project: i64,
    snapshot: i64,
    rules: &str,
) -> StorageResult<()> {
    let previous = rules_before(conn, project, snapshot)?;
    let Some(migration) = NameMigration::between(previous.as_deref(), rules) else {
        return Ok(());
    };
    let annotations = rewrite(
        conn,
        (sql::ANNOTATION_NAMES, params![project]),
        sql::ANNOTATION_RENAME,
        &migration,
        &[SymbolKind::Module.label()],
    )?;
    let instructions = rewrite(
        conn,
        (sql::INSTRUCTION_NAMES, params![]),
        sql::INSTRUCTION_RENAME,
        &migration,
        &[],
    )?;
    tracing::info!(event = LOG_NAMES_CARRIED_OVER, annotations, instructions);
    Ok(())
}
