//! The commands of the MCP log and the MCP switch (ADR 0131): the calls that agents made, the
//! switch for all of MCP and for each transport, and what the log keeps of the parameters. The
//! answers of the tools are kept only while the switch `answers` is `keep` (ADR 0273); the lists
//! carry no answer text, `mcp_log.answer` (crate `screens`) returns the one of a call.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::mcp_log_input::McpLogListInput;
use codeskimr_application::ports::{McpCallRow, McpLog, McpLogChoices, McpLogFilter};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, Principal};
use serde::Serialize;
use serde_json::Value;

use super::consts::{
    MCP_LOG_CLEAR, MCP_LOG_CLEAR_DESCRIPTION, MCP_LOG_CLEAR_TITLE, MCP_LOG_EXPORT,
    MCP_LOG_EXPORT_DESCRIPTION, MCP_LOG_EXPORT_TITLE, MCP_LOG_LIST, MCP_LOG_LIST_DESCRIPTION,
    MCP_LOG_LIST_TITLE, MCP_LOG_SCHEMA,
};

/// One call as the screens see it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct McpCallWire {
    /// The row number; newer calls have higher numbers.
    pub id: u64,
    /// When the call started, in milliseconds since the Unix epoch.
    pub at_ms: i64,
    /// The client: name and version, or the label of its program.
    pub client: String,
    /// `stdio` or `http`.
    pub transport: &'static str,
    /// The tool that was called.
    pub tool: String,
    /// The project the call names.
    pub project: Option<u64>,
    /// The symbol the call names, as written.
    pub symbol: Option<String>,
    /// The parameters in the form of the log level; a text that was left out is `{"chars": n}`.
    pub params: Option<Value>,
    /// How long the call took, in milliseconds.
    pub duration_ms: u64,
    /// The size of the answer in bytes.
    pub response_bytes: u64,
    /// The main count of the answer.
    pub result_count: Option<u64>,
    /// The snapshot the answer is based on.
    pub snapshot: Option<u64>,
    /// The code of a failure.
    pub code: Option<&'static str>,
    /// Why the call failed, without any value of the caller (#2249).
    pub reason: Option<String>,
    /// Whether an answer is stored, to be read with `mcp_log.answer` (ADR 0273).
    pub has_answer: bool,
}

fn wire(row: McpCallRow) -> McpCallWire {
    let (call, has_answer) = (row.call, row.has_answer);
    McpCallWire {
        id: row.id,
        at_ms: call.at_ms,
        client: call.client,
        transport: call.transport.label(),
        tool: call.tool,
        project: call.project,
        symbol: call.symbol,
        params: call
            .params
            .as_deref()
            .and_then(|text| serde_json::from_str(text).ok()),
        duration_ms: call.duration_ms,
        response_bytes: call.response_bytes,
        result_count: call.result_count,
        snapshot: call.snapshot,
        code: call.code.map(ErrorCode::id),
        reason: call.reason,
        has_answer,
    }
}

/// The answer of `mcp_log.list` and `mcp_log.export`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct McpLogOut {
    /// The version of this answer.
    pub schema: u32,
    /// The calls, in the order of the sort; the newest first without one.
    pub calls: Vec<McpCallWire>,
    /// How many calls match the filter, before the cut.
    pub matching: u64,
    /// The clients, tools and projects of the whole log, for the dropdowns of the filter.
    pub clients: Vec<String>,
    /// The tools of the whole log.
    pub tools: Vec<String>,
    /// The projects of the whole log.
    pub projects: Vec<u64>,
}

/// The descriptor of a command of the log that only reads.
const fn reading(
    id: &'static str,
    (title_key, description_key): (&'static str, &'static str),
    permission: Permission,
) -> CommandDescriptor {
    CommandDescriptor {
        id: CommandId::new(id),
        title_key,
        description_key,
        shortcut: None,
        read_only: true,
        permission,
    }
}

/// Lists the newest calls that match the filter.
pub struct McpLogList {
    pub(super) log: Arc<dyn McpLog>,
}

impl Command for McpLogList {
    type Input = McpLogListInput;
    type Output = McpLogOut;

    const DESCRIPTOR: CommandDescriptor = reading(
        MCP_LOG_LIST,
        (MCP_LOG_LIST_TITLE, MCP_LOG_LIST_DESCRIPTION),
        Permission::ReadSource,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<McpLogOut, CodedError> {
        read_log(
            self.log.as_ref(),
            *request.principal,
            &request.input.filter()?,
        )
    }
}

/// The calls of the log that match `filter`, as the answer of a command; the caller needs the
/// right to read source text, because parameters can hold some.
fn read_log(
    log: &dyn McpLog,
    principal: Principal,
    filter: &McpLogFilter,
) -> Result<McpLogOut, CodedError> {
    access::require(&principal, Permission::ReadSource)?;
    let McpLogChoices {
        matching,
        clients,
        tools,
        projects,
    } = log.choices(filter)?;
    Ok(McpLogOut {
        schema: MCP_LOG_SCHEMA,
        calls: log.list(filter)?.into_iter().map(wire).collect(),
        matching,
        clients,
        tools,
        projects,
    })
}

/// What the export asks for: every call the log holds now.
fn whole_log(log: &dyn McpLog) -> Result<McpLogFilter, CodedError> {
    Ok(McpLogFilter {
        limit: log.whole_limit()?,
        ..McpLogFilter::default()
    })
}

/// Returns every call of the log, for saving as a file.
pub struct McpLogExport {
    pub(super) log: Arc<dyn McpLog>,
}

impl Command for McpLogExport {
    type Input = ();
    type Output = McpLogOut;

    const DESCRIPTOR: CommandDescriptor = reading(
        MCP_LOG_EXPORT,
        (MCP_LOG_EXPORT_TITLE, MCP_LOG_EXPORT_DESCRIPTION),
        Permission::ReadSource,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<McpLogOut, CodedError> {
        read_log(
            self.log.as_ref(),
            *request.principal,
            &whole_log(self.log.as_ref())?,
        )
    }
}

/// The answer of `mcp_log.clear`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpLogClearOut {
    /// How many calls were deleted.
    pub cleared: u64,
}

/// Deletes every call from the log.
pub struct McpLogClear {
    pub(super) log: Arc<dyn McpLog>,
}

impl Command for McpLogClear {
    type Input = ();
    type Output = McpLogClearOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(MCP_LOG_CLEAR),
        title_key: MCP_LOG_CLEAR_TITLE,
        description_key: MCP_LOG_CLEAR_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<McpLogClearOut, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        Ok(McpLogClearOut {
            cleared: self.log.clear()?,
        })
    }
}

#[cfg(test)]
#[path = "mcp_log_tests.rs"]
mod tests;
