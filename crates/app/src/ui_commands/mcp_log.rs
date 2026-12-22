//! The commands of the MCP log and the MCP switch (ADR 0131): the calls that agents made, the
//! switch for all of MCP and for each transport, and what the log keeps of the parameters. The
//! answers of the tools are kept only while the switch `log_answers` is on (ADR 0273); the lists
//! carry no answer text, `mcp_log.answer` returns the one of a call.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::mcp_log_input::McpLogListInput;
use codeskimr_application::ports::{
    McpAnswers, McpCallRow, McpLog, McpLogChoices, McpLogFilter, McpLogLevel, McpLogLimits,
    McpState,
};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, Principal};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::consts::{
    MCP_LOG_ANSWER, MCP_LOG_ANSWER_DESCRIPTION, MCP_LOG_ANSWER_TITLE, MCP_LOG_CLEAR,
    MCP_LOG_CLEAR_DESCRIPTION, MCP_LOG_CLEAR_TITLE, MCP_LOG_EXPORT, MCP_LOG_EXPORT_DESCRIPTION,
    MCP_LOG_EXPORT_TITLE, MCP_LOG_LEVELS, MCP_LOG_LIST, MCP_LOG_LIST_DESCRIPTION,
    MCP_LOG_LIST_TITLE, MCP_LOG_SCHEMA, MCP_LOG_SETTINGS, MCP_LOG_SETTINGS_DESCRIPTION,
    MCP_LOG_SETTINGS_SET, MCP_LOG_SETTINGS_SET_DESCRIPTION, MCP_LOG_SETTINGS_SET_TITLE,
    MCP_LOG_SETTINGS_TITLE,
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

/// What the export asks for: every call the log keeps.
fn whole_log() -> McpLogFilter {
    McpLogFilter {
        limit: McpLogLimits::STANDARD.keep_count,
        ..McpLogFilter::default()
    }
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
        read_log(self.log.as_ref(), *request.principal, &whole_log())
    }
}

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
    pub(super) log: Arc<dyn McpLog>,
}

impl Command for McpLogAnswer {
    type Input = McpAnswerInput;
    type Output = McpAnswerOut;

    const DESCRIPTOR: CommandDescriptor = reading(
        MCP_LOG_ANSWER,
        (MCP_LOG_ANSWER_TITLE, MCP_LOG_ANSWER_DESCRIPTION),
        Permission::ReadSource,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<McpAnswerOut, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        let id = request.input.id;
        let answer = self.log.answer(id)?;
        Ok(McpAnswerOut {
            schema: MCP_LOG_SCHEMA,
            id,
            cut: answer.as_ref().is_some_and(|answer| answer.cut),
            text: answer.map(|answer| answer.text),
        })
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

/// The answer of `mcp_log.settings`: the switch, the level and what the log holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpSettingsOut {
    /// The version of this answer.
    pub schema: u32,
    /// The master switch.
    pub enabled: bool,
    /// The flag of stdio.
    pub stdio: bool,
    /// The flag of HTTP.
    pub http: bool,
    /// The level now: `off`, `metadata`, `params_short` or `params_full`.
    pub level: &'static str,
    /// `keep` if the answers of new calls are kept, else `discard` (ADR 0273).
    pub answers: &'static str,
    /// The levels that can be chosen, from nothing to everything.
    pub levels: Vec<&'static str>,
    /// The number of calls in the log.
    pub rows: u64,
    /// The bytes of text in the log.
    pub bytes: u64,
    /// Calls older than this many milliseconds are forgotten.
    pub keep_ms: i64,
    /// At most this many calls are kept.
    pub keep_count: u32,
    /// At most this many bytes of text are kept.
    pub keep_bytes: u64,
}

fn settings_out(log: &dyn McpLog) -> Result<McpSettingsOut, CodedError> {
    let state = log.state()?;
    let held = log.stats()?;
    let limits = McpLogLimits::STANDARD;
    Ok(McpSettingsOut {
        schema: MCP_LOG_SCHEMA,
        enabled: state.enabled,
        stdio: state.stdio,
        http: state.http,
        level: state.level.label(),
        answers: state.answers.label(),
        levels: MCP_LOG_LEVELS.iter().map(|level| level.label()).collect(),
        rows: held.rows,
        bytes: held.bytes,
        keep_ms: limits.keep_ms,
        keep_count: limits.keep_count,
        keep_bytes: limits.keep_bytes,
    })
}

/// Shows the switch and the log settings.
pub struct McpLogSettings {
    pub(super) log: Arc<dyn McpLog>,
}

impl Command for McpLogSettings {
    type Input = ();
    type Output = McpSettingsOut;

    const DESCRIPTOR: CommandDescriptor = reading(
        MCP_LOG_SETTINGS,
        (MCP_LOG_SETTINGS_TITLE, MCP_LOG_SETTINGS_DESCRIPTION),
        Permission::Read,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<McpSettingsOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        settings_out(self.log.as_ref())
    }
}

/// The input of `mcp_log.settings_set`: what is not given stays as it is.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct McpSettingsInput {
    /// The master switch.
    #[serde(default)]
    pub enabled: Option<bool>,
    /// The flag of stdio.
    #[serde(default)]
    pub stdio: Option<bool>,
    /// The flag of HTTP.
    #[serde(default)]
    pub http: Option<bool>,
    /// The level of the log.
    #[serde(default)]
    pub level: Option<String>,
    /// `keep` or `discard`: whether the answers of new calls are kept.
    #[serde(default)]
    pub answers: Option<String>,
}

/// Changes the switch or the log level.
pub struct McpLogSettingsSet {
    pub(super) log: Arc<dyn McpLog>,
}

impl McpLogSettingsSet {
    /// The state with the changes of `input`; a level that does not exist is `API-101`.
    fn changed(state: McpState, input: McpSettingsInput) -> Result<McpState, CodedError> {
        let level = match input.level {
            Some(label) => McpLogLevel::from_label(&label)
                .ok_or_else(|| CodedError::new(ErrorCode::RequestInvalid))?,
            None => state.level,
        };
        let answers = match input.answers {
            Some(label) => McpAnswers::from_label(&label)
                .ok_or_else(|| CodedError::new(ErrorCode::RequestInvalid))?,
            None => state.answers,
        };
        Ok(McpState {
            enabled: input.enabled.unwrap_or(state.enabled),
            stdio: input.stdio.unwrap_or(state.stdio),
            http: input.http.unwrap_or(state.http),
            level,
            answers,
        })
    }
}

impl Command for McpLogSettingsSet {
    type Input = McpSettingsInput;
    type Output = McpSettingsOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(MCP_LOG_SETTINGS_SET),
        title_key: MCP_LOG_SETTINGS_SET_TITLE,
        description_key: MCP_LOG_SETTINGS_SET_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<McpSettingsOut, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let state = Self::changed(self.log.state()?, request.input)?;
        self.log.set_state(state)?;
        settings_out(self.log.as_ref())
    }
}

#[cfg(test)]
#[path = "mcp_log_tests.rs"]
mod tests;
