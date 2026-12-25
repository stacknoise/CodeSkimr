//! The ticket patterns and the link template of the Git history, and the new reading of the
//! tickets when they change (ADR 0263, package 3b).

use codeskimr_domain::{GitTicketSettings, TicketRules};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::consts::TICKET_PATTERN_SEPARATOR;
use crate::error::StorageResult;
use crate::sql;

/// The stored settings; the default ones if the owner never chose.
pub(crate) fn load(conn: &Connection) -> StorageResult<GitTicketSettings> {
    let stored: Option<(String, String)> = conn
        .query_row(sql::GIT_TICKET_SETTINGS_SELECT, [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?;
    Ok(
        stored.map_or_else(GitTicketSettings::default, |(patterns, link)| {
            GitTicketSettings {
                patterns: patterns
                    .split(TICKET_PATTERN_SEPARATOR)
                    .filter(|pattern| !pattern.is_empty())
                    .map(str::to_owned)
                    .collect(),
                link,
            }
        }),
    )
}

/// The rules that apply now; a stored setting that is not valid any more falls back to the
/// built-in rule.
pub(crate) fn rules(conn: &Connection) -> StorageResult<TicketRules> {
    Ok(load(conn)?.rules().unwrap_or_default())
}

/// Stores the settings and reads the tickets of every stored commit anew from its subject.
pub(crate) fn save(
    tx: &Transaction<'_>,
    settings: &GitTicketSettings,
    rules: &TicketRules,
) -> StorageResult<()> {
    let patterns = settings
        .patterns
        .join(&TICKET_PATTERN_SEPARATOR.to_string());
    tx.execute(
        sql::GIT_TICKET_SETTINGS_UPSERT,
        params![patterns, settings.link],
    )?;
    tx.execute(sql::GIT_TICKETS_DELETE, [])?;
    let mut subjects = tx.prepare(sql::GIT_COMMIT_SUBJECTS)?;
    let mut rows = subjects.query([])?;
    while let Some(row) = rows.next()? {
        let (hash, subject): (String, String) = (row.get(0)?, row.get(1)?);
        for found in rules.found(&subject) {
            tx.execute(
                sql::GIT_TICKET_INSERT,
                params![hash, found.ticket, found.pattern],
            )?;
        }
    }
    Ok(())
}
