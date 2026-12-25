//! The settings and the stored data of the Git history: the `GitHistoryStore` port (ADR 0263).
//!
//! Everything that deletes a name or an author is written with [`ProjectDb::write_erasing`], so
//! the text does not stay in the file or in the write-ahead log.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{GitCommitChanges, GitHistoryStore, Hotspots};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AuthorDisplay, GIT_DEPTH_MAX_MONTHS, GitBlameRead, GitCommitRead, GitHistoryCounts,
    GitHistorySettings, GitTicketSettings, KnowledgeRead, LanguageId, ProjectId, StoredBlame,
    StoredCommit, StoredFileCommit, StoredKnowledge, StoredTicket, StoredTicketRanges,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::codec::column_int;
use crate::consts::{
    SETTING_GIT_DEPTH, SETTING_GIT_DISPLAY, SETTING_GIT_ENABLED, SETTING_GIT_NAMES_OUT,
};
use crate::error::StorageResult;
use crate::git_blame::{blame, store_blame};
use crate::git_import::import;
use crate::git_knowledge::{knowledge, store_knowledge};
use crate::git_query::{
    file_commits, git_commit_changes, git_hotspots, ticket_commits, ticket_ranges, tickets,
};
use crate::git_ticket_settings;
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// The number stored under `key`, if there is one.
fn number(conn: &Connection, key: &str) -> StorageResult<Option<i64>> {
    Ok(conn
        .query_row(sql::PROJECT_SETTING_SELECT, params![key], |row| row.get(0))
        .optional()?)
}

fn put(conn: &Connection, key: &str, value: i64) -> StorageResult<()> {
    conn.execute(sql::PROJECT_SETTING_UPSERT, params![key, value])?;
    Ok(())
}

/// The stored depth: 0 is all of the history (`None`), a number in range is that many months, and
/// a value that is neither falls back to `standard`, never to "all".
fn depth_of(stored: i64, standard: Option<u32>) -> Option<u32> {
    match u32::try_from(stored) {
        Ok(0) => None,
        Ok(months) if months <= GIT_DEPTH_MAX_MONTHS => Some(months),
        _ => standard,
    }
}

fn load_settings(conn: &Connection) -> StorageResult<GitHistorySettings> {
    let mut settings = GitHistorySettings::default();
    if let Some(enabled) = number(conn, SETTING_GIT_ENABLED)? {
        settings.enabled = enabled != 0;
    }
    if let Some(months) = number(conn, SETTING_GIT_DEPTH)? {
        settings.depth_months = depth_of(months, settings.depth_months);
    }
    if let Some(shown) = number(conn, SETTING_GIT_DISPLAY)? {
        let found = usize::try_from(shown)
            .ok()
            .and_then(|at| AuthorDisplay::ALL.get(at));
        settings.display = found.copied().unwrap_or(AuthorDisplay::Pseudonym);
    }
    if let Some(names) = number(conn, SETTING_GIT_NAMES_OUT)? {
        settings.names_in_exports = names != 0;
    }
    Ok(settings)
}

fn save_settings(tx: &Transaction<'_>, settings: &GitHistorySettings) -> StorageResult<()> {
    let position = AuthorDisplay::ALL
        .iter()
        .position(|display| *display == settings.display)
        .and_then(|at| u64::try_from(at).ok())
        .unwrap_or_default();
    put(tx, SETTING_GIT_ENABLED, i64::from(settings.enabled))?;
    put(
        tx,
        SETTING_GIT_DEPTH,
        i64::from(settings.depth_months.unwrap_or(0)),
    )?;
    put(tx, SETTING_GIT_DISPLAY, column_int(position)?)?;
    put(
        tx,
        SETTING_GIT_NAMES_OUT,
        i64::from(settings.names_in_exports),
    )?;
    tx.execute(sql::GIT_SALT_ENSURE, [])?;
    if !settings.display.keeps_names() {
        tx.execute(sql::GIT_NAMES_ERASE, [])?;
    }
    if settings.display == AuthorDisplay::Off {
        tx.execute(sql::GIT_KNOWLEDGE_DELETE_PERSONS, [])?;
    }
    Ok(())
}

fn count(conn: &Connection, query: &str) -> StorageResult<u64> {
    let found: i64 = conn.query_row(query, [], |row| row.get(0))?;
    Ok(u64::try_from(found).unwrap_or_default())
}

fn counts(conn: &Connection) -> StorageResult<GitHistoryCounts> {
    Ok(GitHistoryCounts {
        commits: count(conn, sql::GIT_COMMIT_COUNT)?,
        authors: count(conn, sql::GIT_AUTHOR_COUNT)?,
    })
}

impl ProjectDb {
    /// Reads from the store for a project that exists: the query gets the connection and the id
    /// of the project as the tables of the scans know it.
    fn read_of<T>(
        &self,
        project: ProjectId,
        query: impl FnOnce(&Connection, i64) -> StorageResult<T>,
    ) -> Result<T, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            query(conn, column_int(project.get())?)
        })
        .map_err(CodedError::from)
    }
}

impl GitHistoryStore for ProjectDb {
    fn git_settings(&self, project: ProjectId) -> Result<GitHistorySettings, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            load_settings(conn)
        })
        .map_err(CodedError::from)
    }

    fn store_git_settings(
        &self,
        project: ProjectId,
        settings: &GitHistorySettings,
    ) -> Result<(), CodedError> {
        self.write_erasing(|tx| {
            load_project(tx, project)?;
            // A blame looks back as far as the depth, so another depth makes the stored ones wrong.
            if load_settings(tx)?.depth_months != settings.depth_months {
                for statement in sql::GIT_BLAME_DELETE_ALL {
                    tx.execute(statement, [])?;
                }
            }
            save_settings(tx, settings)
        })
        .map_err(CodedError::from)
    }

    fn git_ticket_settings(&self, project: ProjectId) -> Result<GitTicketSettings, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            git_ticket_settings::load(conn)
        })
        .map_err(CodedError::from)
    }

    fn store_git_ticket_settings(
        &self,
        project: ProjectId,
        settings: &GitTicketSettings,
    ) -> Result<(), CodedError> {
        let rules = settings
            .rules()
            .ok_or_else(|| CodedError::new(ErrorCode::GitTicketSettingsInvalid))?;
        self.write(|tx| {
            load_project(tx, project)?;
            if git_ticket_settings::load(tx)? == *settings {
                return Ok(());
            }
            git_ticket_settings::save(tx, settings, &rules)
        })
        .map_err(CodedError::from)
    }

    fn git_counts(&self, project: ProjectId) -> Result<GitHistoryCounts, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            counts(conn)
        })
        .map_err(CodedError::from)
    }

    fn clear_git_history(&self, project: ProjectId) -> Result<GitHistoryCounts, CodedError> {
        self.write_erasing(|tx| {
            load_project(tx, project)?;
            let found = counts(tx)?;
            for statement in sql::GIT_HISTORY_DELETE {
                tx.execute(statement, [])?;
            }
            Ok(found)
        })
        .map_err(CodedError::from)
    }

    fn import_git_commits(
        &self,
        project: ProjectId,
        commits: &[GitCommitRead],
    ) -> Result<u64, CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            let keep_names = load_settings(tx)?.display.keeps_names();
            let rules = git_ticket_settings::rules(tx)?;
            import(tx, commits, keep_names, &rules)
        })
        .map_err(CodedError::from)
    }

    fn git_file_commits(
        &self,
        project: ProjectId,
        path: &str,
        limit: u32,
    ) -> Result<Vec<StoredFileCommit>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            file_commits(conn, path, limit)
        })
        .map_err(CodedError::from)
    }

    fn git_tickets(
        &self,
        project: ProjectId,
        limit: u32,
        pattern: Option<u32>,
    ) -> Result<Vec<StoredTicket>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            tickets(conn, limit, pattern)
        })
        .map_err(CodedError::from)
    }

    fn git_commits_without_ticket(&self, project: ProjectId) -> Result<u64, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            count(conn, sql::GIT_COMMITS_WITHOUT_TICKET)
        })
        .map_err(CodedError::from)
    }

    fn git_ticket_commits(
        &self,
        project: ProjectId,
        ticket: &str,
        limit: u32,
    ) -> Result<Vec<StoredCommit>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            ticket_commits(conn, ticket, limit)
        })
        .map_err(CodedError::from)
    }

    fn git_ticket_ranges(
        &self,
        project: ProjectId,
        ticket: &str,
        limit: u32,
    ) -> Result<Vec<StoredTicketRanges>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            ticket_ranges(conn, ticket, limit)
        })
        .map_err(CodedError::from)
    }

    fn git_hotspots(
        &self,
        project: ProjectId,
        since: i64,
        limit: u32,
        language: Option<&LanguageId>,
    ) -> Result<Hotspots, CodedError> {
        self.read_of(project, |conn, id| {
            git_hotspots(conn, id, (since, limit), language)
        })
    }

    fn git_commit_changes(
        &self,
        project: ProjectId,
        since: i64,
        language: Option<&LanguageId>,
        limit: u32,
    ) -> Result<GitCommitChanges, CodedError> {
        let ask = (language, limit);
        self.read_of(project, |conn, id| git_commit_changes(conn, id, since, ask))
    }

    fn store_git_blame(
        &self,
        project: ProjectId,
        path: &str,
        read: &GitBlameRead,
        now: i64,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            let keep_names = load_settings(tx)?.display.keeps_names();
            store_blame(tx, path, read, keep_names, now)
        })
        .map_err(CodedError::from)
    }

    fn git_blame(&self, project: ProjectId, path: &str) -> Result<Option<StoredBlame>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            blame(conn, path)
        })
        .map_err(CodedError::from)
    }

    fn store_git_knowledge(
        &self,
        project: ProjectId,
        read: &KnowledgeRead,
        now: i64,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            let display = load_settings(tx)?.display;
            let stored = (display != AuthorDisplay::Off, display.keeps_names());
            store_knowledge(tx, read, stored, now)
        })
        .map_err(CodedError::from)
    }

    fn git_knowledge(&self, project: ProjectId) -> Result<Option<StoredKnowledge>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            knowledge(conn)
        })
        .map_err(CodedError::from)
    }
}
