//! Carrying the names that annotations, instructions and the items of reviews point at over to the names of a scan that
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
/// returns how many it changed and how many it left because the new name was taken. `update` takes the new name and the id. A row that would clash
/// with another one keeps its old name.
fn rewrite(
    conn: &Connection,
    (select, bind): (&str, impl rusqlite::Params),
    update: &str,
    migration: &NameMigration,
    skip_kind: &[&str],
) -> StorageResult<(usize, usize)> {
    let mut statement = conn.prepare_cached(select)?;
    let rows = statement
        .query_map(bind, |row| <(i64, String, String)>::try_from(row))?
        .collect::<Result<Vec<_>, _>>()?;
    let (mut changed, mut wanted) = (0, 0);
    for (id, kind, name) in rows {
        let Some(new) = skip_kind
            .iter()
            .all(|skipped| *skipped != kind)
            .then(|| migration.map(&name))
            .flatten()
        else {
            continue;
        };
        wanted += 1;
        changed += conn.execute(update, params![new, id])?;
    }
    Ok((changed, wanted - changed))
}

/// Rewrites the names of the annotations, the review items and the instructions, and logs how
/// many were carried over and how many kept their name.
fn rewrite_all(conn: &Connection, project: i64, migration: &NameMigration) -> StorageResult<()> {
    let (annotations, annotations_kept) = rewrite(
        conn,
        (sql::ANNOTATION_NAMES, params![project]),
        sql::ANNOTATION_RENAME,
        migration,
        &[SymbolKind::Module.label()],
    )?;
    let (instructions, instructions_kept) = rewrite(
        conn,
        (sql::INSTRUCTION_NAMES, params![]),
        sql::INSTRUCTION_RENAME,
        migration,
        &[],
    )?;
    let (review_items, review_items_kept) = rewrite(
        conn,
        (sql::REVIEW_ITEM_NAMES, params![project]),
        sql::REVIEW_ITEM_RENAME,
        migration,
        &[SymbolKind::Module.label()],
    )?;
    tracing::info!(
        event = LOG_NAMES_CARRIED_OVER,
        annotations,
        annotations_kept,
        instructions,
        instructions_kept,
        review_items,
        review_items_kept
    );
    Ok(())
}

/// Rewrites the annotations of the project, the symbol items of its reviews and the instructions
/// about a symbol or a module (the database file of a project holds the instructions of that
/// project only), if the scan with `rules` is the first one that names symbols after packages. The
/// module symbol of a file keeps its name, so annotations and review items on one are left as
/// they are.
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
    rewrite_all(conn, project, &migration)?;
    Ok(())
}
