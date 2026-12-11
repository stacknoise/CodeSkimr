//! Members that are written apart from their type are linked to the type (issue #1320).
//!
//! A pack links the members of a block without a symbol (`CLASS c IMPLEMENTATION`, a Rust `impl`)
//! to the type of the same file. If the type is declared in another file, the parser only knows its
//! name: the members carry the qualified name `pkg::type=>member`, but the module of their file as
//! parent. Here, where the snapshot holds all files, the type is found by that name. The rows of
//! the symbols are shared by every snapshot that holds their file, so the link is stored with the
//! snapshot (`member_links`) and the view `symbols` shows it as the parent; another snapshot, in
//! which the file of the type may be missing, is not touched. A name that more than one type bears
//! links nothing.

use std::collections::HashMap;

use codeskimr_domain::MetricKind;
use rusqlite::{Connection, params};

use crate::codec::{Cols, json_labels};
use crate::consts::{APART_MEMBER_KINDS, MEMBER_SEPARATOR_MAX, TYPE_KINDS};
use crate::error::StorageResult;
use crate::sql;

/// The id of the type that is the only one of its qualified name, or `None` for more than one.
type Types = HashMap<String, Option<i64>>;

/// Links the members of the snapshot to the type their qualified name names, where their parent
/// is no type. Starts from no links, so a run is the same as the one before.
pub fn link(conn: &Connection, snapshot: i64) -> StorageResult<()> {
    conn.execute(sql::MEMBER_LINKS_DELETE, params![snapshot])?;
    let types = types_of(conn, snapshot)?;
    if types.is_empty() {
        return Ok(());
    }
    let members = json_labels(APART_MEMBER_KINDS.iter().map(|kind| kind.label()));
    let type_kinds = json_labels(TYPE_KINDS.iter().map(|kind| kind.label()));
    let mut candidates = conn.prepare_cached(sql::MEMBER_CANDIDATES)?;
    let mut insert = conn.prepare_cached(sql::MEMBER_LINK_INSERT)?;
    let mut rows = candidates.query(params![snapshot, members, type_kinds])?;
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let (id, name, qualified): (i64, String, String) =
            (cols.take()?, cols.take()?, cols.take()?);
        if let Some(owner) = owner_of(&types, &qualified, &name) {
            insert.execute(params![snapshot, id, owner])?;
        }
    }
    Ok(())
}

/// Counts the members of the linked types again in `type_summary`, which the rebuild of the
/// summary reads from the shared rows. Runs after that rebuild.
pub fn summarise(conn: &Connection, snapshot: i64) -> StorageResult<()> {
    conn.execute(
        sql::TYPE_SUMMARY_LINKED,
        params![snapshot, MetricKind::CyclomaticComplexity.label()],
    )?;
    Ok(())
}

/// The only type that stands in front of the member `name` in `qualified`, with a separator of at
/// most `MEMBER_SEPARATOR_MAX` characters between them.
fn owner_of(types: &Types, qualified: &str, name: &str) -> Option<i64> {
    let before = qualified.strip_suffix(name)?;
    let ends: Vec<usize> = before.char_indices().map(|(at, _)| at).collect();
    (1..=MEMBER_SEPARATOR_MAX)
        .filter_map(|width| ends.len().checked_sub(width).and_then(|at| ends.get(at)))
        .filter_map(|at| before.get(..*at))
        .find_map(|owner| types.get(owner).copied())
        .flatten()
}

fn types_of(conn: &Connection, snapshot: i64) -> StorageResult<Types> {
    let kinds = json_labels(TYPE_KINDS.iter().map(|kind| kind.label()));
    let mut statement = conn.prepare_cached(sql::TYPE_NAMES)?;
    let mut types = Types::new();
    let rows = statement.query_map(params![snapshot, kinds], |row| {
        let cols = Cols::new(row);
        Ok((cols.take::<i64>()?, cols.take::<String>()?))
    })?;
    for row in rows {
        let (id, qualified) = row?;
        types
            .entry(qualified)
            .and_modify(|owner| *owner = None)
            .or_insert(Some(id));
    }
    Ok(types)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn types() -> Types {
        let mut types = Types::new();
        types.insert("pkg::zcl_x".to_owned(), Some(1));
        types.insert("pkg::lcl$a".to_owned(), Some(2));
        types.insert("pkg::twice".to_owned(), None);
        types
    }

    #[test]
    fn the_separator_of_the_pack_does_not_matter() {
        assert_eq!(owner_of(&types(), "pkg::zcl_x=>run", "run"), Some(1));
        assert_eq!(owner_of(&types(), "pkg::zcl_x::go", "go"), Some(1));
        assert_eq!(owner_of(&types(), "pkg::zcl_x.go", "go"), Some(1));
    }

    #[test]
    fn a_character_of_the_name_that_is_no_letter_is_kept() {
        assert_eq!(owner_of(&types(), "pkg::lcl$a=>m", "m"), Some(2));
    }

    #[test]
    fn an_unknown_or_ambiguous_type_gives_no_owner() {
        assert_eq!(owner_of(&types(), "pkg::none=>m", "m"), None);
        assert_eq!(owner_of(&types(), "pkg::twice=>m", "m"), None);
    }
}
