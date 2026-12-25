//! The command `mcp_log.stats` (ADR 0239): what agents do with the MCP tools, added up from the
//! calls of the log. It reads the same rows as `mcp_log.list` but passes on only counts and
//! sizes, never a parameter, a symbol or an answer, so the right `read` is enough.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::MAX_MCP_LOG_KEEP_COUNT;
use codeskimr_application::error::CodedError;
use codeskimr_application::mcp_usage::{
    McpSession, McpToolUsage, McpUsage, ToolOverview, approx_tokens, usage,
};
use codeskimr_application::ports::{McpCall, McpLog, McpLogFilter};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::Permission;
use serde::{Deserialize, Serialize};

use crate::consts::{
    MCP_LOG_STATS, MCP_LOG_STATS_DESCRIPTION, MCP_LOG_STATS_TITLE, MCP_STATS_SCHEMA,
    MCP_STATS_SESSIONS_MAX,
};

/// The input of `mcp_log.stats`. It has no `search` and no sort: a search over the symbols and
/// the parameters of the calls would let the counts of this command, which needs only the right
/// `read`, tell what the right to read source text protects.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpStatsInput {
    /// Only this client.
    #[serde(default)]
    pub client: Option<String>,
    /// Only this tool.
    #[serde(default)]
    pub tool: Option<String>,
    /// Only this project.
    #[serde(default)]
    pub project: Option<u64>,
    /// Only calls that failed.
    #[serde(default)]
    pub errors_only: bool,
    /// Only calls from this time on, in milliseconds since the Unix epoch.
    #[serde(default)]
    pub since_ms: Option<i64>,
}

/// One session as the screens see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpSessionWire {
    /// The client of the calls.
    pub client: String,
    /// The project the calls name.
    pub project: Option<u64>,
    /// The start of the first call, in milliseconds since the Unix epoch.
    pub first_ms: i64,
    /// The start of the last call.
    pub last_ms: i64,
    /// How many calls the session holds.
    pub calls: u64,
    /// How many of them failed.
    pub errors: u64,
    /// How many answers were preliminary.
    pub preliminary: u64,
    /// How many answers came from a snapshot that was out of date.
    pub stale: u64,
    /// The bytes of all answers.
    pub response_bytes: u64,
    /// How many different tools the session used.
    pub tools: u64,
}

fn session_wire(session: &McpSession) -> McpSessionWire {
    McpSessionWire {
        client: session.client.clone(),
        project: session.project,
        first_ms: session.first_ms,
        last_ms: session.last_ms,
        calls: session.calls,
        errors: session.errors,
        response_bytes: session.response_bytes,
        preliminary: session.preliminary,
        stale: session.stale,
        tools: session.tools.len() as u64,
    }
}

/// How often one code ended the calls of a tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpErrorCodeWire {
    /// The code of the failure, such as `MCP-202`.
    pub code: String,
    /// How many calls ended with it.
    pub count: u64,
}

/// One tool as the screens see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpToolWire {
    /// The name of the tool.
    pub tool: String,
    /// How many times it was called.
    pub calls: u64,
    /// How many of those calls failed.
    pub errors: u64,
    /// The bytes of all its answers.
    pub response_bytes: u64,
    /// The median size of an answer in bytes.
    pub median_bytes: u64,
    /// The size that 95 of 100 answers do not exceed.
    pub high_bytes: u64,
    /// The median duration in milliseconds.
    pub median_duration_ms: u64,
    /// The codes of the failed calls, the most frequent first.
    pub error_codes: Vec<McpErrorCodeWire>,
    /// The reason of the newest failed call that has one.
    pub last_reason: Option<String>,
}

fn tool_wire(tool: McpToolUsage) -> McpToolWire {
    McpToolWire {
        tool: tool.tool,
        calls: tool.calls,
        errors: tool.errors,
        response_bytes: tool.response_bytes,
        median_bytes: tool.median_bytes,
        high_bytes: tool.high_bytes,
        median_duration_ms: tool.median_duration_ms,
        error_codes: tool
            .error_codes
            .into_iter()
            .map(|(code, count)| McpErrorCodeWire { code, count })
            .collect(),
        last_reason: tool.last_reason,
    }
}

/// The answer of `mcp_log.stats`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpStatsOut {
    /// The version of this answer.
    pub schema: u32,
    /// How many calls were added up.
    pub calls: u64,
    /// How many of them failed.
    pub errors: u64,
    /// The share of failed calls, in thousandths.
    pub error_per_mille: u64,
    /// The bytes of all answers.
    pub response_bytes: u64,
    /// The answers as a rough count of tokens.
    pub approx_tokens: u64,
    /// How many answers said they were preliminary.
    pub preliminary: u64,
    /// The share of preliminary answers, in thousandths.
    pub preliminary_per_mille: u64,
    /// How many answers came from a snapshot that was out of date.
    pub stale: u64,
    /// The share of answers from an out-of-date snapshot, in thousandths.
    pub stale_per_mille: u64,
    /// How many sessions the calls form.
    pub sessions_total: u64,
    /// The median number of calls of a session.
    pub median_calls_per_session: u64,
    /// The newest sessions, at most `MCP_STATS_SESSIONS_MAX`.
    pub sessions: Vec<McpSessionWire>,
    /// The tools that were called, the most called first.
    pub tools: Vec<McpToolWire>,
    /// The tools of the server that no call used.
    pub never_called: Vec<String>,
    /// How many tools the server offers.
    pub tools_offered: u64,
    /// The bytes of the answer of `tools/list`, which every client reads once per session.
    pub tool_list_bytes: u64,
    /// The tool list as a rough count of tokens.
    pub tool_list_approx_tokens: u64,
}

fn out(report: McpUsage, overview: &ToolOverview) -> McpStatsOut {
    let sessions_total = report.sessions.len() as u64;
    McpStatsOut {
        schema: MCP_STATS_SCHEMA,
        calls: report.calls,
        errors: report.errors,
        error_per_mille: report.error_per_mille,
        response_bytes: report.response_bytes,
        approx_tokens: report.approx_tokens,
        preliminary: report.preliminary,
        preliminary_per_mille: report.preliminary_per_mille,
        stale: report.stale,
        stale_per_mille: report.stale_per_mille,
        sessions_total,
        median_calls_per_session: report.median_calls_per_session,
        sessions: report
            .sessions
            .iter()
            .take(MCP_STATS_SESSIONS_MAX)
            .map(session_wire)
            .collect(),
        tools: report.tools.into_iter().map(tool_wire).collect(),
        never_called: report.never_called,
        tools_offered: overview.names.len() as u64,
        tool_list_bytes: overview.list_bytes,
        tool_list_approx_tokens: approx_tokens(overview.list_bytes),
    }
}

/// Adds the calls of the log up into sessions and figures.
pub struct McpLogStats {
    /// The log the calls are read from.
    pub log: Arc<dyn McpLog>,
    /// The tool list of the server, for the names and the size of its answer.
    pub overview: ToolOverview,
}

impl McpLogStats {
    /// The calls the input narrows down to, up to everything the log keeps.
    fn calls(&self, input: McpStatsInput) -> Result<Vec<McpCall>, CodedError> {
        let filter = McpLogFilter {
            client: input.client,
            tool: input.tool,
            project: input.project,
            errors_only: input.errors_only,
            since_ms: input.since_ms,
            limit: MAX_MCP_LOG_KEEP_COUNT,
            ..McpLogFilter::default()
        };
        Ok(self
            .log
            .list(&filter)?
            .into_iter()
            .map(|row| row.call)
            .collect())
    }
}

impl Command for McpLogStats {
    type Input = McpStatsInput;
    type Output = McpStatsOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(MCP_LOG_STATS),
        title_key: MCP_LOG_STATS_TITLE,
        description_key: MCP_LOG_STATS_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<McpStatsOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let names: Vec<&str> = self.overview.names.iter().map(String::as_str).collect();
        let calls = self.calls(request.input)?;
        Ok(out(usage(&calls, &names), &self.overview))
    }
}

#[cfg(test)]
mod tests {
    use super::McpStatsInput;

    #[test]
    fn a_search_over_symbols_and_parameters_is_no_input_of_the_command() {
        let search = serde_json::json!({"search": "secret_name"});
        assert!(serde_json::from_value::<McpStatsInput>(search).is_err());
        let sort = serde_json::json!({"sort": {"column": "time"}});
        assert!(serde_json::from_value::<McpStatsInput>(sort).is_err());
    }
}
