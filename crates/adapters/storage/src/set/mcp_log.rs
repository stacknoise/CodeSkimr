//! The MCP call log and the MCP switch in the catalog (ADR 0131).

use std::time::Duration;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    McpAnswer, McpAnswers, McpCall, McpCallRow, McpLog, McpLogChoices, McpLogColumn, McpLogFilter,
    McpLogLevel, McpLogLimits, McpLogSort, McpLogStats, McpState, McpTransport,
};
use codeskimr_codes::ErrorCode;
use rusqlite::{Connection, Row, params};

use super::SqliteStore;
use super::consts::{
    MCP_ANSWER, MCP_ASCENDING, MCP_CLEAR, MCP_CLIENTS, MCP_COUNT_HEAD, MCP_DESCENDING, MCP_FILTER,
    MCP_INSERT, MCP_KEY_ENABLED, MCP_KEY_HTTP, MCP_KEY_LEVEL, MCP_KEY_LOG_ANSWERS, MCP_KEY_STDIO,
    MCP_LIST_HEAD, MCP_ORDER_HEAD, MCP_ORDER_NEWEST, MCP_ORDER_NULL_LAST, MCP_ORDER_TAIL,
    MCP_PROJECTS, MCP_PRUNE_AGE, MCP_PRUNE_BYTES, MCP_PRUNE_COUNT, MCP_SORT_CLIENT,
    MCP_SORT_DURATION, MCP_SORT_PROJECT, MCP_SORT_RESULTS, MCP_SORT_SIZE, MCP_SORT_STATUS,
    MCP_SORT_SYMBOL, MCP_SORT_TIME, MCP_SORT_TOOL, MCP_STATE_LIST, MCP_STATE_SET, MCP_STATS,
    MCP_TOOLS, MCP_VALUE_OFF, MCP_VALUE_ON,
};
use super::registry::Registry;
use crate::codec::{Cols, column_int, id_from};
use crate::consts::BUSY_TIMEOUT_MS;
use crate::error::{StorageError, StorageResult};

/// The size of a call's text, which the byte limit of the log counts.
fn text_bytes(call: &McpCall) -> u64 {
    let text = |value: &Option<String>| value.as_ref().map_or(0, String::len);
    let answer = call.answer.as_ref().map_or(0, |answer| answer.text.len());
    (call.client.len()
        + call.tool.len()
        + text(&call.symbol)
        + text(&call.params)
        + text(&call.reason)
        + answer) as u64
}

impl Registry {
    /// Writes the calls in one transaction. A lock held by another process is waited for at most
    /// `busy_ms`; the usual timeout is restored afterwards.
    pub(crate) fn mcp_insert(&self, calls: &[McpCall], busy_ms: u64) -> StorageResult<()> {
        self.with_busy_limit(busy_ms, |conn| write_calls(conn, calls))
    }

    /// Forgets the calls beyond the limits. A lock held by another process is waited for at most
    /// `busy_ms`, like in [`Registry::mcp_insert`], so the writer thread never stalls on it.
    pub(crate) fn mcp_prune(
        &self,
        now_ms: i64,
        limits: &McpLogLimits,
        busy_ms: u64,
    ) -> StorageResult<()> {
        self.with_busy_limit(busy_ms, |conn| {
            conn.execute(MCP_PRUNE_AGE, params![now_ms, limits.keep_ms])?;
            conn.execute(MCP_PRUNE_COUNT, params![i64::from(limits.keep_count)])?;
            conn.execute(MCP_PRUNE_BYTES, params![column_int(limits.keep_bytes)?])?;
            Ok(())
        })
    }

    /// Runs `work` with a lock wait of at most `busy_ms`; the usual timeout is restored after.
    fn with_busy_limit<T>(
        &self,
        busy_ms: u64,
        work: impl FnOnce(&Connection) -> StorageResult<T>,
    ) -> StorageResult<T> {
        let conn = self.conn();
        conn.busy_timeout(Duration::from_millis(busy_ms))?;
        let done = work(&conn);
        conn.busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MS))?;
        done
    }

    /// The calls that match the filter, sorted before the cut at the limit; the newest first
    /// without a sort.
    pub(crate) fn mcp_list(&self, filter: &McpLogFilter) -> StorageResult<Vec<McpCallRow>> {
        let conn = self.conn();
        let sql = format!(
            "{MCP_LIST_HEAD}{MCP_FILTER}{}",
            order_of(filter.sort.as_ref())
        );
        let mut statement = conn.prepare_cached(&sql)?;
        let rows = statement.query_map(
            params![
                filter.client,
                filter.tool,
                filter.project.map(column_int).transpose()?,
                filter.errors_only,
                filter.since_ms,
                filter.search,
                filter.client_version,
                i64::from(filter.limit)
            ],
            |row| Ok(call_row(row)),
        )?;
        let mut calls = Vec::new();
        for row in rows {
            // A row that this version cannot read (a transport it does not know) is left out.
            if let Ok(call) = row? {
                calls.push(call);
            }
        }
        Ok(calls)
    }

    /// How many calls match the filter and the values of the dropdowns of the page.
    pub(crate) fn mcp_choices(&self, filter: &McpLogFilter) -> StorageResult<McpLogChoices> {
        let conn = self.conn();
        let sql = format!("{MCP_COUNT_HEAD}{MCP_FILTER}");
        let matching: i64 = conn.prepare_cached(&sql)?.query_row(
            params![
                filter.client,
                filter.tool,
                filter.project.map(column_int).transpose()?,
                filter.errors_only,
                filter.since_ms,
                filter.search,
                filter.client_version,
            ],
            |row| row.get(0),
        )?;
        let texts = |sql: &str| -> StorageResult<Vec<String>> {
            let mut statement = conn.prepare_cached(sql)?;
            let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        };
        let mut statement = conn.prepare_cached(MCP_PROJECTS)?;
        let projects = statement
            .query_map([], |row| row.get::<_, i64>(0))?
            .map(|row| id_from(row?))
            .collect::<StorageResult<Vec<_>>>()?;
        Ok(McpLogChoices {
            matching: id_from(matching)?,
            clients: texts(MCP_CLIENTS)?,
            tools: texts(MCP_TOOLS)?,
            projects,
        })
    }

    /// Deletes every call.
    pub(crate) fn mcp_clear(&self) -> StorageResult<u64> {
        Ok(self.conn().execute(MCP_CLEAR, [])? as u64)
    }

    /// The number of calls and the bytes of their text.
    pub(crate) fn mcp_stats(&self) -> StorageResult<McpLogStats> {
        let (rows, bytes): (i64, i64) = self
            .conn()
            .query_row(MCP_STATS, [], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(McpLogStats {
            rows: id_from(rows)?,
            bytes: id_from(bytes)?,
        })
    }

    /// The stored answer of one call; `None` if the call is gone or has none.
    pub(crate) fn mcp_answer(&self, id: u64) -> StorageResult<Option<McpAnswer>> {
        let conn = self.conn();
        let mut statement = conn.prepare_cached(MCP_ANSWER)?;
        let mut rows = statement.query_map(params![column_int(id)?], |row| {
            Ok(McpAnswer {
                text: row.get(0)?,
                cut: row.get(1)?,
            })
        })?;
        Ok(rows.next().transpose()?)
    }

    /// The switch and the level; a value that was never written is the default.
    pub(crate) fn mcp_state(&self) -> StorageResult<McpState> {
        let mut state = McpState::default();
        for (key, value) in self.mcp_state_rows()? {
            apply_value(&mut state, &key, &value);
        }
        Ok(state)
    }

    /// Every row of `mcp_state`: key and value.
    pub(crate) fn mcp_state_rows(&self) -> StorageResult<Vec<(String, String)>> {
        let conn = self.conn();
        let mut statement = conn.prepare_cached(MCP_STATE_LIST)?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Writes the switch and the level.
    pub(crate) fn mcp_set_state(&self, state: McpState) -> StorageResult<()> {
        let conn = self.conn();
        let switch = |on: bool| if on { MCP_VALUE_ON } else { MCP_VALUE_OFF };
        for (key, value) in [
            (MCP_KEY_ENABLED, switch(state.enabled)),
            (MCP_KEY_STDIO, switch(state.stdio)),
            (MCP_KEY_HTTP, switch(state.http)),
            (MCP_KEY_LEVEL, state.level.label()),
            (MCP_KEY_LOG_ANSWERS, switch(state.answers.is_kept())),
        ] {
            conn.execute(MCP_STATE_SET, params![key, value])?;
        }
        Ok(())
    }
}

fn write_calls(conn: &Connection, calls: &[McpCall]) -> StorageResult<()> {
    let transaction = conn.unchecked_transaction()?;
    {
        let mut statement = transaction.prepare_cached(MCP_INSERT)?;
        for call in calls {
            statement.execute(params![
                call.at_ms,
                call.client,
                call.transport.label(),
                call.tool,
                call.project.map(column_int).transpose()?,
                call.symbol,
                call.params,
                column_int(call.duration_ms)?,
                column_int(call.response_bytes)?,
                call.result_count.map(column_int).transpose()?,
                call.snapshot.map(column_int).transpose()?,
                call.code.map(ErrorCode::id),
                column_int(text_bytes(call))?,
                call.preliminary,
                call.stale,
                call.answer.as_ref().map(|answer| answer.text.as_str()),
                call.answer.as_ref().is_some_and(|answer| answer.cut),
                call.reason
            ])?;
        }
    }
    transaction.commit()?;
    Ok(())
}

/// Applies one stored value; a key or a value this version does not know is ignored.
fn apply_value(state: &mut McpState, key: &str, value: &str) {
    let on = value == MCP_VALUE_ON;
    match key {
        MCP_KEY_ENABLED => state.enabled = on,
        MCP_KEY_STDIO => state.stdio = on,
        MCP_KEY_HTTP => state.http = on,
        MCP_KEY_LOG_ANSWERS => state.answers = McpAnswers::from_switch(on),
        MCP_KEY_LEVEL => {
            if let Some(level) = McpLogLevel::from_label(value) {
                state.level = level;
            }
        }
        _ => {}
    }
}

fn call_row(row: &Row<'_>) -> StorageResult<McpCallRow> {
    let cols = Cols::new(row);
    let id = id_from(cols.take()?)?;
    let at_ms = cols.take()?;
    let client = cols.take()?;
    let transport: String = cols.take()?;
    let tool = cols.take()?;
    let project: Option<i64> = cols.take()?;
    let symbol = cols.take()?;
    let params = cols.take()?;
    let (duration_ms, response_bytes): (i64, i64) = (cols.take()?, cols.take()?);
    let (result_count, snapshot): (Option<i64>, Option<i64>) = (cols.take()?, cols.take()?);
    let optional = |value: Option<i64>| value.map(id_from).transpose();
    let outcome = outcome_of(&cols)?;
    Ok(McpCallRow {
        id,
        has_answer: outcome.has_answer,
        call: McpCall {
            at_ms,
            client,
            transport: McpTransport::from_label(&transport).ok_or(StorageError::OutOfRange)?,
            tool,
            project: optional(project)?,
            symbol,
            params,
            duration_ms: id_from(duration_ms)?,
            response_bytes: id_from(response_bytes)?,
            result_count: optional(result_count)?,
            snapshot: optional(snapshot)?,
            preliminary: outcome.preliminary,
            stale: outcome.stale,
            code: outcome.code,
            reason: outcome.reason,
            answer: None,
        },
    })
}

/// The last columns of a row of the list: how the call ended and what the log says about its
/// answer.
struct Outcome {
    code: Option<ErrorCode>,
    reason: Option<String>,
    preliminary: bool,
    stale: bool,
    has_answer: bool,
}

fn outcome_of(cols: &Cols<'_>) -> StorageResult<Outcome> {
    let code: Option<String> = cols.take()?;
    let (preliminary, stale, has_answer) = (cols.take()?, cols.take()?, cols.take()?);
    Ok(Outcome {
        code: code
            .as_deref()
            .and_then(|id| ErrorCode::ALL.iter().copied().find(|code| code.id() == id)),
        reason: cols.take()?,
        preliminary,
        stale,
        has_answer,
    })
}

/// The order and the cut of the list: the sort that was asked for, the newest first without one.
/// Only fixed pieces of text are put together, so no text of a caller reaches the statement.
fn order_of(sort: Option<&McpLogSort>) -> String {
    let Some(sort) = sort else {
        return MCP_ORDER_NEWEST.to_owned();
    };
    let (expression, nullable) = match sort.column {
        McpLogColumn::Time => (MCP_SORT_TIME, false),
        McpLogColumn::Client => (MCP_SORT_CLIENT, false),
        McpLogColumn::Tool => (MCP_SORT_TOOL, false),
        McpLogColumn::Project => (MCP_SORT_PROJECT, true),
        McpLogColumn::Symbol => (MCP_SORT_SYMBOL, true),
        McpLogColumn::Duration => (MCP_SORT_DURATION, false),
        McpLogColumn::Size => (MCP_SORT_SIZE, false),
        McpLogColumn::Results => (MCP_SORT_RESULTS, true),
        McpLogColumn::Status => (MCP_SORT_STATUS, false),
    };
    let direction = if sort.descending {
        MCP_DESCENDING
    } else {
        MCP_ASCENDING
    };
    let missing = if nullable {
        format!("{expression}{MCP_ORDER_NULL_LAST}")
    } else {
        String::new()
    };
    format!("{MCP_ORDER_HEAD}{missing}{expression}{direction}{MCP_ORDER_TAIL}")
}

impl McpLog for SqliteStore {
    fn insert(&self, calls: &[McpCall], busy_ms: u64) -> Result<(), CodedError> {
        self.registry
            .mcp_insert(calls, busy_ms)
            .map_err(CodedError::from)
    }

    fn prune(&self, now_ms: i64, limits: &McpLogLimits, busy_ms: u64) -> Result<(), CodedError> {
        self.registry
            .mcp_prune(now_ms, limits, busy_ms)
            .map_err(CodedError::from)
    }

    fn list(&self, filter: &McpLogFilter) -> Result<Vec<McpCallRow>, CodedError> {
        self.registry.mcp_list(filter).map_err(CodedError::from)
    }

    fn choices(&self, filter: &McpLogFilter) -> Result<McpLogChoices, CodedError> {
        self.registry.mcp_choices(filter).map_err(CodedError::from)
    }

    fn clear(&self) -> Result<u64, CodedError> {
        self.registry.mcp_clear().map_err(CodedError::from)
    }

    fn stats(&self) -> Result<McpLogStats, CodedError> {
        self.registry.mcp_stats().map_err(CodedError::from)
    }

    fn answer(&self, id: u64) -> Result<Option<McpAnswer>, CodedError> {
        self.registry.mcp_answer(id).map_err(CodedError::from)
    }

    fn state(&self) -> Result<McpState, CodedError> {
        self.registry.mcp_state().map_err(CodedError::from)
    }

    fn set_state(&self, state: McpState) -> Result<(), CodedError> {
        self.registry.mcp_set_state(state).map_err(CodedError::from)
    }
}
