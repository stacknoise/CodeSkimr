//! The setting `instructions.agent_write` of each project, in the catalog (ADR 0153). It lives
//! next to `mcp_state` (ADR 0131) so that every process reads the current value from the same
//! place; a project file cannot set it.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AgentExplanationSettings, ArchitectureSettings, InstructionSettings,
};
use codeskimr_domain::{AgentWrite, ArchitectureWrite, ExplainAgentWrite, ProjectId};
use rusqlite::{OptionalExtension, params};

use super::SqliteStore;
use super::consts::{
    INSTRUCTION_KEY_AGENT_WRITE, INSTRUCTION_KEY_ARCHITECTURE_WRITE, INSTRUCTION_KEY_EXPLAIN_WRITE,
    INSTRUCTION_STATE_DELETE, INSTRUCTION_STATE_DELETE_PROJECT, INSTRUCTION_STATE_GET,
    INSTRUCTION_STATE_SET,
};
use super::registry::Registry;
use crate::codec::column_int;
use crate::error::StorageResult;

impl Registry {
    /// The label stored under `key` for the project, if there is one.
    pub(super) fn state_label(
        &self,
        project: ProjectId,
        key: &str,
    ) -> StorageResult<Option<String>> {
        Ok(self
            .conn()
            .query_row(
                INSTRUCTION_STATE_GET,
                params![column_int(project.get())?, key],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Stores `label` under `key` for the project.
    pub(super) fn set_state_label(
        &self,
        project: ProjectId,
        key: &str,
        label: &str,
    ) -> StorageResult<()> {
        self.conn().execute(
            INSTRUCTION_STATE_SET,
            params![column_int(project.get())?, key, label],
        )?;
        Ok(())
    }

    /// Removes the value stored under `key` for the project; nothing happens if there is none.
    pub(super) fn delete_state(&self, project: ProjectId, key: &str) -> StorageResult<()> {
        self.conn().execute(
            INSTRUCTION_STATE_DELETE,
            params![column_int(project.get())?, key],
        )?;
        Ok(())
    }

    /// What agents may write in the project; `off` if nothing was set or the stored value is one
    /// this version does not know.
    pub(crate) fn instruction_agent_write(&self, project: ProjectId) -> StorageResult<AgentWrite> {
        let value = self.state_label(project, INSTRUCTION_KEY_AGENT_WRITE)?;
        Ok(value
            .and_then(|label| label.parse().ok())
            .unwrap_or(AgentWrite::Off))
    }

    /// Sets what agents may write in the project.
    pub(crate) fn instruction_set_agent_write(
        &self,
        project: ProjectId,
        value: AgentWrite,
    ) -> StorageResult<()> {
        self.set_state_label(project, INSTRUCTION_KEY_AGENT_WRITE, value.label())
    }

    /// What agents may write into the layers and rules; `off` if nothing was set or the stored
    /// value is one this version does not know.
    pub(crate) fn architecture_write(
        &self,
        project: ProjectId,
    ) -> StorageResult<ArchitectureWrite> {
        let value = self.state_label(project, INSTRUCTION_KEY_ARCHITECTURE_WRITE)?;
        Ok(value
            .and_then(|label| label.parse().ok())
            .unwrap_or(ArchitectureWrite::Off))
    }

    /// Sets what agents may write into the layers and rules.
    pub(crate) fn set_architecture_write(
        &self,
        project: ProjectId,
        value: ArchitectureWrite,
    ) -> StorageResult<()> {
        self.set_state_label(project, INSTRUCTION_KEY_ARCHITECTURE_WRITE, value.label())
    }

    /// Whether agents may write explanations; `off` if nothing was set or the stored value is one
    /// this version does not know.
    pub(crate) fn explain_agent_write(
        &self,
        project: ProjectId,
    ) -> StorageResult<ExplainAgentWrite> {
        let value = self.state_label(project, INSTRUCTION_KEY_EXPLAIN_WRITE)?;
        Ok(value
            .and_then(|label| label.parse().ok())
            .unwrap_or(ExplainAgentWrite::Off))
    }

    /// Sets whether agents may write explanations.
    pub(crate) fn set_explain_agent_write(
        &self,
        project: ProjectId,
        value: ExplainAgentWrite,
    ) -> StorageResult<()> {
        self.set_state_label(project, INSTRUCTION_KEY_EXPLAIN_WRITE, value.label())
    }

    /// Forgets the settings of a project that goes.
    pub(crate) fn instruction_forget(&self, project: ProjectId) -> StorageResult<()> {
        self.conn().execute(
            INSTRUCTION_STATE_DELETE_PROJECT,
            params![column_int(project.get())?],
        )?;
        Ok(())
    }
}

impl InstructionSettings for SqliteStore {
    fn agent_write(&self, project: ProjectId) -> Result<AgentWrite, CodedError> {
        self.registry
            .instruction_agent_write(project)
            .map_err(CodedError::from)
    }

    fn set_agent_write(&self, project: ProjectId, value: AgentWrite) -> Result<(), CodedError> {
        self.registry
            .instruction_set_agent_write(project, value)
            .map_err(CodedError::from)
    }
}

impl ArchitectureSettings for SqliteStore {
    fn architecture_write(&self, project: ProjectId) -> Result<ArchitectureWrite, CodedError> {
        self.registry
            .architecture_write(project)
            .map_err(CodedError::from)
    }

    fn set_architecture_write(
        &self,
        project: ProjectId,
        value: ArchitectureWrite,
    ) -> Result<(), CodedError> {
        self.registry
            .set_architecture_write(project, value)
            .map_err(CodedError::from)
    }
}

impl AgentExplanationSettings for SqliteStore {
    fn explain_agent_write(&self, project: ProjectId) -> Result<ExplainAgentWrite, CodedError> {
        self.registry
            .explain_agent_write(project)
            .map_err(CodedError::from)
    }

    fn set_explain_agent_write(
        &self,
        project: ProjectId,
        value: ExplainAgentWrite,
    ) -> Result<(), CodedError> {
        self.registry
            .set_explain_agent_write(project, value)
            .map_err(CodedError::from)
    }
}
