//! The explanations that agents write (ADR 0292): the setting that allows it, the text of one
//! symbol for the Explorer, the counters and the deletion. Only a person sets the setting and
//! deletes a text, through the UI. The text of an agent is data: it goes out as plain text and
//! the UI never renders it as markup.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AgentExplanation, AgentExplanationSettings, AgentExplanationStore, CandidateQuery, CodeIndex,
    ExplanationState, ProjectRepository, StateCounts,
};
use codeskimr_application::registry::{Command, CommandDescriptor, Request, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ExplainAgentWrite, Permission, ProjectId, SnapshotId};
use serde::{Deserialize, Serialize};

use crate::architecture::setting_descriptor;
use crate::consts::{
    EXPLAIN_AGENTS_DELETE, EXPLAIN_AGENTS_DELETE_DESCRIPTION, EXPLAIN_AGENTS_DELETE_TITLE,
    EXPLAIN_AGENTS_GET, EXPLAIN_AGENTS_GET_DESCRIPTION, EXPLAIN_AGENTS_GET_TITLE,
    EXPLAIN_AGENTS_SCHEMA, EXPLAIN_AGENTS_SETTINGS_GET, EXPLAIN_AGENTS_SETTINGS_GET_DESCRIPTION,
    EXPLAIN_AGENTS_SETTINGS_GET_TITLE, EXPLAIN_AGENTS_SETTINGS_SET,
    EXPLAIN_AGENTS_SETTINGS_SET_DESCRIPTION, EXPLAIN_AGENTS_SETTINGS_SET_TITLE,
    EXPLAIN_AGENTS_STATE_CURRENT, EXPLAIN_AGENTS_STATE_MISSING, EXPLAIN_AGENTS_STATE_OUTDATED,
};

/// What the commands work through.
pub struct ExplainAgentPorts {
    /// The setting of each project.
    pub settings: Arc<dyn AgentExplanationSettings>,
    /// The kept texts.
    pub store: Arc<dyn AgentExplanationStore>,
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The newest snapshot of a project.
    pub index: Arc<dyn CodeIndex>,
}

/// The counters of one project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct StateCountsOut {
    /// Symbols that have no text of an agent.
    pub missing: u32,
    /// Symbols whose text of an agent is outdated.
    pub outdated: u32,
    /// Symbols whose text of an agent is current.
    pub current: u32,
}

impl From<StateCounts> for StateCountsOut {
    fn from(counts: StateCounts) -> Self {
        Self {
            missing: counts.missing,
            outdated: counts.outdated,
            current: counts.current,
        }
    }
}

/// The answer of the commands of the setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExplainAgentSettingOut {
    /// The version of this answer.
    pub schema: u32,
    /// Whether agents may write now: `off` or `on`.
    pub agent_write: &'static str,
    /// The values the setting takes.
    pub values: Vec<&'static str>,
    /// How many texts of agents the project keeps.
    pub kept: u32,
    /// The counters for the newest snapshot; `None` before the first scan.
    pub counts: Option<StateCountsOut>,
}

/// The input of the commands that name only a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ExplainAgentProject {
    /// Id of the project.
    pub project: u64,
}

/// The input of `explain_agents.settings_set`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ExplainAgentSettingIn {
    /// Id of the project.
    pub project: u64,
    /// `off` or `on`.
    pub agent_write: String,
}

/// The input of the commands that name one symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ExplainAgentSymbol {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol.
    pub symbol: u64,
}

/// The text of an agent for one symbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentTextOut {
    /// The explanation, plain text.
    pub text: String,
    /// What changed and why, if the agent said.
    pub change_note: Option<String>,
    /// The name the client reported; free text, no proof of who wrote it.
    pub client_name: String,
    /// The revision the agent named, if any.
    pub revision: Option<String>,
    /// The day it was written, `YYYY-MM-DD`.
    pub written: String,
    /// `current` or `outdated` against the newest snapshot.
    pub state: &'static str,
}

/// The answer of `explain_agents.get`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExplainAgentTextOut {
    /// The version of this answer.
    pub schema: u32,
    /// The text, `None` if the symbol has none (or is not in the newest snapshot).
    pub explanation: Option<AgentTextOut>,
}

/// The answer of `explain_agents.delete`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ExplainAgentDeleted {
    /// The version of this answer.
    pub schema: u32,
    /// Whether there was a text to delete.
    pub deleted: bool,
}

impl ExplainAgentPorts {
    fn project(&self, id: u64) -> Result<ProjectId, CodedError> {
        let id = ProjectId::new(id);
        self.projects.project(id)?;
        Ok(id)
    }

    fn newest(&self, project: ProjectId) -> Result<Option<SnapshotId>, CodedError> {
        Ok(self
            .index
            .latest_snapshot(project)?
            .map(|snapshot| snapshot.id))
    }

    fn counts(&self, project: ProjectId) -> Result<Option<StateCountsOut>, CodedError> {
        let Some(snapshot) = self.newest(project)? else {
            return Ok(None);
        };
        let query = CandidateQuery {
            project,
            snapshot,
            states: &[],
            path_prefix: None,
            kinds: &[],
            include_tests: false,
            limit: 0,
            offset: 0,
            changed_since: None,
            hot_paths: &[],
        };
        Ok(Some(self.store.candidates(&query)?.counts.into()))
    }

    fn setting(&self, project: ProjectId) -> Result<ExplainAgentSettingOut, CodedError> {
        let value = self.settings.explain_agent_write(project)?;
        Ok(ExplainAgentSettingOut {
            schema: EXPLAIN_AGENTS_SCHEMA,
            agent_write: value.label(),
            values: ExplainAgentWrite::ALL
                .iter()
                .map(|one| one.label())
                .collect(),
            kept: self.store.count(project)?,
            counts: self.counts(project)?,
        })
    }

    /// The setting and the counters of a project.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, or a coded failure of the `STO` group.
    pub fn shown(&self, project: u64) -> Result<ExplainAgentSettingOut, CodedError> {
        self.setting(self.project(project)?)
    }

    /// Sets the setting and answers it as it is now.
    ///
    /// # Errors
    /// `API-101` for a value that is not `off` or `on`, `PRJ-201` for an unknown project, or a
    /// coded failure of the `STO` group.
    pub fn changed(
        &self,
        input: &ExplainAgentSettingIn,
    ) -> Result<ExplainAgentSettingOut, CodedError> {
        let value: ExplainAgentWrite = input
            .agent_write
            .parse()
            .map_err(|_| CodedError::new(ErrorCode::RequestInvalid))?;
        let project = self.project(input.project)?;
        self.settings.set_explain_agent_write(project, value)?;
        self.setting(project)
    }

    /// The text an agent wrote for a symbol of the newest snapshot.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, or a coded failure of the `STO` group.
    pub fn text(&self, input: ExplainAgentSymbol) -> Result<ExplainAgentTextOut, CodedError> {
        let project = self.project(input.project)?;
        let explanation = match self.newest(project)? {
            Some(snapshot) => self.kept_text(project, snapshot, input.symbol)?,
            None => None,
        };
        Ok(ExplainAgentTextOut {
            schema: EXPLAIN_AGENTS_SCHEMA,
            explanation,
        })
    }

    fn kept_text(
        &self,
        project: ProjectId,
        snapshot: SnapshotId,
        symbol: u64,
    ) -> Result<Option<AgentTextOut>, CodedError> {
        let Some(target) = self.store.target(snapshot, symbol)? else {
            return Ok(None);
        };
        let kept = self.store.kept(project, &target)?;
        Ok(kept.map(|kept| text_out(kept, &target.content_hash)))
    }

    /// Deletes the text an agent wrote for a symbol of the newest snapshot.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, or a coded failure of the `STO` group.
    pub fn removed(&self, input: ExplainAgentSymbol) -> Result<ExplainAgentDeleted, CodedError> {
        let project = self.project(input.project)?;
        let target = match self.newest(project)? {
            Some(snapshot) => self.store.target(snapshot, input.symbol)?,
            None => None,
        };
        let deleted = match target {
            Some(target) => self.store.forget(project, &target)?,
            None => false,
        };
        Ok(ExplainAgentDeleted {
            schema: EXPLAIN_AGENTS_SCHEMA,
            deleted,
        })
    }
}

fn text_out(kept: AgentExplanation, current_hash: &str) -> AgentTextOut {
    let state = if kept.content_hash == current_hash {
        ExplanationState::Current
    } else {
        ExplanationState::Outdated
    };
    AgentTextOut {
        text: kept.text,
        change_note: kept.change_note,
        client_name: kept.client_name,
        revision: kept.revision,
        written: kept.written_at.iso_date(),
        state: state_word(state),
    }
}

/// The word that the UI gets for a state.
const fn state_word(state: ExplanationState) -> &'static str {
    match state {
        ExplanationState::Missing => EXPLAIN_AGENTS_STATE_MISSING,
        ExplanationState::Outdated => EXPLAIN_AGENTS_STATE_OUTDATED,
        ExplanationState::Current => EXPLAIN_AGENTS_STATE_CURRENT,
    }
}

/// Shows the setting `explain.agent_write` of a project with the counters.
pub struct ExplainAgentSettingsGet {
    pub(crate) ports: Arc<ExplainAgentPorts>,
}

impl Command for ExplainAgentSettingsGet {
    type Input = ExplainAgentProject;
    type Output = ExplainAgentSettingOut;
    const TOKEN_REQUIRED: bool = true;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            EXPLAIN_AGENTS_SETTINGS_GET,
            EXPLAIN_AGENTS_SETTINGS_GET_TITLE,
            EXPLAIN_AGENTS_SETTINGS_GET_DESCRIPTION,
        ),
        Permission::Read,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports.shown(request.input.project)
    }
}

/// Sets the setting `explain.agent_write` of a project; only the UI can.
pub struct ExplainAgentSettingsSet {
    pub(crate) ports: Arc<ExplainAgentPorts>,
}

impl Command for ExplainAgentSettingsSet {
    type Input = ExplainAgentSettingIn;
    type Output = ExplainAgentSettingOut;
    const UI_PROOF: UiProof = UiProof::Required;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            EXPLAIN_AGENTS_SETTINGS_SET,
            EXPLAIN_AGENTS_SETTINGS_SET_TITLE,
            EXPLAIN_AGENTS_SETTINGS_SET_DESCRIPTION,
        ),
        Permission::Manage,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports.changed(&request.input)
    }
}

/// Shows the text an agent wrote for a symbol.
pub struct ExplainAgentGet {
    pub(crate) ports: Arc<ExplainAgentPorts>,
}

impl Command for ExplainAgentGet {
    type Input = ExplainAgentSymbol;
    type Output = ExplainAgentTextOut;
    const TOKEN_REQUIRED: bool = true;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            EXPLAIN_AGENTS_GET,
            EXPLAIN_AGENTS_GET_TITLE,
            EXPLAIN_AGENTS_GET_DESCRIPTION,
        ),
        Permission::Read,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports.text(request.input)
    }
}

/// Deletes the text an agent wrote for a symbol; only the UI can.
pub struct ExplainAgentDelete {
    pub(crate) ports: Arc<ExplainAgentPorts>,
}

impl Command for ExplainAgentDelete {
    type Input = ExplainAgentSymbol;
    type Output = ExplainAgentDeleted;
    const UI_PROOF: UiProof = UiProof::Required;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            EXPLAIN_AGENTS_DELETE,
            EXPLAIN_AGENTS_DELETE_TITLE,
            EXPLAIN_AGENTS_DELETE_DESCRIPTION,
        ),
        Permission::Manage,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports.removed(request.input)
    }
}
