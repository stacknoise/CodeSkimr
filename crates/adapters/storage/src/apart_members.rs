//! Members that are written apart from their type get the type as parent (issue #1320).
//!
//! A pack links the members of a block without a symbol (`CLASS c IMPLEMENTATION`, a Rust `impl`)
//! to the type of the same file. If the type is declared in another file, the parser only knows its
//! name: the members carry the qualified name `pkg::type=>member`, but the module of their file as
//! parent. Here, where the snapshot holds all files, the type is found by that name and becomes the
//! parent, so the tree of the explorer and the member counts show them where they belong. A name
//! that more than one type bears is left as it is.

use std::collections::{HashMap, HashSet};

use codeskimr_domain::SymbolKind;
use rusqlite::{Connection, params};

use crate::codec::json_labels;
use crate::consts::{APART_MEMBER_KINDS, NAME_JOINER, TYPE_KINDS};
use crate::error::StorageResult;
use crate::sql;

/// The id of the type that is the only one of its qualified name, or `None`.
#[derive(Clone, Copy)]
enum Owner {
    One(i64),
    Many,
}

/// A member as stored: id, simple name, qualified name, parent.
type Candidate = (i64, String, String, Option<i64>);

/// Gives the members of the snapshot the type their qualified name names as parent, where they
/// have another one.
pub fn link(conn: &Connection, snapshot: i64) -> StorageResult<()> {
    let types = types_of(conn, snapshot)?;
    if types.is_empty() {
        return Ok(());
    }
    let type_ids: HashSet<i64> = types
        .values()
        .filter_map(|owner| match owner {
            Owner::One(id) => Some(*id),
            Owner::Many => None,
        })
        .collect();
    let mut set = conn.prepare_cached(sql::SYMBOL_SET_PARENT)?;
    for (id, name, qualified, parent) in candidates(conn, snapshot)? {
        let Some(Owner::One(owner)) = owner_name(&qualified, &name).and_then(|n| types.get(n))
        else {
            continue;
        };
        let is_known = parent.is_some_and(|parent| type_ids.contains(&parent));
        if parent != Some(*owner) && !is_known {
            set.execute(params![owner, id])?;
        }
    }
    Ok(())
}

/// The qualified name of the type in front of the member `name`: `qualified` without `name` and
/// without the separator before it.
fn owner_name<'a>(qualified: &'a str, name: &str) -> Option<&'a str> {
    qualified
        .strip_suffix(name)
        .map(|before| before.trim_end_matches(|c: char| !(c.is_alphanumeric() || c == NAME_JOINER)))
        .filter(|owner| !owner.is_empty())
}

fn types_of(conn: &Connection, snapshot: i64) -> StorageResult<HashMap<String, Owner>> {
    let kinds = json_labels(TYPE_KINDS.iter().map(|kind| kind.label()));
    let mut statement = conn.prepare_cached(sql::TYPE_NAMES)?;
    let mut types: HashMap<String, Owner> = HashMap::new();
    let rows = statement.query_map(params![snapshot, kinds], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (id, qualified) = row?;
        types
            .entry(qualified)
            .and_modify(|owner| *owner = Owner::Many)
            .or_insert(Owner::One(id));
    }
    Ok(types)
}

fn candidates(conn: &Connection, snapshot: i64) -> StorageResult<Vec<Candidate>> {
    let kinds = json_labels(
        APART_MEMBER_KINDS
            .iter()
            .map(|kind: &SymbolKind| kind.label()),
    );
    let mut statement = conn.prepare_cached(sql::MEMBER_CANDIDATES)?;
    let rows = statement.query_map(params![snapshot, kinds], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })?;
    let mut found = Vec::new();
    for row in rows {
        found.push(row?);
    }
    Ok(found)
}
