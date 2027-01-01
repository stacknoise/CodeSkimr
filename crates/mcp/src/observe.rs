//! What the server tells the call log about a call, and the switch (ADR 0131).
//!
//! The shaping of the parameters is a pure function of the level, so it is tested without any
//! protocol. The answer of a call is looked at beyond its size, its count and its code only while
//! the switch `log_answers` is on (ADR 0273); then its text is kept, cut at a limit.

use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use codeskimr_application::ports::{
    McpAnswer, McpCall, McpLogLevel, McpObserver, McpState, McpTransport,
};
use codeskimr_codes::ErrorCode;
use rmcp::model::{CallToolResult, ContentBlock, JsonObject};
use rmcp::service::{RequestContext, RoleServer};
use serde_json::{Map, Value};

use crate::consts::{
    ANSWER_BLOCK_SEPARATOR, ANSWER_CODE, ANSWER_LINE_BREAK, ANSWER_LINE_MIN, ANSWER_PARAMS,
    ANSWER_PRELIMINARY, ANSWER_SNAPSHOT, ANSWER_SNAPSHOT_ID, ANSWER_STALE, ANSWER_TOKEN_CHARS,
    ANSWER_TOTAL, ARG_BRANCH, ARG_PLAN_TEXT, ARG_SNIPPET, ARG_TRACE_TEXT, CLIENT_SEPARATOR,
    CLIENT_UNKNOWN, LOG_ANSWER_TEXT_MAX, LOG_CHARS_KEY, LOG_PARAMS_TEXT_MAX, LOG_TEXT_MAX,
    PARAM_DETAIL, PARAM_PROJECT, PARAM_SYMBOL, REASON_MASK, REASON_QUOTES, REASON_SPACE,
    RESOURCE_LOG_PREFIX, RESOURCE_LOG_UNKNOWN, TOOL_GET_WORK_FEEDBACK, TOOL_SUBMIT_PLAN,
    TOOL_TRACE_TO_CODE,
};
use crate::resources;

/// The log and the switch of a server, and the way its calls arrive.
#[derive(Clone)]
pub(crate) struct Observed {
    pub(crate) observer: Arc<dyn McpObserver>,
    pub(crate) transport: McpTransport,
}

impl Observed {
    /// The switch and the level as they stand now.
    pub(crate) fn state(&self) -> McpState {
        self.observer.state()
    }
}

/// What is known of a call before it runs.
pub(crate) struct Pending {
    started: Instant,
    at_ms: i64,
    client: String,
    transport: McpTransport,
    tool: String,
    shaped: Shaped,
    keep_answer: bool,
}

/// The parts of the arguments the log keeps.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Shaped {
    pub(crate) project: Option<u64>,
    pub(crate) symbol: Option<String>,
    pub(crate) params: Option<String>,
}

/// How a call ended, as the log needs it.
pub(crate) struct Outcome {
    pub(crate) result: CallToolResult,
    pub(crate) code: Option<ErrorCode>,
}

impl Pending {
    /// Notes the start of a call; `None` if the level keeps nothing. The answer is kept only if
    /// `state` says so now: a call that starts while the switch is off never gets one.
    pub(crate) fn begin(
        observed: &Observed,
        state: McpState,
        context: &RequestContext<RoleServer>,
        (tool, arguments): (&str, Option<&JsonObject>),
    ) -> Option<Self> {
        (state.level != McpLogLevel::Off).then(|| {
            Self::started_now(
                (observed, state, context),
                tool.to_owned(),
                shape_of_call(tool, state.level, arguments),
            )
        })
    }

    /// A call that starts now: the facts the log notes before it runs.
    fn started_now(
        (observed, state, context): (&Observed, McpState, &RequestContext<RoleServer>),
        tool: String,
        shaped: Shaped,
    ) -> Self {
        Self {
            keep_answer: keeps_answer(state.answers.is_kept(), &tool),
            started: Instant::now(),
            at_ms: now_ms(),
            client: client_name(context),
            transport: observed.transport,
            tool,
            shaped,
        }
    }

    /// Notes the start of a read of a resource, logged like a tool call named `resource:<kind>`
    /// with the project of the URI. The URI and the document are never kept; `None` if the level
    /// keeps nothing.
    pub(crate) fn begin_read(
        observed: &Observed,
        state: McpState,
        context: &RequestContext<RoleServer>,
        uri: &str,
    ) -> Option<Self> {
        let parsed = resources::parse(uri);
        let tool = parsed.map_or_else(
            || RESOURCE_LOG_UNKNOWN.to_owned(),
            |(_, kind)| [RESOURCE_LOG_PREFIX, kind.name()].concat(),
        );
        let shaped = Shaped {
            project: parsed.map(|(project, _)| project),
            ..Shaped::default()
        };
        (state.level != McpLogLevel::Off)
            .then(|| Self::started_now((observed, state, context), tool, shaped))
    }

    /// Names the project the server falls back to for a call that named none, so the log shows
    /// the project the call really used (ADR 0131).
    #[must_use]
    pub(crate) fn with_default_project(mut self, default: Option<u64>) -> Self {
        self.shaped.project = self.shaped.project.or(default);
        self
    }

    /// The row of the log for the finished call.
    pub(crate) fn finish(self, outcome: &Outcome) -> McpCall {
        let structured = outcome.result.structured_content.as_ref();
        let result_count = structured
            .and_then(|answer| answer.get(ANSWER_TOTAL))
            .and_then(Value::as_u64);
        let snapshot = structured
            .and_then(|answer| answer.get(ANSWER_SNAPSHOT))
            .and_then(|snapshot| snapshot.get(ANSWER_SNAPSHOT_ID))
            .and_then(Value::as_u64);
        let flags = Flags {
            preliminary: flag_at(structured, &[ANSWER_PRELIMINARY]),
            stale: flag_at(structured, &[ANSWER_SNAPSHOT, ANSWER_STALE]),
        };
        let answer = self
            .keep_answer
            .then(|| answer_text(&outcome.result))
            .flatten();
        self.row(
            (answer_bytes(&outcome.result), result_count, snapshot),
            flags,
            (outcome.code, reason_of(outcome), answer),
        )
    }

    /// The row of the log for a finished read: its size in bytes, its code if it failed and the
    /// text that was read.
    pub(crate) fn finish_read(
        self,
        bytes: u64,
        code: Option<ErrorCode>,
        text: Option<&str>,
    ) -> McpCall {
        let answer = text
            .filter(|_| self.keep_answer)
            .map(|text| fit_answer(text.to_owned()));
        self.row((bytes, None, None), Flags::default(), (code, None, answer))
    }

    /// The row from what the call noted at its start and how it ended: the size of the answer, the
    /// count of its results and its snapshot.
    fn row(
        self,
        (bytes, result_count, snapshot): (u64, Option<u64>, Option<u64>),
        flags: Flags,
        (code, reason, answer): (Option<ErrorCode>, Option<String>, Option<McpAnswer>),
    ) -> McpCall {
        McpCall {
            at_ms: self.at_ms,
            client: self.client,
            transport: self.transport,
            tool: self.tool,
            project: self.shaped.project,
            symbol: self.shaped.symbol,
            params: self.shaped.params,
            duration_ms: u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX),
            response_bytes: bytes,
            result_count,
            snapshot,
            preliminary: flags.preliminary,
            stale: flags.stale,
            code,
            reason,
            answer,
        }
    }
}

/// The text with every control character gone, so it cannot move the cursor or color the console
/// of `mcp-stats`; a line break or a tab becomes a space.
fn plain(text: &str) -> String {
    text.chars()
        .filter_map(|c| match (c.is_control(), c.is_whitespace()) {
            (false, _) => Some(c),
            (true, true) => Some(REASON_SPACE),
            (true, false) => None,
        })
        .collect()
}

/// The reason a failed call gives: the `detail` of its error answer, without any quoted text, which
/// can be a value of the caller (the message of a parser names the value it did not accept).
fn reason_of(outcome: &Outcome) -> Option<String> {
    outcome.code?;
    let detail = outcome
        .result
        .structured_content
        .as_ref()?
        .get(ANSWER_PARAMS)?
        .get(PARAM_DETAIL)?
        .as_str()?;
    let mut text = String::new();
    let mut inside = false;
    for part in detail.split(REASON_QUOTES) {
        text.push_str(if inside { REASON_MASK } else { part });
        inside = !inside;
    }
    Some(plain(&text))
}

/// The two flags an answer can carry about how far it can be trusted (ADR 0239).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Flags {
    pub(crate) preliminary: bool,
    pub(crate) stale: bool,
}

/// Whether the answer holds `true` at the path of keys; a missing key or another value is no.
fn flag_at(answer: Option<&Value>, path: &[&str]) -> bool {
    path.iter()
        .fold(answer, |value, key| value.and_then(|inner| inner.get(*key)))
        .and_then(Value::as_bool)
        .unwrap_or_default()
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or_default()
}

/// The size of the answer: the text the client receives.
fn answer_bytes(result: &CallToolResult) -> u64 {
    result
        .content
        .iter()
        .map(|block| match block {
            ContentBlock::Text(text) => text.text.len() as u64,
            _ => 0,
        })
        .sum()
}

/// The text of the answer, cut for the log; `None` if the answer has no text.
fn answer_text(result: &CallToolResult) -> Option<McpAnswer> {
    let texts = result
        .content
        .iter()
        .filter_map(|block| match block {
            ContentBlock::Text(text) => Some(text.text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    (!texts.is_empty()).then(|| fit_answer(texts.join(ANSWER_BLOCK_SEPARATOR)))
}

/// `text` cut at `LOG_ANSWER_TEXT_MAX` bytes (ADR 0273).
///
/// A cut text ends at the last line break before the limit, so that no fragment of a secret that
/// the cut split stays at its end; the redaction of the log only finds a secret that is whole.
/// A text without a line break in its second half (compact JSON) loses the run of characters that
/// a token is made of at its end instead, so a half token is never kept.
#[must_use]
pub fn fit_answer(text: String) -> McpAnswer {
    if text.len() <= LOG_ANSWER_TEXT_MAX {
        return McpAnswer { text, cut: false };
    }
    let kept = cut(&text, LOG_ANSWER_TEXT_MAX);
    let by_line = kept
        .rfind(ANSWER_LINE_BREAK)
        .filter(|end| *end >= ANSWER_LINE_MIN);
    let whole = by_line.map_or_else(
        || kept.trim_end_matches(|c: char| c.is_alphanumeric() || ANSWER_TOKEN_CHARS.contains(c)),
        |end| &kept[..end],
    );
    McpAnswer {
        text: whole.to_owned(),
        cut: true,
    }
}

/// The code an error answer carries.
pub(crate) fn code_of(answer: &CallToolResult) -> Option<ErrorCode> {
    let id = answer
        .structured_content
        .as_ref()?
        .get(ANSWER_CODE)?
        .as_str()?;
    ErrorCode::ALL.iter().copied().find(|code| code.id() == id)
}

/// The name and version the client announced (stdio), or the `User-Agent` (HTTP, where the
/// handshake of a session is missing).
pub(crate) fn client_name(context: &RequestContext<RoleServer>) -> String {
    if let Some(info) = context.peer.peer_info() {
        let client = &info.client_info;
        return [client.name.as_str(), client.version.as_str()].join(&CLIENT_SEPARATOR.to_string());
    }
    context
        .extensions
        .get::<http::request::Parts>()
        .and_then(|parts| parts.headers.get(http::header::USER_AGENT))
        .and_then(|agent| agent.to_str().ok())
        .map_or_else(|| CLIENT_UNKNOWN.to_owned(), str::to_owned)
}

/// The project, the symbol and the parameters in the form `level` allows.
/// Whether the answer of `tool` may be kept in the log: the answer of `trace_to_code` names the
/// frames of the pasted text, so it never is (ADR 0311).
pub(crate) fn keeps_answer(switched_on: bool, tool: &str) -> bool {
    switched_on && tool != TOOL_TRACE_TO_CODE && tool != TOOL_GET_WORK_FEEDBACK
}

/// The arguments of `tool` that are foreign input: the log keeps their length only.
fn foreign_arguments(tool: &str) -> &'static [&'static str] {
    match tool {
        TOOL_TRACE_TO_CODE => &[ARG_TRACE_TEXT],
        TOOL_SUBMIT_PLAN => &[ARG_PLAN_TEXT, ARG_BRANCH],
        TOOL_GET_WORK_FEEDBACK => &[ARG_BRANCH],
        _ => &[],
    }
}

/// The parameters of a call of the tool `tool`: the pasted text of `trace_to_code` is foreign
/// input and becomes its length at every level (ADR 0311), whatever the key of another tool.
pub(crate) fn shape_of_call(
    tool: &str,
    level: McpLogLevel,
    arguments: Option<&JsonObject>,
) -> Shaped {
    let mut hidden = arguments.cloned().unwrap_or_default();
    for key in foreign_arguments(tool) {
        if let Some(text) = hidden.get(*key).and_then(Value::as_str) {
            let mut length = Map::new();
            length.insert(LOG_CHARS_KEY.to_owned(), text.chars().count().into());
            hidden.insert((*key).to_owned(), Value::Object(length));
        }
    }
    shape(level, arguments.map(|_| &hidden))
}

pub(crate) fn shape(level: McpLogLevel, arguments: Option<&JsonObject>) -> Shaped {
    let Some(arguments) = arguments else {
        return Shaped::default();
    };
    let params = match level {
        McpLogLevel::ParamsShort | McpLogLevel::ParamsFull => {
            let kept = arguments
                .iter()
                .map(|(key, value)| (key.clone(), keep(level, key, value)))
                .collect::<Map<String, Value>>();
            serde_json::to_string(&kept).ok().map(fit_row)
        }
        McpLogLevel::Off | McpLogLevel::Metadata => None,
    };
    Shaped {
        project: arguments.get(PARAM_PROJECT).and_then(number_of),
        symbol: arguments.get(PARAM_SYMBOL).map(text_of),
        params,
    }
}

/// The parameters of one row: at most `LOG_PARAMS_TEXT_MAX` bytes in all. Longer parameters are
/// replaced by their length, so that the row stays valid JSON and the size of a row is bounded.
fn fit_row(params: String) -> String {
    if params.len() <= LOG_PARAMS_TEXT_MAX {
        return params;
    }
    let mut length = Map::new();
    length.insert(LOG_CHARS_KEY.to_owned(), params.chars().count().into());
    Value::Object(length).to_string()
}

fn number_of(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
}

fn text_of(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// One value of the parameters: texts that are free text become their length at the short level
/// and are cut at the full level; everything else stays.
fn keep(level: McpLogLevel, key: &str, value: &Value) -> Value {
    match value {
        Value::String(text) => keep_text(level, key, text),
        Value::Array(items) => Value::Array(items.iter().map(|v| keep(level, key, v)).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .map(|(name, v)| (name.clone(), keep(level, name, v)))
                .collect(),
        ),
        other => other.clone(),
    }
}

fn keep_text(level: McpLogLevel, key: &str, text: &str) -> Value {
    if level == McpLogLevel::ParamsFull {
        return Value::String(cut(text, LOG_PARAMS_TEXT_MAX).to_owned());
    }
    if key == ARG_SNIPPET || text.chars().count() > LOG_TEXT_MAX {
        let mut length = Map::new();
        length.insert(LOG_CHARS_KEY.to_owned(), text.chars().count().into());
        return Value::Object(length);
    }
    Value::String(text.to_owned())
}

/// `text` cut at `max` bytes, at a character boundary.
fn cut(text: &str, max: usize) -> &str {
    let mut end = max.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

#[cfg(test)]
#[path = "observe_tests.rs"]
mod tests;
