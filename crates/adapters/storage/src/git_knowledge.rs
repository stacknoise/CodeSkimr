//! The stored knowledge distribution per module (ADR 0263, package 5).
//!
//! A person is stored as a key of `git_authors`, never as a name here. What leaves the store names a
//! person by a key that belongs to one module, so the lines of a person cannot be added up over the
//! modules, and the key matches no pseudonym of a commit. With the display "Off" no person is
//! stored; the sums, the lines of nobody and the bus factor of a module are.

use std::collections::{BTreeMap, HashMap, HashSet};

use codeskimr_domain::{
    CommitHash, KnowledgeModuleRead, KnowledgeRead, StoredAuthor, StoredHolder, StoredKnowledge,
    StoredKnowledgeModule, bus_factor, names_persons,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::codec::{Cols, small_from};
use crate::consts::{GIT_KNOWLEDGE_KEY_HEX, GIT_KNOWLEDGE_KEY_PREFIX, GIT_KNOWLEDGE_KEY_SEPARATOR};
use crate::error::{StorageError, StorageResult};
use crate::git_import::{ensure_author, salt};
use crate::sql;

/// Stores `read` in place of an older reading, at time `now`. `persons` says whether person rows
/// are stored (the display is not "Off") and `keep_names` whether names are kept.
pub(crate) fn store_knowledge(
    tx: &Transaction<'_>,
    read: &KnowledgeRead,
    (persons, keep_names): (bool, bool),
    now: i64,
) -> StorageResult<()> {
    for statement in sql::GIT_KNOWLEDGE_DELETE_ALL {
        tx.execute(statement, [])?;
    }
    tx.execute(
        sql::GIT_KNOWLEDGE_STATE_INSERT,
        params![
            read.head.as_str(),
            read.depth_months.unwrap_or_default(),
            now,
            read.partial,
            read.files_left_out
        ],
    )?;
    let salt = salt(tx)?;
    let mut known = HashSet::new();
    for module in &read.modules {
        store_module(tx, module, (&salt, persons, keep_names), &mut known)?;
    }
    Ok(())
}

fn store_module(
    tx: &Transaction<'_>,
    module: &KnowledgeModuleRead,
    (salt, persons, keep_names): (&[u8; blake3::KEY_LEN], bool, bool),
    known: &mut HashSet<String>,
) -> StorageResult<()> {
    let held: Vec<u32> = module.holders.iter().map(|holder| holder.lines).collect();
    let held_total: u32 = held.iter().sum();
    tx.execute(
        sql::GIT_KNOWLEDGE_MODULE_INSERT,
        params![
            module.name,
            module.lines,
            module.files,
            module.files_left_out,
            module.lines.saturating_sub(held_total),
            bus_factor(module.lines, &held)
        ],
    )?;
    if !persons || !names_persons(module.lines) {
        return Ok(());
    }
    let mut by_key: BTreeMap<String, u32> = BTreeMap::new();
    for holder in &module.holders {
        let identity = (holder.author.email.as_str(), holder.author.name.as_str());
        let key = ensure_author(tx, salt, identity, keep_names, known)?;
        *by_key.entry(key).or_default() += holder.lines;
    }
    for (key, lines) in by_key {
        tx.execute(
            sql::GIT_KNOWLEDGE_PERSON_INSERT,
            params![module.name, key, lines],
        )?;
    }
    Ok(())
}

/// The key of the person with the author key `author` in the module `module`: a prefix of the
/// keyed hash over both, so it is another one in every module and not the pseudonym of the
/// commits.
fn module_key(salt: &[u8; blake3::KEY_LEN], author: &str, module: &str) -> String {
    let mut hasher = blake3::Hasher::new_keyed(salt);
    hasher.update(author.as_bytes());
    hasher.update(&[GIT_KNOWLEDGE_KEY_SEPARATOR]);
    hasher.update(module.as_bytes());
    let hex = hasher.finalize().to_hex();
    format!(
        "{GIT_KNOWLEDGE_KEY_PREFIX}{}",
        &hex[..GIT_KNOWLEDGE_KEY_HEX]
    )
}

/// The columns of a module row, as stored.
struct RawModule {
    name: String,
    lines: i64,
    files: i64,
    left_out: i64,
    nobody: i64,
    bus_factor: Option<i64>,
}

impl RawModule {
    fn stored(self, persons: Vec<StoredHolder>) -> StorageResult<StoredKnowledgeModule> {
        Ok(StoredKnowledgeModule {
            name: self.name,
            lines: small_from(self.lines)?,
            files: small_from(self.files)?,
            files_left_out: small_from(self.left_out)?,
            nobody_lines: small_from(self.nobody)?,
            bus_factor: self.bus_factor.map(small_from).transpose()?,
            persons,
        })
    }
}

/// One row of the stored persons: module, key, name and lines.
fn person_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<(String, String, Option<String>, i64)> {
    let cols = Cols::new(row);
    Ok((cols.take()?, cols.take()?, cols.take()?, cols.take()?))
}

/// The stored persons of every module, by module name, in the order of their lines and key.
fn persons_by_module(conn: &Connection) -> StorageResult<HashMap<String, Vec<StoredHolder>>> {
    let key: Vec<u8> = conn
        .query_row(sql::GIT_SALT_SELECT, [], |row| row.get(0))
        .optional()?
        .unwrap_or_default();
    let salt: [u8; blake3::KEY_LEN] = key.try_into().map_err(|_| StorageError::OutOfRange)?;
    let mut statement = conn.prepare_cached(sql::GIT_KNOWLEDGE_PERSONS_SELECT)?;
    let rows = statement.query_map([], person_row)?;
    let mut by_module: HashMap<String, Vec<StoredHolder>> = HashMap::new();
    for row in rows {
        let (module, author, name, lines) = row?;
        let pseudonym = module_key(&salt, &author, &module);
        by_module.entry(module).or_default().push(StoredHolder {
            author: StoredAuthor { pseudonym, name },
            lines: small_from(lines)?,
        });
    }
    for persons in by_module.values_mut() {
        persons.sort_by(|left, right| {
            right
                .lines
                .cmp(&left.lines)
                .then_with(|| left.author.pseudonym.cmp(&right.author.pseudonym))
        });
    }
    Ok(by_module)
}

/// The modules with their persons, by name.
fn modules(conn: &Connection) -> StorageResult<Vec<StoredKnowledgeModule>> {
    let mut persons = persons_by_module(conn)?;
    let mut statement = conn.prepare_cached(sql::GIT_KNOWLEDGE_MODULES_SELECT)?;
    let rows = statement.query_map([], |row| {
        let cols = Cols::new(row);
        Ok(RawModule {
            name: cols.take()?,
            lines: cols.take()?,
            files: cols.take()?,
            left_out: cols.take()?,
            nobody: cols.take()?,
            bus_factor: cols.take()?,
        })
    })?;
    let mut found = Vec::new();
    for row in rows {
        let raw = row?;
        let people = persons.remove(&raw.name).unwrap_or_default();
        found.push(raw.stored(people)?);
    }
    Ok(found)
}

/// The columns of the state row, as stored.
struct RawState {
    head: String,
    depth: i64,
    computed: i64,
    partial: bool,
    left_out: i64,
}

/// The stored knowledge distribution, if one was read.
pub(crate) fn knowledge(conn: &Connection) -> StorageResult<Option<StoredKnowledge>> {
    let state = conn
        .query_row(sql::GIT_KNOWLEDGE_STATE_SELECT, [], |row| {
            let cols = Cols::new(row);
            Ok(RawState {
                head: cols.take()?,
                depth: cols.take()?,
                computed: cols.take()?,
                partial: cols.take()?,
                left_out: cols.take()?,
            })
        })
        .optional()?;
    let Some(state) = state else {
        return Ok(None);
    };
    Ok(Some(StoredKnowledge {
        head: CommitHash::new(state.head)?,
        depth_months: u32::try_from(state.depth).ok().filter(|months| *months > 0),
        computed: state.computed,
        partial: state.partial,
        files_left_out: small_from(state.left_out)?,
        modules: modules(conn)?,
    }))
}
