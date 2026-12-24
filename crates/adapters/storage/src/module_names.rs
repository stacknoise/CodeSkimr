//! The names under which modules take part in layers and the namespace graph (ADR 0287).
//!
//! A snapshot whose naming rules list packages names the symbols inside a file after the package
//! (`shop_domain::access::Permission`), but keeps the path of the file in the name of the module
//! symbol itself (`crates::domain::src::access`), because the namespace symbol of the same module
//! already carries the short name. Layers and the graph must see the module under the name its
//! members have, or the imports that start at the module would belong to no layer.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use crate::consts::{NAME_UNDERSCORE, NAMING_PACKAGES_MARK};
use crate::error::StorageResult;
use crate::sql;

/// Whether the naming rules of the snapshot list packages, so that module names differ from the
/// names of what is inside them.
pub(crate) fn names_from_packages(conn: &Connection, snapshot: i64) -> StorageResult<bool> {
    Ok(naming_rules(conn, snapshot)?.is_some_and(|rules| rules.contains(NAMING_PACKAGES_MARK)))
}

/// The naming rules the snapshot was scanned with, if they were recorded.
pub(crate) fn naming_rules(conn: &Connection, snapshot: i64) -> StorageResult<Option<String>> {
    let rules = conn
        .prepare_cached(sql::SNAPSHOT_NAMING_OF)?
        .query_row(params![snapshot], |row| row.get::<_, Option<String>>(0))
        .optional()?;
    Ok(rules.flatten())
}

/// What the names inside a module start with, if that is not the name of the module itself: the
/// qualified name of a symbol inside it without that symbol's own name and the separator before
/// it. `inner` is that symbol as (qualified name, simple name).
pub(crate) fn member_scope(qualified: &str, inner: Option<(&str, &str)>) -> Option<String> {
    let (inner_qualified, inner_name) = inner?;
    let before = inner_qualified.strip_suffix(inner_name)?;
    let scope = before.trim_end_matches(|c: char| !c.is_alphanumeric() && c != NAME_UNDERSCORE);
    (!scope.is_empty() && scope != qualified).then(|| scope.to_owned())
}

/// The name of a module for layers and the graph: its member scope where the snapshot names from
/// packages, otherwise its own name.
pub(crate) fn listed_name(
    from_packages: bool,
    qualified: String,
    inner: Option<(&str, &str)>,
) -> String {
    if !from_packages {
        return qualified;
    }
    member_scope(&qualified, inner).unwrap_or(qualified)
}

/// The new names of the modules of one snapshot, for the places that read names with a reference
/// (ADR 0287). Empty for a snapshot that is not named from packages.
pub(crate) struct ModuleRenames(HashMap<String, String>);

impl ModuleRenames {
    /// The modules of the snapshot whose listed name differs from their own.
    pub(crate) fn load(conn: &Connection, snapshot: i64) -> StorageResult<Self> {
        let mut renames = HashMap::new();
        if names_from_packages(conn, snapshot)? {
            let mut statement = conn.prepare_cached(sql::MODULE_MEMBER_SCOPES)?;
            let rows = statement.query_map(params![snapshot], |row| {
                <(String, String, String)>::try_from(row)
            })?;
            for row in rows {
                let (qualified, inner, inner_name) = row?;
                if let Some(scope) = member_scope(&qualified, Some((&inner, &inner_name))) {
                    renames.insert(qualified, scope);
                }
            }
        }
        Ok(Self(renames))
    }

    /// The listed name of a symbol name: that of a module renamed, else the name itself.
    pub(crate) fn of(&self, name: String) -> String {
        self.0.get(&name).cloned().unwrap_or(name)
    }
}
