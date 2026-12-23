//! The commands `mcp_log.settings` and `mcp_log.settings_set` (ADR 0131, ADR 0273): the switch for
//! all of MCP and for each transport, what the log keeps of the parameters and whether it keeps
//! the answers of new calls.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{McpAnswers, McpLog, McpLogKeepSource, McpLogLevel, McpState};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Permission;
use serde::{Deserialize, Serialize};

use crate::consts::{
    MCP_LOG_LEVELS, MCP_LOG_SETTINGS, MCP_LOG_SETTINGS_DESCRIPTION, MCP_LOG_SETTINGS_SET,
    MCP_LOG_SETTINGS_SET_DESCRIPTION, MCP_LOG_SETTINGS_SET_TITLE, MCP_LOG_SETTINGS_TITLE,
    MCP_SETTINGS_SCHEMA,
};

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

fn settings_out(log: &dyn McpLog, keep: &McpLogKeepSource) -> Result<McpSettingsOut, CodedError> {
    let state = log.state()?;
    let held = log.stats()?;
    let limits = keep();
    Ok(McpSettingsOut {
        schema: MCP_SETTINGS_SCHEMA,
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
    /// The log and its switch.
    pub log: Arc<dyn McpLog>,
    /// What the log keeps, read from the settings at every use.
    pub keep: McpLogKeepSource,
}

impl Command for McpLogSettings {
    type Input = ();
    type Output = McpSettingsOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(MCP_LOG_SETTINGS),
        title_key: MCP_LOG_SETTINGS_TITLE,
        description_key: MCP_LOG_SETTINGS_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<McpSettingsOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        settings_out(self.log.as_ref(), &self.keep)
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
    /// The log and its switch.
    pub log: Arc<dyn McpLog>,
    /// What the log keeps, read from the settings at every use.
    pub keep: McpLogKeepSource,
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
        settings_out(self.log.as_ref(), &self.keep)
    }
}
