//! `codeskimr mcp-stats` (ADR 0239): the command `mcp_log.stats` of the registry runs as the local
//! owner, and its answer is printed as text or, with `--json`, as the JSON the REST route returns.

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_cli::McpStatsArgs;
use codeskimr_codes::ErrorCode;
use codeskimr_codes::i18n::{
    CLI_MCP_STATS_ALL_CALLED, CLI_MCP_STATS_CODES, CLI_MCP_STATS_HEAD, CLI_MCP_STATS_LIST,
    CLI_MCP_STATS_NEVER, CLI_MCP_STATS_NONE, CLI_MCP_STATS_REASON, CLI_MCP_STATS_TOOL,
};
use codeskimr_i18n::{FluentArgs, FluentValue};
use codeskimr_screens::mcp_usage::{McpLogStats, McpStatsInput, McpStatsOut, McpToolWire};

use crate::annotations_cli::{Surroundings, say};
use crate::consts::{
    CLI_LINE_BREAK, CLI_LIST_SEPARATOR, STATS_COUNT_MARK, STATS_DAY_MS, STATS_DECIMAL_SEPARATOR,
    STATS_PERCENT_DIVISOR, stats_arg,
};
use crate::wiring::open_store;
use crate::{config_files, principal};

fn head_line(answer: &McpStatsOut, around: &Surroundings<'_>) -> Result<String, CodedError> {
    let per_mille = answer.error_per_mille;
    let mut args = FluentArgs::new();
    args.set(stats_arg::CALLS, FluentValue::from(answer.calls));
    args.set(
        stats_arg::SESSIONS,
        FluentValue::from(answer.sessions_total),
    );
    args.set(
        stats_arg::MEDIAN,
        FluentValue::from(answer.median_calls_per_session),
    );
    args.set(stats_arg::ERRORS, FluentValue::from(answer.errors));
    args.set(
        stats_arg::PERCENT,
        [
            (per_mille / STATS_PERCENT_DIVISOR).to_string(),
            STATS_DECIMAL_SEPARATOR.to_owned(),
            (per_mille % STATS_PERCENT_DIVISOR).to_string(),
        ]
        .concat(),
    );
    args.set(stats_arg::BYTES, FluentValue::from(answer.response_bytes));
    args.set(stats_arg::TOKENS, FluentValue::from(answer.approx_tokens));
    say(around, CLI_MCP_STATS_HEAD, &args)
}

fn tool_line(tool: &McpToolWire, around: &Surroundings<'_>) -> Result<String, CodedError> {
    let mut args = FluentArgs::new();
    args.set(stats_arg::TOOL, tool.tool.clone());
    args.set(stats_arg::CALLS, FluentValue::from(tool.calls));
    args.set(stats_arg::ERRORS, FluentValue::from(tool.errors));
    args.set(stats_arg::MEDIAN, FluentValue::from(tool.median_bytes));
    args.set(stats_arg::HIGH, FluentValue::from(tool.high_bytes));
    args.set(
        stats_arg::DURATION,
        FluentValue::from(tool.median_duration_ms),
    );
    say(around, CLI_MCP_STATS_TOOL, &args)
}

/// The line that names the codes of the failed calls of a tool, if it had any.
fn codes_line(tool: &McpToolWire, around: &Surroundings<'_>) -> Result<Option<String>, CodedError> {
    if tool.error_codes.is_empty() {
        return Ok(None);
    }
    let codes: Vec<String> = tool
        .error_codes
        .iter()
        .map(|entry| {
            [
                entry.code.as_str(),
                STATS_COUNT_MARK,
                &entry.count.to_string(),
            ]
            .concat()
        })
        .collect();
    let mut args = FluentArgs::new();
    args.set(stats_arg::TOOL, tool.tool.clone());
    args.set(stats_arg::CODES, codes.join(CLI_LIST_SEPARATOR));
    say(around, CLI_MCP_STATS_CODES, &args).map(Some)
}

/// The line with the reason of the newest failed call of a tool, if one was stored.
fn reason_line(
    tool: &McpToolWire,
    around: &Surroundings<'_>,
) -> Result<Option<String>, CodedError> {
    let Some(reason) = &tool.last_reason else {
        return Ok(None);
    };
    let mut args = FluentArgs::new();
    args.set(stats_arg::TOOL, tool.tool.clone());
    args.set(stats_arg::REASON, reason.clone());
    say(around, CLI_MCP_STATS_REASON, &args).map(Some)
}

fn never_line(answer: &McpStatsOut, around: &Surroundings<'_>) -> Result<String, CodedError> {
    if answer.never_called.is_empty() {
        return say(around, CLI_MCP_STATS_ALL_CALLED, &FluentArgs::new());
    }
    let mut args = FluentArgs::new();
    args.set(
        stats_arg::TOOLS,
        answer.never_called.join(CLI_LIST_SEPARATOR),
    );
    say(around, CLI_MCP_STATS_NEVER, &args)
}

fn list_line(answer: &McpStatsOut, around: &Surroundings<'_>) -> Result<String, CodedError> {
    let mut args = FluentArgs::new();
    args.set(stats_arg::OFFERED, FluentValue::from(answer.tools_offered));
    args.set(stats_arg::BYTES, FluentValue::from(answer.tool_list_bytes));
    args.set(
        stats_arg::TOKENS,
        FluentValue::from(answer.tool_list_approx_tokens),
    );
    say(around, CLI_MCP_STATS_LIST, &args)
}

fn lines_of(answer: &McpStatsOut, around: &Surroundings<'_>) -> Result<Vec<String>, CodedError> {
    if answer.calls == 0 {
        return Ok(vec![say(around, CLI_MCP_STATS_NONE, &FluentArgs::new())?]);
    }
    let mut lines = vec![head_line(answer, around)?];
    for tool in &answer.tools {
        lines.push(tool_line(tool, around)?);
        lines.extend(codes_line(tool, around)?);
        lines.extend(reason_line(tool, around)?);
    }
    lines.push(never_line(answer, around)?);
    lines.push(list_line(answer, around)?);
    Ok(lines)
}

/// The start of the last `days` days, in milliseconds since the Unix epoch.
fn since_ms(days: u32) -> i64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        });
    now.saturating_sub(i64::from(days).saturating_mul(STATS_DAY_MS))
}

/// Shows what agents do with the MCP tools, added up from the MCP log.
///
/// # Errors
/// Any coded failure of the configuration or the storage, `I18N-201` for a missing text.
pub fn run_mcp_stats(args: &McpStatsArgs, around: &Surroundings<'_>) -> Result<String, CodedError> {
    let config = config_files::load(around.locations, around.global, None)?;
    let store = open_store(around.locations, &config)?;
    let mut registry = Registry::new();
    codeskimr_screens::register_mcp_usage(
        &mut registry,
        store,
        codeskimr_mcp::tool_overview_standard()?,
    )?;
    let input = McpStatsInput {
        client: args.client.clone(),
        tool: args.tool.clone(),
        errors_only: args.errors_only,
        since_ms: args.since_days.map(since_ms),
        ..McpStatsInput::default()
    };
    let answer = registry.execute::<McpLogStats>(&principal::resolve(), input)?;
    if args.json {
        return serde_json::to_string_pretty(&answer)
            .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError));
    }
    Ok(lines_of(&answer, around)?.join(CLI_LINE_BREAK))
}
