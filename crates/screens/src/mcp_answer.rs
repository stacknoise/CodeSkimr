//! The command `mcp_log.answer` (ADR 0273): the stored answer of one call of the MCP log. The lists
//! of the log carry no answer text; this command returns it, and because it can hold source code
//! it needs the right to read source text.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::McpLog;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::Permission;
use serde::{Deserialize, Serialize};

use crate::consts::{
    MCP_ANSWER_SCHEMA, MCP_LOG_ANSWER, MCP_LOG_ANSWER_DESCRIPTION, MCP_LOG_ANSWER_TITLE,
};

/// The input of `mcp_log.answer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct McpAnswerInput {
    /// The row number of the call.
    pub id: u64,
}

/// The answer of `mcp_log.answer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpAnswerOut {
    /// The version of this answer.
    pub schema: u32,
    /// The row number of the call.
    pub id: u64,
    /// The stored text of the answer; none if the call has no stored answer.
    pub text: Option<String>,
    /// The stored text was cut at the limit.
    pub cut: bool,
}

/// Returns the stored answer of one call. The text can hold source code, so the caller needs the
/// right to read source text.
pub struct McpLogAnswer {
    /// The log that holds the answers.
    pub log: Arc<dyn McpLog>,
}

impl Command for McpLogAnswer {
    type Input = McpAnswerInput;
    type Output = McpAnswerOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(MCP_LOG_ANSWER),
        title_key: MCP_LOG_ANSWER_TITLE,
        description_key: MCP_LOG_ANSWER_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<McpAnswerOut, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        let id = request.input.id;
        let answer = self.log.answer(id)?;
        Ok(McpAnswerOut {
            schema: MCP_ANSWER_SCHEMA,
            id,
            cut: answer.as_ref().is_some_and(|answer| answer.cut),
            text: answer.map(|answer| answer.text),
        })
    }
}
