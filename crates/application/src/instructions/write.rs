//! Writing instructions (ADR 0153). The guards run in a fixed order: the setting, the size, the
//! rate, the redaction, and last the status that decides what the write becomes.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AgentWrite, Instruction, InstructionContent, InstructionId, InstructionOrigin,
    InstructionScope, InstructionStatus, InstructionVisibility, NewInstruction, NewProposal,
    ProjectId, Proposal, ScopeKind,
};

use super::{InstructionService, Viewer};
use crate::consts::INSTRUCTION_AUTHOR_UNKNOWN;
use crate::error::CodedError;
use crate::ports::{InstructionCreation, ProposalPut, Replacement};

/// Who writes. The server decides, from the proof of the UI, never the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Writer {
    /// A person, with the proof of the UI; the name is the one of the installation.
    Person(String),
    /// Any other call: an agent under the name its client claims.
    Agent(String),
}

/// What the writer asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteRequest {
    /// The document to change; a new one if missing.
    pub id: Option<InstructionId>,
    /// The texts.
    pub content: InstructionContent,
    /// What the document is about; the project if missing for a new one, the stored one for a
    /// change. An agent cannot move an existing document.
    pub scope: Option<InstructionScope>,
    /// For whom the document is meant.
    pub visibility: InstructionVisibility,
    /// The revision the writer read; required for a change.
    pub base_revision: Option<u64>,
}

/// What a write became.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saved {
    /// A document: new or changed, approved or proposed as a whole.
    Document(Instruction),
    /// A proposal for a document that has approved text; the document is as it was.
    Proposal {
        /// The document the proposal is about.
        instruction: Instruction,
        /// The proposal.
        proposal: Proposal,
    },
}

/// The answer of a write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    /// What was stored.
    pub saved: Saved,
    /// Whether the redaction changed a text: it found something that looks like a secret.
    pub redacted: bool,
    /// How many proposals the change made outdated.
    pub outdated: u32,
}

/// What the setting and the caller make of a write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Person,
    Proposal,
    Direct,
}

/// The scope that a kind and a name make.
///
/// # Errors
/// `INS-101` if the kind is unknown or the name does not fit it.
pub fn scope_of(kind: &str, name: &str) -> Result<InstructionScope, CodedError> {
    let kind: ScopeKind = kind
        .parse()
        .map_err(|_| CodedError::new(ErrorCode::InstructionScopeUnknown))?;
    InstructionScope::new(kind, name)
        .map_err(|_| CodedError::new(ErrorCode::InstructionScopeUnknown))
}

impl Writer {
    fn name(&self) -> &str {
        match self {
            Self::Person(name) | Self::Agent(name) => name,
        }
    }
}

impl InstructionService {
    /// Writes a document or a proposal.
    ///
    /// # Errors
    /// `INS-401` if the setting is `off` for an agent, `INS-103` and `INS-102` for an empty or
    /// too large text, `INS-101` for a scope that does not fit, `INS-502` and `INS-501` for the
    /// limits, `INS-201` for a document the caller may not see, `INS-301` if the revision is
    /// not the current one.
    pub fn write(
        &self,
        project: ProjectId,
        writer: &Writer,
        mut request: WriteRequest,
    ) -> Result<Written, CodedError> {
        let mode = self.mode(project, writer)?;
        self.check(&request)?;
        let author = self.author(writer);
        if mode != Mode::Person {
            self.rate.admit((self.clock.now(), &author), &self.limits)?;
        }
        let (content, redacted) = self.redacted(&request.content);
        let request = WriteRequest {
            content,
            scope: self.redacted_scope(request.scope.take()),
            ..request
        };
        let written = match request.id {
            None => self.create(project, mode, (&author, request))?,
            Some(id) => self.change(project, (mode, writer, &author), id, request)?,
        };
        Ok(Written {
            redacted,
            ..written
        })
    }

    /// What the setting allows. A person always may; an agent only if the setting is not `off`.
    /// What an agent writes to a main project is never more than a proposal, whatever the
    /// setting says, because it reaches every sub project (ADR 0269).
    fn mode(&self, project: ProjectId, writer: &Writer) -> Result<Mode, CodedError> {
        if matches!(writer, Writer::Person(_)) {
            return Ok(Mode::Person);
        }
        match self.settings.agent_write(project)? {
            AgentWrite::Off => Err(CodedError::new(ErrorCode::InstructionNotAllowed)),
            AgentWrite::Proposal => Ok(Mode::Proposal),
            AgentWrite::Direct if self.has_sub_projects(project)? => Ok(Mode::Proposal),
            AgentWrite::Direct => Ok(Mode::Direct),
        }
    }

    /// Whether the document a change names is stored for a folder, module or symbol: such a text
    /// is not inherited, so a change of it is no text for all sub projects either.
    fn is_stored_elsewhere_than_project_wide(
        &self,
        main: ProjectId,
        id: Option<InstructionId>,
    ) -> Result<bool, CodedError> {
        let Some(id) = id else {
            return Ok(false);
        };
        let stored = self.store.list_instructions(main)?;
        Ok(stored
            .iter()
            .any(|found| found.id == id && found.scope.kind != ScopeKind::Project))
    }

    /// Writes a document for all sub projects of the main project of `project`: into the main
    /// project, found only through the placement of `project` (ADR 0269). The setting of the main
    /// project applies, and an agent's text there is a proposal at best.
    ///
    /// # Errors
    /// `INS-106` if `project` has no main project, or the text is not for the whole project and
    /// all agents (only that is inherited); otherwise as [`InstructionService::write`], with the
    /// setting and the limits of the main project.
    pub fn write_for_sub_projects(
        &self,
        project: ProjectId,
        writer: &Writer,
        request: WriteRequest,
    ) -> Result<(ProjectId, Written), CodedError> {
        let inherited = request.visibility == InstructionVisibility::Project
            && request
                .scope
                .as_ref()
                .is_none_or(|scope| scope.kind == ScopeKind::Project);
        let main = self
            .main_project_of(project)?
            .filter(|_| inherited)
            .ok_or_else(|| CodedError::new(ErrorCode::InstructionNoMainProject))?;
        if self.is_stored_elsewhere_than_project_wide(main, request.id)? {
            return Err(CodedError::new(ErrorCode::InstructionNoMainProject));
        }
        Ok((main, self.write(main, writer, request)?))
    }

    /// The name a write is stored under: free text of the client, cut and redacted.
    pub(super) fn author(&self, writer: &Writer) -> String {
        let name: String = self
            .redactor
            .redact(writer.name().trim())
            .chars()
            .take(self.limits.author)
            .collect();
        if name.is_empty() {
            INSTRUCTION_AUTHOR_UNKNOWN.to_owned()
        } else {
            name
        }
    }

    /// Size and shape of the request.
    fn check(&self, request: &WriteRequest) -> Result<(), CodedError> {
        let content = &request.content;
        if content.title.trim().is_empty() || content.body.trim().is_empty() {
            return Err(CodedError::new(ErrorCode::InstructionInvalid));
        }
        let reason = content.reason.as_deref().unwrap_or_default();
        let too_large = content.body.len() > self.limits.body
            || content.title.chars().count() > self.limits.title
            || reason.chars().count() > self.limits.reason;
        let name_too_long = request.scope.as_ref().is_some_and(|scope| {
            scope.name.chars().count() > self.limits.scope_name
                || scope.name.chars().any(char::is_control)
        });
        if too_large {
            return Err(CodedError::new(ErrorCode::InstructionTextTooLarge));
        }
        if name_too_long {
            return Err(CodedError::new(ErrorCode::InstructionScopeUnknown));
        }
        Ok(())
    }

    /// The scope with its name masked like the texts (blueprint S-01).
    fn redacted_scope(&self, scope: Option<InstructionScope>) -> Option<InstructionScope> {
        scope.map(|found| InstructionScope {
            name: self.redactor.redact(&found.name),
            ..found
        })
    }

    /// The texts after the redaction of blueprint S-01, and whether it changed any of them.
    fn redacted(&self, content: &InstructionContent) -> (InstructionContent, bool) {
        let clean = InstructionContent {
            title: self.redactor.redact(&content.title),
            body: self.redactor.redact(&content.body),
            reason: content
                .reason
                .as_deref()
                .map(|text| self.redactor.redact(text)),
        };
        let changed = clean != *content;
        (clean, changed)
    }

    fn create(
        &self,
        project: ProjectId,
        mode: Mode,
        (author, request): (&str, WriteRequest),
    ) -> Result<Written, CodedError> {
        let (status, origin) = match (mode, request.visibility) {
            (Mode::Person, _) => (InstructionStatus::Approved, InstructionOrigin::Person),
            (_, InstructionVisibility::Own) | (Mode::Direct, _) => {
                (InstructionStatus::Approved, InstructionOrigin::Agent)
            }
            (Mode::Proposal, InstructionVisibility::Project) => {
                (InstructionStatus::Proposed, InstructionOrigin::Agent)
            }
        };
        let approved_by = (origin == InstructionOrigin::Person).then(|| author.to_owned());
        let creation = InstructionCreation {
            new: NewInstruction {
                project,
                content: request.content,
                scope: request.scope.unwrap_or_else(InstructionScope::project),
                visibility: request.visibility,
                status,
                origin,
                author_name: author.to_owned(),
                source_path: None,
                source_hash: None,
                approved_by,
            },
            now: self.clock.now(),
            limits: self.limits.store(),
        };
        let instruction = self.store.create_instruction(&creation)?;
        Ok(written(Saved::Document(instruction), 0))
    }

    fn change(
        &self,
        project: ProjectId,
        (mode, writer, author): (Mode, &Writer, &str),
        id: InstructionId,
        request: WriteRequest,
    ) -> Result<Written, CodedError> {
        let viewer = match writer {
            Writer::Person(_) => Viewer::Person,
            Writer::Agent(_) => Viewer::Agent(author),
        };
        let stored = self.visible(project, viewer, id)?;
        let base_revision = request
            .base_revision
            .ok_or_else(|| CodedError::new(ErrorCode::InstructionInvalid))?;
        if base_revision != stored.revision {
            return Err(CodedError::new(ErrorCode::InstructionConflict));
        }
        if mode == Mode::Person {
            return self.replace(
                project,
                &stored,
                (InstructionOrigin::Person, author),
                request,
            );
        }
        keeps_scope(&stored, &request)?;
        match agent_effect(&stored, request.visibility)? {
            Effect::Replace(origin) => self.replace(project, &stored, (origin, author), request),
            Effect::Propose => self.propose(project, stored, (author, request)),
        }
    }

    fn replace(
        &self,
        project: ProjectId,
        stored: &Instruction,
        (origin, author): (InstructionOrigin, &str),
        request: WriteRequest,
    ) -> Result<Written, CodedError> {
        let status = if origin == InstructionOrigin::Person
            || stored.status == InstructionStatus::Approved
        {
            InstructionStatus::Approved
        } else {
            InstructionStatus::Proposed
        };
        let changed = self.store.replace_instruction(&Replacement {
            project,
            id: stored.id,
            base_revision: stored.revision,
            content: request.content,
            scope: request.scope,
            visibility: request.visibility,
            status,
            origin,
            author_name: author.to_owned(),
            approved_by: (origin == InstructionOrigin::Person).then(|| author.to_owned()),
            now: self.clock.now(),
        })?;
        Ok(written(
            Saved::Document(changed.instruction),
            changed.outdated,
        ))
    }

    fn propose(
        &self,
        project: ProjectId,
        stored: Instruction,
        (author, request): (&str, WriteRequest),
    ) -> Result<Written, CodedError> {
        let proposal = self.store.put_proposal(&ProposalPut {
            project,
            new: NewProposal {
                instruction: stored.id,
                content: request.content,
                author_name: author.to_owned(),
                base_revision: stored.revision,
            },
            now: self.clock.now(),
            limits: self.limits.store(),
        })?;
        Ok(written(
            Saved::Proposal {
                instruction: stored,
                proposal,
            },
            0,
        ))
    }
}

fn written(saved: Saved, outdated: u32) -> Written {
    Written {
        saved,
        redacted: false,
        outdated,
    }
}

/// What an agent's change to an existing document becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Effect {
    /// The text is replaced at once; the origin is the one stored with it.
    Replace(InstructionOrigin),
    /// The text becomes a proposal and the approved text stays.
    Propose,
}

/// An agent never replaces approved text: only its own text and its own proposal for a new
/// document are replaced at once. Even under `direct` only a new document counts as approved.
fn agent_effect(stored: &Instruction, wanted: InstructionVisibility) -> Result<Effect, CodedError> {
    let invalid = || CodedError::new(ErrorCode::InstructionInvalid);
    match (stored.status, stored.visibility, wanted) {
        (InstructionStatus::Proposed, _, InstructionVisibility::Project)
        | (_, InstructionVisibility::Own, InstructionVisibility::Own) => {
            Ok(Effect::Replace(InstructionOrigin::Agent))
        }
        (_, InstructionVisibility::Project, InstructionVisibility::Own) => Err(invalid()),
        _ => Ok(Effect::Propose),
    }
}

/// An agent can give the scope that the document has, and no other.
fn keeps_scope(stored: &Instruction, request: &WriteRequest) -> Result<(), CodedError> {
    match &request.scope {
        Some(scope) if *scope != stored.scope => {
            Err(CodedError::new(ErrorCode::InstructionInvalid))
        }
        _ => Ok(()),
    }
}
