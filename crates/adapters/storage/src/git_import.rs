//! Stores the commits that the reader found (ADR 0263, package 2b).
//!
//! The address of an author never reaches the file: it is turned into a keyed hash with the salt
//! of the project, and the pseudonym is taken from the hash. The name is stored only while the
//! display of the project keeps names. Without the salt the hash cannot be matched with an address
//! (a guessed address can, if one has the file, which is why a hash is a pseudonym and not
//! anonymous, ADR 0263 point 12 a).

use std::collections::HashSet;

use codeskimr_domain::{ChangedLines, GitCommitRead, TicketRules};
use rusqlite::{OptionalExtension, Transaction, params};

use crate::consts::{
    GIT_PSEUDONYM_MAX_HEX, GIT_PSEUDONYM_MIN_HEX, GIT_PSEUDONYM_PREFIX, GIT_PSEUDONYM_STEP_HEX,
};
use crate::error::{StorageError, StorageResult};
use crate::sql;

/// The salt of the project as the key of the hash.
pub(crate) fn salt(tx: &Transaction<'_>) -> StorageResult<[u8; blake3::KEY_LEN]> {
    tx.execute(sql::GIT_SALT_ENSURE, [])?;
    let stored: Vec<u8> = tx.query_row(sql::GIT_SALT_SELECT, [], |row| row.get(0))?;
    stored.try_into().map_err(|_| StorageError::OutOfRange)
}

/// The key of an author: the keyed hash of the address, lower case and without blanks.
fn author_key(salt: &[u8; blake3::KEY_LEN], address: &str) -> String {
    let normal = address.trim().to_lowercase();
    blake3::keyed_hash(salt, normal.as_bytes())
        .to_hex()
        .to_string()
}

/// The pseudonym of the author with `key`: a prefix of the key, made longer if another author has
/// the same one, so that two authors never share a pseudonym.
fn pseudonym(tx: &Transaction<'_>, key: &str) -> StorageResult<String> {
    let mut length = GIT_PSEUDONYM_MIN_HEX;
    loop {
        let candidate = format!("{GIT_PSEUDONYM_PREFIX}{}", &key[..length.min(key.len())]);
        let owner: Option<String> = tx
            .query_row(sql::GIT_AUTHOR_BY_PSEUDONYM, params![candidate], |row| {
                row.get(0)
            })
            .optional()?;
        if owner.is_none_or(|found| found == key) || length >= GIT_PSEUDONYM_MAX_HEX {
            return Ok(candidate);
        }
        length += GIT_PSEUDONYM_STEP_HEX;
    }
}

/// Makes sure the author with `email` and `name` is stored and returns the key.
pub(crate) fn ensure_author(
    tx: &Transaction<'_>,
    salt: &[u8; blake3::KEY_LEN],
    (email, name): (&str, &str),
    keep_names: bool,
    known: &mut HashSet<String>,
) -> StorageResult<String> {
    let key = author_key(salt, email);
    let name = (keep_names && !name.is_empty()).then_some(name);
    if known.insert(key.clone()) {
        let name_of_pseudonym = pseudonym(tx, &key)?;
        tx.execute(
            sql::GIT_AUTHOR_INSERT,
            params![key, name_of_pseudonym, name],
        )?;
    }
    if let Some(text) = name {
        tx.execute(sql::GIT_AUTHOR_NAME_FILL, params![key, text])?;
    }
    Ok(key)
}

/// Stores the files a new commit changed, with their lines, and the tickets of its subject.
fn store_changes(
    tx: &Transaction<'_>,
    hash: &str,
    commit: &GitCommitRead,
    rules: &TicketRules,
) -> StorageResult<()> {
    for file in &commit.files {
        let ranges = (!file.ranges.is_empty()).then(|| ChangedLines::list_text(&file.ranges));
        tx.execute(
            sql::GIT_CHANGE_INSERT,
            params![hash, file.path, file.added, file.removed, ranges],
        )?;
    }
    for found in rules.found(&commit.subject) {
        tx.execute(
            sql::GIT_TICKET_INSERT,
            params![hash, found.ticket, found.pattern],
        )?;
    }
    Ok(())
}

/// Stores `commits`; returns how many were new.
pub(crate) fn import(
    tx: &Transaction<'_>,
    commits: &[GitCommitRead],
    keep_names: bool,
    rules: &TicketRules,
) -> StorageResult<u64> {
    let salt = salt(tx)?;
    let mut known = HashSet::new();
    let mut added: u64 = 0;
    for commit in commits {
        let identity = (commit.author_email.as_str(), commit.author_name.as_str());
        let key = ensure_author(tx, &salt, identity, keep_names, &mut known)?;
        let hash = commit.hash.as_str();
        let new = tx.execute(
            sql::GIT_COMMIT_INSERT,
            params![hash, commit.committed, key, commit.subject],
        )?;
        if new > 0 {
            added += 1;
            store_changes(tx, hash, commit, rules)?;
        }
    }
    Ok(added)
}
