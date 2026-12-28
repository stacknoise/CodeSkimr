//! The `InstructionStore` port on the file of a project (ADR 0153).
//!
//! Every check that depends on the stored state (the revision, the limits) runs in the same
//! transaction as the write, so two processes cannot both pass a check that only one may pass.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    Changed, DecidedInstruction, Decision, DecisionResult, InstructionCreation, InstructionStore,
    ProposalPut, Replacement, StoreLimits,
};
use codeskimr_domain::{
    Instruction, InstructionContent, InstructionId, InstructionOrigin, InstructionScope,
    InstructionStatus, InstructionVisibility, ProjectId, Proposal, ProposalId, Timestamp,
};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::codec::{Cols, column_int, find_by_id, id_from, label_from, small_from};
use crate::error::{StorageError, StorageResult};
use crate::sql;
use crate::store::ProjectDb;

/// One row of `instruction`, as the columns hold it.
struct InstructionRow {
    id: i64,
    title: String,
    body: String,
    scope_kind: String,
    scope_name: String,
    visibility: String,
    status: String,
    origin: String,
    author_name: String,
    source_path: Option<String>,
    source_hash: Option<String>,
    reason: Option<String>,
    created: i64,
    updated: i64,
    revision: i64,
    approved_by: Option<String>,
    approval_recorded: bool,
}

impl InstructionRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        let cols = Cols::new(row);
        Ok(Self {
            id: cols.take()?,
            title: cols.take()?,
            body: cols.take()?,
            scope_kind: cols.take()?,
            scope_name: cols.take()?,
            visibility: cols.take()?,
            status: cols.take()?,
            origin: cols.take()?,
            author_name: cols.take()?,
            source_path: cols.take()?,
            source_hash: cols.take()?,
            reason: cols.take()?,
            created: cols.take()?,
            updated: cols.take()?,
            revision: cols.take()?,
            approved_by: cols.take()?,
            approval_recorded: cols.take()?,
        })
    }

    fn into_instruction(self, project: ProjectId) -> StorageResult<Instruction> {
        Ok(Instruction {
            id: InstructionId::new(id_from(self.id)?),
            project,
            content: InstructionContent {
                title: self.title,
                body: self.body,
                reason: self.reason,
            },
            scope: InstructionScope::new(label_from(&self.scope_kind)?, self.scope_name)?,
            visibility: label_from(&self.visibility)?,
            status: label_from(&self.status)?,
            origin: label_from(&self.origin)?,
            author_name: self.author_name,
            source_path: self.source_path,
            source_hash: self.source_hash,
            approved_by: self.approved_by,
            approval_recorded: self.approval_recorded,
            created: Timestamp(self.created),
            updated: Timestamp(self.updated),
            revision: id_from(self.revision)?,
        })
    }
}

/// One row of `instruction_proposal`, as the columns hold it.
struct ProposalRow {
    id: i64,
    instruction: i64,
    title: String,
    body: String,
    author_name: String,
    reason: Option<String>,
    created: i64,
    revision: i64,
    base_revision: i64,
}

impl ProposalRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        let cols = Cols::new(row);
        Ok(Self {
            id: cols.take()?,
            instruction: cols.take()?,
            title: cols.take()?,
            body: cols.take()?,
            author_name: cols.take()?,
            reason: cols.take()?,
            created: cols.take()?,
            revision: cols.take()?,
            base_revision: cols.take()?,
        })
    }

    fn into_proposal(self) -> StorageResult<Proposal> {
        Ok(Proposal {
            id: ProposalId::new(id_from(self.id)?),
            instruction: InstructionId::new(id_from(self.instruction)?),
            content: InstructionContent {
                title: self.title,
                body: self.body,
                reason: self.reason,
            },
            author_name: self.author_name,
            created: Timestamp(self.created),
            revision: id_from(self.revision)?,
            base_revision: id_from(self.base_revision)?,
        })
    }
}

fn find(conn: &Connection, project: ProjectId, id: InstructionId) -> StorageResult<Instruction> {
    conn.query_row(
        sql::INSTRUCTION_BY_ID,
        params![column_int(id.get())?],
        InstructionRow::read,
    )
    .optional()?
    .ok_or(StorageError::InstructionNotFound)?
    .into_instruction(project)
}

fn find_proposal(conn: &Connection, id: ProposalId) -> StorageResult<Proposal> {
    find_by_id(conn, sql::PROPOSAL_BY_ID, id.get(), ProposalRow::read)?
        .ok_or(StorageError::InstructionNotFound)?
        .into_proposal()
}

fn count(
    conn: &Connection,
    statement: &str,
    values: &[&dyn rusqlite::ToSql],
) -> StorageResult<u32> {
    small_from(conn.query_row(statement, values, |row| row.get(0))?)
}

/// The project may take one more document.
fn ensure_documents(conn: &Connection, creation: &InstructionCreation) -> StorageResult<()> {
    let (limits, new) = (&creation.limits, &creation.new);
    let agent = InstructionOrigin::Agent.label();
    let documents = count(conn, sql::INSTRUCTION_COUNT, &[])?;
    let mut full = (documents >= limits.documents).then_some((limits.documents, documents));
    if new.origin == InstructionOrigin::Agent && full.is_none() {
        let all = count(conn, sql::INSTRUCTION_COUNT_OF_ORIGIN, &[&agent])?;
        let args: &[&dyn rusqlite::ToSql] = &[&agent, &new.author_name];
        let own = count(conn, sql::INSTRUCTION_COUNT_OF_ORIGIN_AND_AUTHOR, args)?;
        full = (all >= limits.agent_documents)
            .then_some((limits.agent_documents, all))
            .or_else(|| {
                (own >= limits.agent_documents_per_author)
                    .then_some((limits.agent_documents_per_author, own))
            });
    }
    match full {
        Some((limit, held)) => Err(StorageError::InstructionLimit { limit, held }),
        None => Ok(()),
    }
}

/// The project and `author` may have one more open proposal.
fn ensure_proposals(conn: &Connection, limits: &StoreLimits, author: &str) -> StorageResult<()> {
    let proposed = InstructionStatus::Proposed.label();
    let all = count(conn, sql::PROPOSAL_COUNT, &[&proposed])?;
    let own = count(conn, sql::PROPOSAL_COUNT_OF_AUTHOR, &[&proposed, &author])?;
    if own >= limits.proposals_per_author {
        return Err(StorageError::InstructionLimit {
            limit: limits.proposals_per_author,
            held: own,
        });
    }
    if all >= limits.proposals_per_project {
        return Err(StorageError::InstructionLimit {
            limit: limits.proposals_per_project,
            held: all,
        });
    }
    Ok(())
}

fn insert(conn: &Connection, creation: &InstructionCreation) -> StorageResult<Instruction> {
    let new = &creation.new;
    ensure_documents(conn, creation)?;
    if new.status == InstructionStatus::Proposed {
        ensure_proposals(conn, &creation.limits, &new.author_name)?;
    }
    conn.execute(
        sql::INSTRUCTION_INSERT,
        params![
            new.content.title,
            new.content.body,
            new.scope.kind.label(),
            new.scope.name,
            new.visibility.label(),
            new.status.label(),
            new.origin.label(),
            new.author_name,
            new.source_path,
            new.source_hash,
            new.content.reason,
            creation.now.0,
            new.approved_by
        ],
    )?;
    find(
        conn,
        new.project,
        InstructionId::new(id_from(conn.last_insert_rowid())?),
    )
}

fn outdated(conn: &Connection, id: InstructionId, keep: u32) -> StorageResult<u32> {
    let removed = conn.execute(sql::PROPOSAL_DELETE_OF, params![column_int(id.get())?])?;
    Ok(small_from(i64::try_from(removed).unwrap_or(i64::MAX))?.saturating_sub(keep))
}

fn replace(conn: &Connection, replacement: &Replacement) -> StorageResult<Changed> {
    let stored = find(conn, replacement.project, replacement.id)?;
    if stored.revision != replacement.base_revision {
        return Err(StorageError::InstructionConflict);
    }
    let scope = replacement.scope.as_ref().unwrap_or(&stored.scope);
    conn.execute(
        sql::INSTRUCTION_REPLACE,
        params![
            column_int(stored.id.get())?,
            replacement.content.title,
            replacement.content.body,
            scope.kind.label(),
            scope.name,
            replacement.visibility.label(),
            replacement.status.label(),
            replacement.origin.label(),
            replacement.author_name,
            replacement.content.reason,
            replacement.now.0,
            replacement.approved_by
        ],
    )?;
    let outdated = outdated(conn, stored.id, 0)?;
    Ok(Changed {
        instruction: find(conn, replacement.project, stored.id)?,
        outdated,
    })
}

fn put_proposal(conn: &Connection, put: &ProposalPut) -> StorageResult<Proposal> {
    let new = &put.new;
    let stored = find(conn, put.project, new.instruction)?;
    if stored.revision != new.base_revision {
        return Err(StorageError::InstructionConflict);
    }
    let instruction = column_int(new.instruction.get())?;
    let older = conn
        .query_row(
            sql::PROPOSAL_BY_AUTHOR,
            params![instruction, new.author_name],
            ProposalRow::read,
        )
        .optional()?;
    if let Some(older) = older {
        conn.execute(
            sql::PROPOSAL_REPLACE,
            params![
                older.id,
                new.content.title,
                new.content.body,
                new.content.reason,
                column_int(new.base_revision)?
            ],
        )?;
        return find_proposal(conn, ProposalId::new(id_from(older.id)?));
    }
    ensure_proposals(conn, &put.limits, &new.author_name)?;
    conn.execute(
        sql::PROPOSAL_INSERT,
        params![
            instruction,
            new.content.title,
            new.content.body,
            new.author_name,
            new.content.reason,
            put.now.0,
            column_int(new.base_revision)?
        ],
    )?;
    find_proposal(conn, ProposalId::new(id_from(conn.last_insert_rowid())?))
}

/// The proposal that a decision is about, if it names one: it must belong to the document and
/// have the revision the person saw.
fn decided_proposal(
    conn: &Connection,
    decision: &Decision,
    id: ProposalId,
) -> StorageResult<Proposal> {
    let proposal = find_proposal(conn, id)?;
    if proposal.instruction != decision.id {
        return Err(StorageError::InstructionNotFound);
    }
    if proposal.revision != decision.revision {
        return Err(StorageError::InstructionConflict);
    }
    Ok(proposal)
}

/// The document that is itself a proposal: it must have no approved text and the revision the
/// person saw.
fn decided_document(conn: &Connection, decision: &Decision) -> StorageResult<Instruction> {
    let stored = find(conn, decision.project, decision.id)?;
    if stored.status != InstructionStatus::Proposed {
        return Err(StorageError::InstructionNotFound);
    }
    if stored.revision != decision.revision {
        return Err(StorageError::InstructionConflict);
    }
    Ok(stored)
}

/// Notes a decision of a person and keeps the newest ones only (issue #2111).
fn note_decision(
    conn: &Connection,
    decision: &Decision,
    (title, result): (&str, DecisionResult),
) -> StorageResult<()> {
    conn.execute(
        sql::INSTRUCTION_DECISION_INSERT,
        params![title, result.label(), decision.now.0],
    )?;
    conn.execute(
        sql::INSTRUCTION_DECISION_TRIM,
        params![crate::consts::INSTRUCTION_DECISIONS_KEPT],
    )?;
    Ok(())
}

fn list_decisions(conn: &Connection) -> StorageResult<Vec<DecidedInstruction>> {
    let mut statement = conn.prepare_cached(sql::INSTRUCTION_DECISION_LIST)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(crate::consts::DECISION_TIME_COLUMN)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter()
        .map(|(title, result, at)| {
            let result = if result == DecisionResult::Approved.label() {
                DecisionResult::Approved
            } else {
                DecisionResult::Rejected
            };
            Ok(DecidedInstruction {
                title,
                result,
                at: Timestamp(at),
            })
        })
        .collect()
}

/// Approves a proposal for a document that has approved text: the proposed text replaces it.
fn approve_proposal(
    conn: &Connection,
    decision: &Decision,
    proposal: ProposalId,
) -> StorageResult<Changed> {
    let proposal = decided_proposal(conn, decision, proposal)?;
    let stored = find(conn, decision.project, decision.id)?;
    conn.execute(
        sql::INSTRUCTION_REPLACE,
        params![
            column_int(decision.id.get())?,
            proposal.content.title,
            proposal.content.body,
            stored.scope.kind.label(),
            stored.scope.name,
            InstructionVisibility::Project.label(),
            InstructionStatus::Approved.label(),
            InstructionOrigin::Agent.label(),
            proposal.author_name,
            proposal.content.reason,
            decision.now.0,
            decision.approved_by
        ],
    )?;
    note_decision(
        conn,
        decision,
        (&proposal.content.title, DecisionResult::Approved),
    )?;
    let outdated = outdated(conn, decision.id, 1)?;
    Ok(Changed {
        instruction: find(conn, decision.project, decision.id)?,
        outdated,
    })
}

fn approve(conn: &Connection, decision: &Decision) -> StorageResult<Changed> {
    let Some(proposal) = decision.proposal else {
        let document = decided_document(conn, decision)?;
        note_decision(
            conn,
            decision,
            (&document.content.title, DecisionResult::Approved),
        )?;
        conn.execute(
            sql::INSTRUCTION_APPROVE,
            params![
                column_int(decision.id.get())?,
                InstructionStatus::Approved.label(),
                decision.now.0,
                decision.approved_by
            ],
        )?;
        return Ok(Changed {
            instruction: find(conn, decision.project, decision.id)?,
            outdated: 0,
        });
    };
    approve_proposal(conn, decision, proposal)
}

fn reject(conn: &Connection, decision: &Decision) -> StorageResult<()> {
    if let Some(proposal) = decision.proposal {
        let proposal = decided_proposal(conn, decision, proposal)?;
        conn.execute(
            sql::PROPOSAL_DELETE,
            params![column_int(proposal.id.get())?],
        )?;
        note_decision(
            conn,
            decision,
            (&proposal.content.title, DecisionResult::Rejected),
        )?;
    } else {
        let document = decided_document(conn, decision)?;
        note_decision(
            conn,
            decision,
            (&document.content.title, DecisionResult::Rejected),
        )?;
        conn.execute(
            sql::INSTRUCTION_DELETE,
            params![column_int(decision.id.get())?],
        )?;
    }
    Ok(())
}

fn delete(conn: &Connection, id: InstructionId) -> StorageResult<()> {
    let removed = conn.execute(sql::INSTRUCTION_DELETE, params![column_int(id.get())?])?;
    if removed == 0 {
        return Err(StorageError::InstructionNotFound);
    }
    Ok(())
}

fn list(conn: &Connection, project: ProjectId) -> StorageResult<Vec<Instruction>> {
    let mut statement = conn.prepare_cached(sql::INSTRUCTION_LIST)?;
    let rows = statement
        .query_map([], InstructionRow::read)?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter()
        .map(|row| row.into_instruction(project))
        .collect()
}

fn list_proposals(conn: &Connection) -> StorageResult<Vec<Proposal>> {
    let mut statement = conn.prepare_cached(sql::PROPOSAL_LIST)?;
    let rows = statement
        .query_map([], ProposalRow::read)?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter().map(ProposalRow::into_proposal).collect()
}

impl InstructionStore for ProjectDb {
    fn create_instruction(
        &self,
        creation: &InstructionCreation,
    ) -> Result<Instruction, CodedError> {
        self.write(|tx| insert(tx, creation))
            .map_err(CodedError::from)
    }

    fn replace_instruction(&self, replacement: &Replacement) -> Result<Changed, CodedError> {
        self.write(|tx| replace(tx, replacement))
            .map_err(CodedError::from)
    }

    fn put_proposal(&self, put: &ProposalPut) -> Result<Proposal, CodedError> {
        self.write(|tx| put_proposal(tx, put))
            .map_err(CodedError::from)
    }

    fn approve(&self, decision: &Decision) -> Result<Changed, CodedError> {
        self.write(|tx| approve(tx, decision))
            .map_err(CodedError::from)
    }

    fn reject(&self, decision: &Decision) -> Result<(), CodedError> {
        self.write(|tx| reject(tx, decision))
            .map_err(CodedError::from)
    }

    fn list_decisions(&self, _project: ProjectId) -> Result<Vec<DecidedInstruction>, CodedError> {
        self.read(list_decisions).map_err(CodedError::from)
    }

    fn delete_instruction(&self, _project: ProjectId, id: InstructionId) -> Result<(), CodedError> {
        self.write(|tx| delete(tx, id)).map_err(CodedError::from)
    }

    fn list_instructions(&self, project: ProjectId) -> Result<Vec<Instruction>, CodedError> {
        self.read(|conn| list(conn, project))
            .map_err(CodedError::from)
    }

    fn list_proposals(&self, _project: ProjectId) -> Result<Vec<Proposal>, CodedError> {
        self.read(list_proposals).map_err(CodedError::from)
    }

    fn count_waiting(&self, _project: ProjectId) -> Result<u32, CodedError> {
        let proposed = InstructionStatus::Proposed.label();
        self.read(|conn| count(conn, sql::PROPOSAL_COUNT, &[&proposed]))
            .map_err(CodedError::from)
    }
}
