//! The explanations that agents write, in the file of their project: the `AgentExplanationStore`
//! port (ADR 0292).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AgentExplanation, AgentExplanationStore, AgentExplanationToKeep, Candidate, CandidatePage,
    CandidateQuery, ExplanationState, KeepOutcome, StateCounts, SymbolTarget,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, SnapshotId, SymbolOrigin, Timestamp};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::codec::{
    Cols, column_int, id_from, json_labels, json_list, label_from, small_from, two_numbers,
};
use crate::consts::{AGENT_STATE_CURRENT, AGENT_STATE_MISSING, AGENT_STATE_OUTDATED};
use crate::error::{StorageError, StorageResult};
use crate::sql;
use crate::store::ProjectDb;

/// The number a state has in the queries.
const fn state_number(state: ExplanationState) -> i64 {
    match state {
        ExplanationState::Missing => AGENT_STATE_MISSING,
        ExplanationState::Outdated => AGENT_STATE_OUTDATED,
        ExplanationState::Current => AGENT_STATE_CURRENT,
    }
}

/// The state a number in the queries names.
fn state_of(number: i64) -> StorageResult<ExplanationState> {
    match number {
        AGENT_STATE_MISSING => Ok(ExplanationState::Missing),
        AGENT_STATE_OUTDATED => Ok(ExplanationState::Outdated),
        AGENT_STATE_CURRENT => Ok(ExplanationState::Current),
        _ => Err(StorageError::OutOfRange),
    }
}

/// The columns of a row of the work list, still raw.
struct CandidateRow {
    id: i64,
    kind: String,
    name: String,
    path: String,
    first_line: i64,
    last_line: i64,
    hash: String,
    state: i64,
    text: Option<String>,
    note: Option<String>,
    kept_hash: Option<String>,
    client: Option<String>,
    revision: Option<String>,
    written: Option<i64>,
}

impl CandidateRow {
    // codeskimr: allow CHK-102 maps the columns of a candidate row into its fields
    fn read(cols: &Cols<'_>) -> rusqlite::Result<Self> {
        let id = cols.take()?;
        let kind = cols.take()?;
        let name = cols.take()?;
        let path = cols.take()?;
        let first_line = cols.take()?;
        let last_line = cols.take()?;
        let hash = cols.take()?;
        let state = cols.take()?;
        let text = cols.take()?;
        let note = cols.take()?;
        let kept_hash = cols.take()?;
        let client = cols.take()?;
        let revision = cols.take()?;
        let written = cols.take()?;
        Ok(Self {
            id,
            kind,
            name,
            path,
            first_line,
            last_line,
            hash,
            state,
            text,
            note,
            kept_hash,
            client,
            revision,
            written,
        })
    }

    fn decode(self) -> StorageResult<Candidate> {
        let kept = match (self.text, self.kept_hash, self.client, self.written) {
            (Some(text), Some(content_hash), Some(client_name), Some(written)) => {
                Some(AgentExplanation {
                    text,
                    change_note: self.note,
                    content_hash,
                    client_name,
                    revision: self.revision,
                    written_at: Timestamp(written),
                })
            }
            _ => None,
        };
        Ok(Candidate {
            symbol: id_from(self.id)?,
            qualified_name: self.name,
            kind: label_from(&self.kind)?,
            path: self.path,
            first_line: small_from(self.first_line)?,
            last_line: small_from(self.last_line)?,
            content_hash: self.hash,
            state: state_of(self.state)?,
            kept,
        })
    }
}

/// The parameters that every query of the work list shares.
struct Filters {
    snapshot: i64,
    project: i64,
    tests: i64,
    prefix: String,
    kinds: String,
    since: i64,
    hot: String,
}

impl Filters {
    fn of(query: &CandidateQuery<'_>) -> StorageResult<Self> {
        Ok(Self {
            snapshot: column_int(query.snapshot.get())?,
            project: column_int(query.project.get())?,
            tests: i64::from(query.include_tests),
            prefix: query.path_prefix.unwrap_or_default().to_owned(),
            kinds: json_labels(query.kinds.iter().map(|kind| kind.label())),
            since: query
                .changed_since
                .map_or(Ok(0), |base| column_int(base.get()))?,
            hot: json_labels(query.hot_paths.iter().map(String::as_str)),
        })
    }
}

/// What a write found: the row of the symbol, if there is one.
struct Existing {
    id: i64,
    hash: String,
    client: String,
    text: String,
    note: Option<String>,
    revision: Option<String>,
}

/// The row kept for the symbol of `keep`, inside the transaction.
fn existing_row(
    tx: &Transaction<'_>,
    keep: &AgentExplanationToKeep<'_>,
) -> StorageResult<Option<Existing>> {
    Ok(tx
        .query_row(
            sql::AGENT_EXISTING,
            params![
                column_int(keep.project.get())?,
                keep.target.qualified_name,
                keep.target.path,
                keep.target.signature
            ],
            |row| {
                let cols = Cols::new(row);
                Ok(Existing {
                    id: cols.take()?,
                    hash: cols.take()?,
                    client: cols.take()?,
                    text: cols.take()?,
                    note: cols.take()?,
                    revision: cols.take()?,
                })
            },
        )
        .optional()?)
}

/// Replaces the text of a row.
fn replace_row(
    tx: &Transaction<'_>,
    id: i64,
    keep: &AgentExplanationToKeep<'_>,
) -> StorageResult<()> {
    tx.execute(
        sql::AGENT_REPLACE,
        params![
            id,
            keep.target.content_hash,
            keep.text,
            keep.change_note,
            keep.client_name,
            keep.revision,
            keep.now.0
        ],
    )?;
    Ok(())
}

/// Stores a new row; `None` if the project already holds the most rows.
fn insert_row(
    tx: &Transaction<'_>,
    keep: &AgentExplanationToKeep<'_>,
) -> StorageResult<Option<KeepOutcome>> {
    let project = column_int(keep.project.get())?;
    let rows: i64 = tx.query_row(sql::AGENT_COUNT, params![project], |row| {
        Cols::new(row).take()
    })?;
    if rows >= i64::from(keep.max_rows) {
        return Ok(None);
    }
    let inserted = tx.execute(
        sql::AGENT_INSERT,
        params![
            project,
            keep.target.qualified_name,
            keep.target.path,
            keep.target.signature,
            keep.target.kind.label(),
            keep.target.content_hash,
            keep.text,
            keep.change_note,
            keep.client_name,
            keep.revision,
            keep.now.0
        ],
    )?;
    if inserted == 0 {
        return Err(StorageError::ProjectNotFound);
    }
    Ok(Some(KeepOutcome::Written))
}

/// What a write does with the row that is there: the same client replaces its own text; another
/// client replaces only a text that is outdated.
fn decide(
    tx: &Transaction<'_>,
    keep: &AgentExplanationToKeep<'_>,
    row: &Existing,
) -> StorageResult<KeepOutcome> {
    let own = row.client == keep.client_name;
    if !own && row.hash == keep.target.content_hash {
        return Ok(KeepOutcome::HeldByOther);
    }
    let same = row.hash == keep.target.content_hash
        && row.text == keep.text
        && row.note.as_deref() == keep.change_note
        && row.revision.as_deref() == keep.revision;
    if own && same {
        return Ok(KeepOutcome::Unchanged);
    }
    replace_row(tx, row.id, keep)?;
    Ok(KeepOutcome::Written)
}

/// The page of the work list.
fn read_page(
    conn: &Connection,
    filters: &Filters,
    query: &CandidateQuery<'_>,
) -> StorageResult<Vec<Candidate>> {
    let states = json_list(query.states.iter().map(|state| state_number(*state)));
    let mut statement = conn.prepare_cached(sql::AGENT_CANDIDATES)?;
    let rows = statement.query_map(
        params![
            filters.snapshot,
            filters.project,
            SymbolOrigin::Syntax.label(),
            filters.tests,
            filters.prefix,
            filters.kinds,
            states,
            i64::from(query.limit),
            i64::from(query.offset),
            filters.since,
            filters.hot
        ],
        |row| CandidateRow::read(&Cols::new(row)),
    )?;
    rows.map(|row| row?.decode()).collect()
}

/// The count per state for the filters.
fn read_counts(conn: &Connection, filters: &Filters) -> StorageResult<StateCounts> {
    let mut counts = StateCounts::default();
    let mut statement = conn.prepare_cached(sql::AGENT_CANDIDATE_COUNTS)?;
    let sums = statement.query_map(
        params![
            filters.snapshot,
            filters.project,
            SymbolOrigin::Syntax.label(),
            filters.tests,
            filters.prefix,
            filters.kinds,
            filters.since
        ],
        two_numbers,
    )?;
    for sum in sums {
        let (state, number) = sum?;
        let number = small_from(number)?;
        match state_of(state)? {
            ExplanationState::Missing => counts.missing = number,
            ExplanationState::Outdated => counts.outdated = number,
            ExplanationState::Current => counts.current = number,
        }
    }
    Ok(counts)
}

impl AgentExplanationStore for ProjectDb {
    fn candidates(&self, query: &CandidateQuery<'_>) -> Result<CandidatePage, CodedError> {
        let filters = Filters::of(query).map_err(CodedError::from)?;
        self.read(|conn| {
            Ok(CandidatePage {
                items: read_page(conn, &filters, query)?,
                counts: read_counts(conn, &filters)?,
            })
        })
        .map_err(CodedError::from)
    }

    fn target(
        &self,
        snapshot: SnapshotId,
        symbol: u64,
    ) -> Result<Option<SymbolTarget>, CodedError> {
        self.read(|conn| {
            let row: Option<(String, String, String, String, String)> = conn
                .query_row(
                    sql::AGENT_TARGET,
                    params![
                        column_int(snapshot.get())?,
                        column_int(symbol)?,
                        SymbolOrigin::Syntax.label()
                    ],
                    |row| {
                        let cols = Cols::new(row);
                        let qualified_name = cols.take()?;
                        let path = cols.take()?;
                        let signature = cols.take()?;
                        let kind = cols.take()?;
                        let content_hash = cols.take()?;
                        Ok((qualified_name, path, signature, kind, content_hash))
                    },
                )
                .optional()?;
            row.map(|(qualified_name, path, signature, kind, content_hash)| {
                Ok(SymbolTarget {
                    qualified_name,
                    path,
                    signature,
                    kind: label_from(&kind)?,
                    content_hash,
                })
            })
            .transpose()
        })
        .map_err(CodedError::from)
    }

    fn keep(&self, keep: &AgentExplanationToKeep<'_>) -> Result<KeepOutcome, CodedError> {
        let outcome = self
            .write_erasing(|tx| {
                tx.execute(
                    sql::AGENT_PRUNE,
                    params![
                        column_int(keep.project.get())?,
                        column_int(keep.snapshot.get())?
                    ],
                )?;
                match existing_row(tx, keep)? {
                    Some(row) => decide(tx, keep, &row).map(Some),
                    None => insert_row(tx, keep),
                }
            })
            .map_err(CodedError::from)?;
        outcome.ok_or_else(|| CodedError::new(ErrorCode::TooManyAgentExplanations))
    }

    fn kept(
        &self,
        project: ProjectId,
        target: &SymbolTarget,
    ) -> Result<Option<AgentExplanation>, CodedError> {
        self.read(|conn| {
            Ok(conn
                .query_row(
                    sql::AGENT_KEPT,
                    params![
                        column_int(project.get())?,
                        target.qualified_name,
                        target.path,
                        target.signature
                    ],
                    |row| {
                        let cols = Cols::new(row);
                        Ok(AgentExplanation {
                            content_hash: cols.take()?,
                            client_name: cols.take()?,
                            text: cols.take()?,
                            change_note: cols.take()?,
                            revision: cols.take()?,
                            written_at: Timestamp(cols.take()?),
                        })
                    },
                )
                .optional()?)
        })
        .map_err(CodedError::from)
    }

    fn forget(&self, project: ProjectId, target: &SymbolTarget) -> Result<bool, CodedError> {
        self.write_erasing(|tx| {
            let rows = tx.execute(
                sql::AGENT_FORGET,
                params![
                    column_int(project.get())?,
                    target.qualified_name,
                    target.path,
                    target.signature
                ],
            )?;
            Ok(rows > 0)
        })
        .map_err(CodedError::from)
    }

    fn count(&self, project: ProjectId) -> Result<u32, CodedError> {
        self.read(|conn| {
            let count: i64 = conn.query_row(
                sql::AGENT_COUNT,
                params![column_int(project.get())?],
                |row| Cols::new(row).take(),
            )?;
            small_from(count)
        })
        .map_err(CodedError::from)
    }
}
