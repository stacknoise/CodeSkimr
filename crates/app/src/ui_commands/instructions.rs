//! The commands of the instructions for agents (ADR 0153). Reading needs `read`. The commands of
//! the UI (`approve`, `reject`, `delete`, `settings_set`) need the proof that the call comes from
//! the UI of the app (`UiProof::Required`): the registry refuses them without it before it looks
//! at the right, so the console, MCP and a REST call from another program never reach them.
//! `write` runs without the proof too, but then the caller is an agent.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::{
    InstructionService, ListFilter, Saved, Verdict, Viewer, WriteRequest, Writer,
};
use codeskimr_application::ports::{ProjectGroups, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request, UiProof};
use codeskimr_domain::{
    AgentWrite, InstructionId, InstructionVisibility, Permission, ProjectId, ProposalId,
};
use serde::{Deserialize, Serialize};

use super::annotation_wire::{label, optional_label};
use super::consts::{
    INSTRUCTIONS_APPROVE, INSTRUCTIONS_APPROVE_DESCRIPTION, INSTRUCTIONS_APPROVE_TITLE,
    INSTRUCTIONS_DELETE, INSTRUCTIONS_DELETE_DESCRIPTION, INSTRUCTIONS_DELETE_TITLE,
    INSTRUCTIONS_GET, INSTRUCTIONS_GET_DESCRIPTION, INSTRUCTIONS_GET_TITLE, INSTRUCTIONS_LIST,
    INSTRUCTIONS_LIST_DESCRIPTION, INSTRUCTIONS_LIST_TITLE, INSTRUCTIONS_PROPOSED,
    INSTRUCTIONS_REJECT, INSTRUCTIONS_REJECT_DESCRIPTION, INSTRUCTIONS_REJECT_TITLE,
    INSTRUCTIONS_REST_AUTHOR, INSTRUCTIONS_SAVED, INSTRUCTIONS_SCHEMA, INSTRUCTIONS_SETTINGS_GET,
    INSTRUCTIONS_SETTINGS_GET_DESCRIPTION, INSTRUCTIONS_SETTINGS_GET_TITLE,
    INSTRUCTIONS_SETTINGS_SET, INSTRUCTIONS_SETTINGS_SET_DESCRIPTION,
    INSTRUCTIONS_SETTINGS_SET_TITLE, INSTRUCTIONS_WRITE, INSTRUCTIONS_WRITE_DESCRIPTION,
    INSTRUCTIONS_WRITE_TITLE,
};
use super::instructions_wire::{InstructionOut, ProposalOut, ScopeIn, proposal_counts};

/// What the commands of the instructions work through.
pub struct InstructionPorts {
    pub(super) service: Arc<InstructionService>,
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) groups: Arc<dyn ProjectGroups>,
    /// The name under which the person at this computer writes and approves (`person.rs`).
    pub(super) person: String,
}

impl InstructionPorts {
    /// The project, so that an unknown one is `PRJ-201` and not an empty list.
    pub(super) fn project(&self, id: u64) -> Result<ProjectId, CodedError> {
        let id = ProjectId::new(id);
        self.projects.project(id)?;
        Ok(id)
    }

    /// The folder of the project for its files, checked against its main project.
    pub(super) fn folder(&self, id: ProjectId) -> Result<std::path::PathBuf, CodedError> {
        let ports = (&*self.projects, &*self.groups);
        crate::folder_guard::instruction_folder(ports, id, super::instructions_files::folder_of)
    }
}

/// The descriptor of a command of the instructions; it only reads if its right is a read right.
pub(super) const fn descriptor(
    id: &'static str,
    (title_key, description_key): (&'static str, &'static str),
    permission: Permission,
) -> CommandDescriptor {
    CommandDescriptor {
        permission,
        read_only: matches!(permission, Permission::Read | Permission::ReadSource),
        shortcut: None,
        description_key,
        title_key,
        id: CommandId::new(id),
    }
}

/// The input of the commands that name one project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ProjectInput {
    /// Id of the project.
    pub project: u64,
}

/// The input of `instructions.list`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ListInput {
    /// Id of the project.
    pub project: u64,
    /// Only this status: `approved` or `proposed`.
    #[serde(default)]
    pub status: Option<String>,
    /// Only this origin: `person`, `agent` or `imported`.
    #[serde(default)]
    pub origin: Option<String>,
    /// Only this kind of scope.
    #[serde(default)]
    pub scope: Option<String>,
}

/// The answer of `instructions.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListOut {
    /// The version of this answer.
    pub schema: u32,
    /// The instructions without their text.
    pub instructions: Vec<InstructionOut>,
}

/// Lists the instructions of a project.
pub struct InstructionsList {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsList {
    type Input = ListInput;
    type Output = ListOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_LIST,
        (INSTRUCTIONS_LIST_TITLE, INSTRUCTIONS_LIST_DESCRIPTION),
        Permission::Read,
    );
    const TOKEN_REQUIRED: bool = true;

    fn execute(&self, request: Request<'_, Self>) -> Result<ListOut, CodedError> {
        let (ports, input) = (&self.ports, &request.input);
        let project = ports.project(input.project)?;
        let filter = ListFilter {
            status: optional_label(input.status.as_deref())?,
            origin: optional_label(input.origin.as_deref())?,
            scope: optional_label(input.scope.as_deref())?,
        };
        let counts = proposal_counts(&ports.service.open_proposals(project)?);
        let found = ports.service.list(project, Viewer::Person, filter)?;
        Ok(ListOut {
            schema: INSTRUCTIONS_SCHEMA,
            instructions: found
                .iter()
                .map(|one| {
                    InstructionOut::of(one, false, counts.get(&one.id).copied().unwrap_or_default())
                })
                .collect(),
        })
    }
}

/// The input of `instructions.get`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct GetInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the instruction.
    pub id: u64,
}

/// The answer of `instructions.get`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GetOut {
    /// The version of this answer.
    pub schema: u32,
    /// The instruction with its text.
    pub instruction: InstructionOut,
    /// Its open proposals.
    pub proposals: Vec<ProposalOut>,
}

/// Shows one instruction with its proposals.
pub struct InstructionsGet {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsGet {
    type Input = GetInput;
    type Output = GetOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_GET,
        (INSTRUCTIONS_GET_TITLE, INSTRUCTIONS_GET_DESCRIPTION),
        Permission::Read,
    );
    const TOKEN_REQUIRED: bool = true;

    fn execute(&self, request: Request<'_, Self>) -> Result<GetOut, CodedError> {
        let (ports, input) = (&self.ports, request.input);
        let project = ports.project(input.project)?;
        let shown = ports
            .service
            .get(project, Viewer::Person, InstructionId::new(input.id))?;
        let count = u32::try_from(shown.proposals.len()).unwrap_or(u32::MAX);
        Ok(GetOut {
            schema: INSTRUCTIONS_SCHEMA,
            instruction: InstructionOut::of(&shown.instruction, true, count),
            proposals: shown.proposals.iter().map(ProposalOut::from).collect(),
        })
    }
}

/// The input of `instructions.write`. There is no field for the origin: the server decides it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriteInput {
    /// Id of the project.
    pub project: u64,
    /// The instruction to change; a new one if left out.
    #[serde(default)]
    pub id: Option<u64>,
    /// The title.
    pub title: String,
    /// The text.
    pub body: String,
    /// What it is about.
    pub scope: ScopeIn,
    /// `own` or `project`.
    pub visibility: String,
    /// The revision that was read; required to change an instruction.
    #[serde(default)]
    pub base_revision: Option<u64>,
    /// Why it is written.
    #[serde(default)]
    pub reason: Option<String>,
}

/// The answer of `instructions.write`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WriteOut {
    /// The version of this answer.
    pub schema: u32,
    /// `saved`, or `proposed` if the approved text stayed as it was.
    pub result: &'static str,
    /// The document.
    pub instruction: InstructionOut,
    /// The id of the proposal, if the write became one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposal: Option<u64>,
    /// The revision of the proposal, if the write became one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposal_revision: Option<u64>,
    /// Whether something that looks like a secret was masked.
    pub redacted: bool,
    /// How many proposals the change made outdated.
    pub outdated: u32,
}

/// Writes an instruction. The caller is a person only with the proof of the UI.
pub struct InstructionsWrite {
    pub(super) ports: Arc<InstructionPorts>,
}

impl InstructionsWrite {
    /// Who writes: a person if the call came with the proof of the UI (and may manage the
    /// project, because approved text goes to all agents), otherwise an agent under a fixed name.
    fn writer(&self, request: &Request<'_, Self>) -> Result<Writer, CodedError> {
        if request.ui_proven {
            access::require(request.principal, Permission::Manage)?;
            Ok(Writer::Person(self.ports.person.clone()))
        } else {
            Ok(Writer::Agent(INSTRUCTIONS_REST_AUTHOR.to_owned()))
        }
    }
}

impl Command for InstructionsWrite {
    type Input = WriteInput;
    type Output = WriteOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_WRITE,
        (INSTRUCTIONS_WRITE_TITLE, INSTRUCTIONS_WRITE_DESCRIPTION),
        Permission::Annotate,
    );
    const UI_PROOF: UiProof = UiProof::Optional;

    fn execute(&self, request: Request<'_, Self>) -> Result<WriteOut, CodedError> {
        let writer = self.writer(&request)?;
        let input = request.input;
        let project = self.ports.project(input.project)?;
        let visibility: InstructionVisibility = label(&input.visibility)?;
        let written = self.ports.service.write(
            project,
            &writer,
            WriteRequest {
                id: input.id.map(InstructionId::new),
                content: codeskimr_domain::InstructionContent {
                    title: input.title,
                    body: input.body,
                    reason: input.reason,
                },
                scope: Some(input.scope.scope()?),
                visibility,
                base_revision: input.base_revision,
            },
        )?;
        let (result, instruction, proposal) = match written.saved {
            Saved::Document(instruction) => (INSTRUCTIONS_SAVED, instruction, None),
            Saved::Proposal {
                instruction,
                proposal,
            } => (INSTRUCTIONS_PROPOSED, instruction, Some(proposal)),
        };
        Ok(WriteOut {
            schema: INSTRUCTIONS_SCHEMA,
            result,
            instruction: InstructionOut::of(&instruction, true, 0),
            proposal: proposal.as_ref().map(|found| found.id.get()),
            proposal_revision: proposal.as_ref().map(|found| found.revision),
            redacted: written.redacted,
            outdated: written.outdated,
        })
    }
}

/// The input of `instructions.approve` and `instructions.reject`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct DecideInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the instruction.
    pub id: u64,
    /// The revision the person saw: of the proposal, or of the instruction if it is the proposal.
    pub revision: u64,
    /// The proposal; left out if the instruction itself is the proposal (a new document).
    #[serde(default)]
    pub proposal: Option<u64>,
}

impl DecideInput {
    fn verdict(&self) -> Verdict {
        Verdict {
            id: InstructionId::new(self.id),
            proposal: self.proposal.map(ProposalId::new),
            revision: self.revision,
        }
    }
}

/// The answer of `instructions.approve`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ApproveOut {
    /// The version of this answer.
    pub schema: u32,
    /// The instruction as it is now.
    pub instruction: InstructionOut,
    /// How many other proposals were rejected as outdated.
    pub outdated: u32,
}

/// Approves a proposal.
pub struct InstructionsApprove {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsApprove {
    type Input = DecideInput;
    type Output = ApproveOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_APPROVE,
        (INSTRUCTIONS_APPROVE_TITLE, INSTRUCTIONS_APPROVE_DESCRIPTION),
        Permission::Manage,
    );
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<ApproveOut, CodedError> {
        let input = request.input;
        let project = self.ports.project(input.project)?;
        let changed = self
            .ports
            .service
            .approve(project, input.verdict(), &self.ports.person)?;
        Ok(ApproveOut {
            schema: INSTRUCTIONS_SCHEMA,
            instruction: InstructionOut::of(&changed.instruction, true, 0),
            outdated: changed.outdated,
        })
    }
}

/// The answer of the commands that only say it is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DoneOut {
    /// The version of this answer.
    pub schema: u32,
}

impl DoneOut {
    /// The answer of a command that has done what it was asked.
    const fn done() -> Self {
        Self {
            schema: INSTRUCTIONS_SCHEMA,
        }
    }
}

/// Rejects a proposal.
pub struct InstructionsReject {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsReject {
    type Input = DecideInput;
    type Output = DoneOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_REJECT,
        (INSTRUCTIONS_REJECT_TITLE, INSTRUCTIONS_REJECT_DESCRIPTION),
        Permission::Manage,
    );
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<DoneOut, CodedError> {
        let input = request.input;
        let project = self.ports.project(input.project)?;
        self.ports.service.reject(project, input.verdict())?;
        Ok(DoneOut::done())
    }
}

/// Deletes an instruction.
pub struct InstructionsDelete {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsDelete {
    type Input = GetInput;
    type Output = DoneOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_DELETE,
        (INSTRUCTIONS_DELETE_TITLE, INSTRUCTIONS_DELETE_DESCRIPTION),
        Permission::Manage,
    );
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<DoneOut, CodedError> {
        let id = InstructionId::new(request.input.id);
        let project = self.ports.project(request.input.project)?;
        self.ports
            .service
            .delete(project, id)
            .map(|()| DoneOut::done())
    }
}

/// The answer of the commands of the setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SettingsOut {
    /// The version of this answer.
    pub schema: u32,
    /// What agents may write now: `off`, `proposal` or `direct`.
    pub agent_write: &'static str,
    /// The values the setting takes.
    pub values: Vec<&'static str>,
}

fn settings_out(value: AgentWrite) -> SettingsOut {
    SettingsOut {
        schema: INSTRUCTIONS_SCHEMA,
        agent_write: value.label(),
        values: AgentWrite::ALL.iter().map(|one| one.label()).collect(),
    }
}

/// Shows the setting `instructions.agent_write` of a project.
pub struct InstructionsSettingsGet {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsSettingsGet {
    type Input = ProjectInput;
    type Output = SettingsOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_SETTINGS_GET,
        (
            INSTRUCTIONS_SETTINGS_GET_TITLE,
            INSTRUCTIONS_SETTINGS_GET_DESCRIPTION,
        ),
        Permission::Read,
    );
    const TOKEN_REQUIRED: bool = true;

    fn execute(&self, request: Request<'_, Self>) -> Result<SettingsOut, CodedError> {
        let project = self.ports.project(request.input.project)?;
        Ok(settings_out(self.ports.service.agent_write(project)?))
    }
}

/// The input of `instructions.settings_set`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SettingsSetInput {
    /// Id of the project.
    pub project: u64,
    /// `off`, `proposal` or `direct`.
    pub agent_write: String,
}

/// Sets the setting `instructions.agent_write` of a project.
pub struct InstructionsSettingsSet {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsSettingsSet {
    type Input = SettingsSetInput;
    type Output = SettingsOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_SETTINGS_SET,
        (
            INSTRUCTIONS_SETTINGS_SET_TITLE,
            INSTRUCTIONS_SETTINGS_SET_DESCRIPTION,
        ),
        Permission::Manage,
    );
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<SettingsOut, CodedError> {
        let input = request.input;
        let project = self.ports.project(input.project)?;
        let value: AgentWrite = label(&input.agent_write)?;
        self.ports.service.set_agent_write(project, value)?;
        Ok(settings_out(value))
    }
}
