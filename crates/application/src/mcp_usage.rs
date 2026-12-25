//! What agents do with the MCP tools (ADR 0239): the calls of the log are grouped into sessions
//! and added up into figures. The module only reads rows that the log already holds, so it
//! stores nothing and never sees an answer or a parameter.

use std::collections::{BTreeMap, BTreeSet};

use crate::consts::{
    MCP_BYTES_PER_TOKEN, MCP_PER_MILLE, MCP_PERCENTILE_HIGH_PER_MILLE,
    MCP_PERCENTILE_MEDIAN_PER_MILLE, MCP_SESSION_GAP_MS,
};
use crate::ports::McpCall;

/// What the tool list costs a client before it asks for anything (ADR 0239): the names of the
/// tools and the size of the answer of `tools/list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolOverview {
    /// The names of all tools, in the order of the list.
    pub names: Vec<String>,
    /// The bytes of the tool list as JSON, with the descriptions and the schemas of the arguments.
    pub list_bytes: u64,
}

/// The figures of one session: the calls of one client for one project without a pause longer
/// than the gap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSession {
    /// The client of the calls.
    pub client: String,
    /// The project of the calls, `None` if they named none.
    pub project: Option<u64>,
    /// The start of the first call, in milliseconds since the Unix epoch.
    pub first_ms: i64,
    /// The start of the last call.
    pub last_ms: i64,
    /// How many calls the session holds.
    pub calls: u64,
    /// How many of them failed.
    pub errors: u64,
    /// The bytes of all answers.
    pub response_bytes: u64,
    /// How many answers were preliminary.
    pub preliminary: u64,
    /// How many answers came from a snapshot that was out of date.
    pub stale: u64,
    /// The tools the session used, each once.
    pub tools: BTreeSet<String>,
}

/// The figures of one tool over all calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpToolUsage {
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
    /// The codes of the failed calls with how often each occurred, the most frequent first.
    pub error_codes: Vec<(String, u64)>,
    /// The reason of the newest failed call that has one (#2249).
    pub last_reason: Option<String>,
}

/// The figures of all calls.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpUsage {
    /// How many calls were looked at.
    pub calls: u64,
    /// How many of them failed.
    pub errors: u64,
    /// The share of failed calls, in thousandths.
    pub error_per_mille: u64,
    /// The bytes of all answers.
    pub response_bytes: u64,
    /// The bytes of all answers as a rough count of tokens (a fixed number of bytes per token).
    pub approx_tokens: u64,
    /// How many answers said they were preliminary (calls from before ADR 0239 count as not).
    pub preliminary: u64,
    /// The share of preliminary answers, in thousandths.
    pub preliminary_per_mille: u64,
    /// How many answers came from a snapshot that was out of date.
    pub stale: u64,
    /// The share of answers from an out-of-date snapshot, in thousandths.
    pub stale_per_mille: u64,
    /// The sessions, the newest first.
    pub sessions: Vec<McpSession>,
    /// The median number of calls of a session.
    pub median_calls_per_session: u64,
    /// The tools that were called, the most called first.
    pub tools: Vec<McpToolUsage>,
    /// The tools of the server that no call used.
    pub never_called: Vec<String>,
}

/// The figures of every tool that was called, the most called first, and the known tools that no
/// call used.
fn tool_figures(calls: &[McpCall], known_tools: &[&str]) -> (Vec<McpToolUsage>, Vec<String>) {
    let mut by_tool: BTreeMap<&str, Vec<&McpCall>> = BTreeMap::new();
    for call in calls {
        by_tool.entry(call.tool.as_str()).or_default().push(call);
    }
    let mut tools: Vec<McpToolUsage> = by_tool
        .iter()
        .map(|(tool, used)| tool_usage(tool, used))
        .collect();
    tools.sort_by(|a, b| b.calls.cmp(&a.calls).then_with(|| a.tool.cmp(&b.tool)));
    let never_called = known_tools
        .iter()
        .filter(|tool| !by_tool.contains_key(**tool))
        .map(|tool| (*tool).to_owned())
        .collect();
    (tools, never_called)
}

/// How many of `calls` satisfy `test`.
fn count_where(calls: &[McpCall], test: impl Fn(&McpCall) -> bool) -> u64 {
    calls.iter().filter(|call| test(call)).count() as u64
}

/// `bytes` of text as a rough count of tokens.
#[must_use]
pub const fn approx_tokens(bytes: u64) -> u64 {
    bytes / MCP_BYTES_PER_TOKEN
}

/// The sessions of `calls` (in any order): a call joins the open session of its client and
/// project if it starts at most `gap_ms` after the last call of that session.
#[must_use]
pub fn sessions(calls: &[McpCall], gap_ms: i64) -> Vec<McpSession> {
    let mut sorted: Vec<&McpCall> = calls.iter().collect();
    sorted.sort_by_key(|call| call.at_ms);
    let mut open: BTreeMap<(&str, Option<u64>), McpSession> = BTreeMap::new();
    let mut closed = Vec::new();
    for call in sorted {
        let key = (call.client.as_str(), call.project);
        let continues = open
            .get(&key)
            .is_some_and(|session| call.at_ms.saturating_sub(session.last_ms) <= gap_ms);
        if !continues {
            closed.extend(open.remove(&key));
        }
        open.entry(key)
            .or_insert_with(|| McpSession {
                client: call.client.clone(),
                project: call.project,
                first_ms: call.at_ms,
                last_ms: call.at_ms,
                calls: 0,
                errors: 0,
                response_bytes: 0,
                preliminary: 0,
                stale: 0,
                tools: BTreeSet::new(),
            })
            .add(call);
    }
    closed.extend(open.into_values());
    closed.sort_by_key(|session| std::cmp::Reverse(session.first_ms));
    closed
}

impl McpSession {
    fn add(&mut self, call: &McpCall) {
        self.last_ms = call.at_ms;
        self.calls += 1;
        self.errors += u64::from(call.code.is_some());
        self.response_bytes += call.response_bytes;
        self.preliminary += u64::from(call.preliminary);
        self.stale += u64::from(call.stale);
        self.tools.insert(call.tool.clone());
    }
}

/// The value at `per_mille` thousandths of the sorted `values` (0 for an empty list).
fn percentile(values: &[u64], per_mille: u64) -> u64 {
    let Some(last) = values.len().checked_sub(1) else {
        return 0;
    };
    let last = u64::try_from(last).unwrap_or(u64::MAX);
    let index = (last * per_mille).div_ceil(MCP_PER_MILLE);
    values
        .get(usize::try_from(index).unwrap_or(usize::MAX))
        .copied()
        .unwrap_or_default()
}

/// The codes of the failed `calls` with their counts, the most frequent first, equal counts by code.
fn error_codes(calls: &[&McpCall]) -> Vec<(String, u64)> {
    let mut counts: BTreeMap<&str, u64> = BTreeMap::new();
    for code in calls.iter().filter_map(|call| call.code) {
        *counts.entry(code.id()).or_default() += 1;
    }
    let mut codes: Vec<(String, u64)> = counts
        .into_iter()
        .map(|(code, count)| (code.to_owned(), count))
        .collect();
    codes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    codes
}

/// The reason of the newest of the failed `calls` that gave one.
fn last_reason(calls: &[&McpCall]) -> Option<String> {
    calls
        .iter()
        .filter(|call| call.code.is_some())
        .filter_map(|call| call.reason.as_ref().map(|reason| (call.at_ms, reason)))
        .max_by_key(|(at_ms, _)| *at_ms)
        .map(|(_, reason)| reason.clone())
}

/// The figures of one tool from the calls that used it.
fn tool_usage(tool: &str, calls: &[&McpCall]) -> McpToolUsage {
    let mut bytes: Vec<u64> = calls.iter().map(|call| call.response_bytes).collect();
    let mut durations: Vec<u64> = calls.iter().map(|call| call.duration_ms).collect();
    bytes.sort_unstable();
    durations.sort_unstable();
    McpToolUsage {
        tool: tool.to_owned(),
        calls: calls.len() as u64,
        errors: calls.iter().filter(|call| call.code.is_some()).count() as u64,
        response_bytes: bytes.iter().sum(),
        median_bytes: percentile(&bytes, MCP_PERCENTILE_MEDIAN_PER_MILLE),
        high_bytes: percentile(&bytes, MCP_PERCENTILE_HIGH_PER_MILLE),
        median_duration_ms: percentile(&durations, MCP_PERCENTILE_MEDIAN_PER_MILLE),
        error_codes: error_codes(calls),
        last_reason: last_reason(calls),
    }
}

/// The figures of `calls`; `known_tools` are the tools of the server, so the report can name
/// those that nobody called.
#[must_use]
pub fn usage(calls: &[McpCall], known_tools: &[&str]) -> McpUsage {
    let (tools, never_called) = tool_figures(calls, known_tools);
    let all = sessions(calls, MCP_SESSION_GAP_MS);
    let mut per_session: Vec<u64> = all.iter().map(|session| session.calls).collect();
    per_session.sort_unstable();
    let total = calls.len() as u64;
    let errors = count_where(calls, |call| call.code.is_some());
    let response_bytes = calls.iter().map(|call| call.response_bytes).sum();
    let preliminary = calls.iter().filter(|call| call.preliminary).count() as u64;
    let stale = calls.iter().filter(|call| call.stale).count() as u64;
    let per_mille = |part: u64| {
        (part * MCP_PER_MILLE)
            .checked_div(total)
            .unwrap_or_default()
    };
    McpUsage {
        calls: total,
        errors,
        error_per_mille: (errors * MCP_PER_MILLE)
            .checked_div(total)
            .unwrap_or_default(),
        response_bytes,
        approx_tokens: approx_tokens(response_bytes),
        preliminary,
        preliminary_per_mille: per_mille(preliminary),
        stale,
        stale_per_mille: per_mille(stale),
        sessions: all,
        median_calls_per_session: percentile(&per_session, MCP_PERCENTILE_MEDIAN_PER_MILLE),
        tools,
        never_called,
    }
}

#[cfg(test)]
#[path = "mcp_usage_tests.rs"]
mod tests;
