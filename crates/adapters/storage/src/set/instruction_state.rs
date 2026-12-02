//! The setting `instructions.agent_write` of each project, in the catalog (ADR 0153). It lives
//! next to `mcp_state` (ADR 0131) so that every process reads the current value from the same
//! place; a project file cannot set it.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::InstructionSettings;
use codeskimr_domain::{AgentWrite, ProjectId};
use rusqlite::{OptionalExtension, params};

use super::SqliteStore;
use super::consts::{
    INSTRUCTION_KEY_AGENT_WRITE, INSTRUCTION_STATE_DELETE_PROJECT, INSTRUCTION_STATE_GET,
    INSTRUCTION_STATE_SET,
};
use super::registry::Registry;
use crate::codec::column_int;
use crate::error::StorageResult;

impl Registry {
    /// What agents may write in the project; `off` if nothing was set or the stored value is one
    /// this version does not know.
    pub(crate) fn instruction_agent_write(&self, project: ProjectId) -> StorageResult<AgentWrite> {
        let value: Option<String> = self
            .conn()
            .query_row(
                INSTRUCTION_STATE_GET,
                params![column_int(project.get())?, INSTRUCTION_KEY_AGENT_WRITE],
                |row| row.get(0),
            )
            .optional()?;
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
        self.conn().execute(
            INSTRUCTION_STATE_SET,
            params![
                column_int(project.get())?,
                INSTRUCTION_KEY_AGENT_WRITE,
                value.label()
            ],
        )?;
        Ok(())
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
