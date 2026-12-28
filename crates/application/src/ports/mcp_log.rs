//! The MCP call log and the MCP switch (ADR 0131; adapter: `codeskimr_storage`, the catalog).
//!
//! A row holds the tool, the client, ids, numbers and the parameters in the form the level of the
//! log allows. The answer of a call is kept only while the switch `log_answers` is on (ADR 0273);
//! otherwise only its size and its main count are stored.

use codeskimr_codes::ErrorCode;

use crate::consts::{
    BYTES_PER_MIB, MCP_ANSWERS_DISCARD, MCP_ANSWERS_KEEP, MCP_LEVEL_METADATA, MCP_LEVEL_OFF,
    MCP_LEVEL_PARAMS_FULL, MCP_LEVEL_PARAMS_SHORT, MCP_LOG_COLUMN_CLIENT, MCP_LOG_COLUMN_DURATION,
    MCP_LOG_COLUMN_PROJECT, MCP_LOG_COLUMN_RESULTS, MCP_LOG_COLUMN_SIZE, MCP_LOG_COLUMN_STATUS,
    MCP_LOG_COLUMN_SYMBOL, MCP_LOG_COLUMN_TIME, MCP_LOG_COLUMN_TOOL, MCP_MS_PER_DAY,
    MCP_TRANSPORT_HTTP, MCP_TRANSPORT_STDIO,
};
use crate::error::CodedError;

/// The way a call reached the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpTransport {
    /// The process `codeskimr mcp`, started by a client.
    Stdio,
    /// `POST /mcp` of the running app.
    Http,
}

impl McpTransport {
    /// The label stored in the log and shown on the page.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Stdio => MCP_TRANSPORT_STDIO,
            Self::Http => MCP_TRANSPORT_HTTP,
        }
    }

    /// The transport of a stored label.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        [Self::Stdio, Self::Http]
            .into_iter()
            .find(|transport| transport.label() == label)
    }
}

/// What the log keeps of the parameters of a call (ADR 0131).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum McpLogLevel {
    /// Nothing is written.
    Off,
    /// The tool, the project and the symbol, no other parameter.
    Metadata,
    /// Names, paths, numbers and flags; free text only as its length.
    #[default]
    ParamsShort,
    /// The parameters as they came, each text cut at a limit.
    ParamsFull,
}

impl McpLogLevel {
    /// The label stored in the catalog and sent to the screens.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => MCP_LEVEL_OFF,
            Self::Metadata => MCP_LEVEL_METADATA,
            Self::ParamsShort => MCP_LEVEL_PARAMS_SHORT,
            Self::ParamsFull => MCP_LEVEL_PARAMS_FULL,
        }
    }

    /// The level of a stored label.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        [
            Self::Off,
            Self::Metadata,
            Self::ParamsShort,
            Self::ParamsFull,
        ]
        .into_iter()
        .find(|level| level.label() == label)
    }
}

/// Whether the answers of new calls are kept (ADR 0273).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum McpAnswers {
    /// Only the size and the main count of an answer are kept.
    #[default]
    Discard,
    /// The text of the answer is kept, redacted and cut.
    Keep,
}

impl McpAnswers {
    /// The mode of a switch: on keeps the answers.
    #[must_use]
    pub const fn from_switch(on: bool) -> Self {
        if on { Self::Keep } else { Self::Discard }
    }

    /// The label sent to the screens.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Discard => MCP_ANSWERS_DISCARD,
            Self::Keep => MCP_ANSWERS_KEEP,
        }
    }

    /// The mode of a label.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        [Self::Discard, Self::Keep]
            .into_iter()
            .find(|mode| mode.label() == label)
    }

    /// Whether the answers are kept.
    #[must_use]
    pub const fn is_kept(self) -> bool {
        matches!(self, Self::Keep)
    }
}

/// The switch and the level, as every process reads them (ADR 0131).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpState {
    /// The master switch.
    pub enabled: bool,
    /// The flag of the transport stdio.
    pub stdio: bool,
    /// The flag of the transport HTTP.
    pub http: bool,
    /// What the log keeps.
    pub level: McpLogLevel,
    /// What the log keeps of the answers of new calls (ADR 0273).
    pub answers: McpAnswers,
}

impl Default for McpState {
    fn default() -> Self {
        Self {
            enabled: true,
            stdio: true,
            http: true,
            level: McpLogLevel::default(),
            answers: McpAnswers::default(),
        }
    }
}

impl McpState {
    /// Whether a call over `transport` may run: the master switch and the flag of the transport
    /// must both be on.
    #[must_use]
    pub const fn allows(&self, transport: McpTransport) -> bool {
        self.enabled
            && match transport {
                McpTransport::Stdio => self.stdio,
                McpTransport::Http => self.http,
            }
    }
}

/// The text of an answer as the log keeps it (ADR 0273): redacted and cut at a limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAnswer {
    /// The text the client received, after the redaction of the log.
    pub text: String,
    /// The text was cut at the limit of a stored answer.
    pub cut: bool,
}

/// One call of a tool, as the server writes it to the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCall {
    /// When the call started, in milliseconds since the Unix epoch.
    pub at_ms: i64,
    /// The name and version the client announced, or the label of its program.
    pub client: String,
    /// The way the call came.
    pub transport: McpTransport,
    /// The tool that was called.
    pub tool: String,
    /// The project the call names.
    pub project: Option<u64>,
    /// The symbol the call names, as written.
    pub symbol: Option<String>,
    /// The parameters as JSON in the form of the level.
    pub params: Option<String>,
    /// How long the call took, in milliseconds.
    pub duration_ms: u64,
    /// The size of the answer in bytes.
    pub response_bytes: u64,
    /// The main count of the answer (`total`), if the tool has one.
    pub result_count: Option<u64>,
    /// The snapshot the answer is based on.
    pub snapshot: Option<u64>,
    /// The answer said it is preliminary: a guess of the first level that the second level has
    /// not confirmed (ADR 0239).
    pub preliminary: bool,
    /// The answer said that its snapshot is out of date: the folder changed since the scan
    /// (ADR 0239).
    pub stale: bool,
    /// The code of a failure.
    pub code: Option<ErrorCode>,
    /// Why the call failed: the `detail` of the error answer with every quoted text taken out, so
    /// it never holds a value of the caller (#2249).
    pub reason: Option<String>,
    /// The answer, only if the switch `log_answers` was on when the call started.
    pub answer: Option<McpAnswer>,
}

/// A stored call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCallRow {
    /// The row number; newer calls have higher numbers.
    pub id: u64,
    /// The call; its `answer` is never filled by a list, see [`McpLog::answer`].
    pub call: McpCall,
    /// Whether an answer is stored for the call.
    pub has_answer: bool,
}

/// The columns of the log that the list can be sorted by (ADR 0205).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpLogColumn {
    /// When the call started.
    Time,
    /// The client.
    Client,
    /// The tool.
    Tool,
    /// The project.
    Project,
    /// The symbol.
    Symbol,
    /// How long the call took.
    Duration,
    /// The size of the answer.
    Size,
    /// The main count of the answer.
    Results,
    /// The result: ok, or the code of a failure.
    Status,
}

impl McpLogColumn {
    /// Every column.
    pub const ALL: &'static [Self] = &[
        Self::Time,
        Self::Client,
        Self::Tool,
        Self::Project,
        Self::Symbol,
        Self::Duration,
        Self::Size,
        Self::Results,
        Self::Status,
    ];

    /// The label the page uses for the column.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Time => MCP_LOG_COLUMN_TIME,
            Self::Client => MCP_LOG_COLUMN_CLIENT,
            Self::Tool => MCP_LOG_COLUMN_TOOL,
            Self::Project => MCP_LOG_COLUMN_PROJECT,
            Self::Symbol => MCP_LOG_COLUMN_SYMBOL,
            Self::Duration => MCP_LOG_COLUMN_DURATION,
            Self::Size => MCP_LOG_COLUMN_SIZE,
            Self::Results => MCP_LOG_COLUMN_RESULTS,
            Self::Status => MCP_LOG_COLUMN_STATUS,
        }
    }

    /// The column of a label.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|column| column.label() == label)
    }
}

/// How the list is sorted before it is cut: by this column, from the smallest or the largest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpLogSort {
    /// The column to sort by.
    pub column: McpLogColumn,
    /// Largest value (or last text) first.
    pub descending: bool,
}

/// What the page asks for; an empty filter lists the newest calls.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpLogFilter {
    /// Only this client, by its name: a client with any version matches.
    pub client: Option<String>,
    /// Only clients with this version.
    pub client_version: Option<String>,
    /// Only this tool.
    pub tool: Option<String>,
    /// Only this project.
    pub project: Option<u64>,
    /// Only calls that failed.
    pub errors_only: bool,
    /// Only calls at or after this time.
    pub since_ms: Option<i64>,
    /// Only calls whose symbol or parameters contain this text.
    pub search: Option<String>,
    /// The sort before the cut at `limit`; the newest calls first if left out.
    pub sort: Option<McpLogSort>,
    /// At most this many rows.
    pub limit: u32,
}

/// What the page needs besides the rows: how many rows match the filter and the values the
/// dropdowns of the filter offer, over the whole log and not over the rows that were listed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpLogChoices {
    /// How many rows match the filter, before the cut.
    pub matching: u64,
    /// Every client in the log, alphabetically.
    pub clients: Vec<String>,
    /// Every tool in the log, alphabetically.
    pub tools: Vec<String>,
    /// Every project id in the log, ascending.
    pub projects: Vec<u64>,
}

/// The limits that decide which rows are forgotten (ADR 0131).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpLogLimits {
    /// Rows older than this are deleted, in milliseconds.
    pub keep_ms: i64,
    /// At most this many rows are kept.
    pub keep_count: u32,
    /// At most this many bytes of text are kept.
    pub keep_bytes: u64,
}

impl McpLogLimits {
    /// The limits of the settings `[mcp_log]` (ADR 0131): days, calls and megabytes of text.
    #[must_use]
    pub fn new(days: u32, calls: u32, megabytes: u32) -> Self {
        Self {
            keep_ms: i64::from(days).saturating_mul(MCP_MS_PER_DAY),
            keep_count: calls,
            keep_bytes: u64::from(megabytes).saturating_mul(BYTES_PER_MIB),
        }
    }
}

/// Tells what the log keeps now. The settings can change while a process runs, so the pruning and
/// the page "MCP" ask this at every use instead of holding one value (ADR 0131).
pub type McpLogKeepSource = std::sync::Arc<dyn Fn() -> McpLogLimits + Send + Sync>;

/// How much the log holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct McpLogStats {
    /// The number of rows.
    pub rows: u64,
    /// The bytes of text in the rows.
    pub bytes: u64,
}

/// The log of the calls and the switch of all processes. The writing methods are meant for the
/// writer thread of a process, never for the call path.
pub trait McpLog: Send + Sync {
    /// Writes the calls in one transaction, waiting for a lock at most `busy_ms`.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog, also when the catalog stays locked.
    fn insert(&self, calls: &[McpCall], busy_ms: u64) -> Result<(), CodedError>;

    /// Forgets the rows beyond `limits`; the oldest go first. A lock is waited for at most
    /// `busy_ms`.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn prune(&self, now_ms: i64, limits: &McpLogLimits, busy_ms: u64) -> Result<(), CodedError>;

    /// The rows that match `filter`, sorted by `filter.sort` before the cut at the limit; the
    /// newest first without a sort.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn list(&self, filter: &McpLogFilter) -> Result<Vec<McpCallRow>, CodedError>;

    /// The number of rows that match `filter` and the values of the dropdowns of the page.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn choices(&self, filter: &McpLogFilter) -> Result<McpLogChoices, CodedError>;

    /// Deletes every row and returns how many there were.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn clear(&self) -> Result<u64, CodedError>;

    /// The number of rows and their bytes.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn stats(&self) -> Result<McpLogStats, CodedError>;

    /// A limit for a list that asks for every call the log holds now: the number of rows, not the
    /// largest value the setting `mcp_log.keep_count` allows (issue 2167).
    /// The count and the list are two reads: a call that is written between them is not in the
    /// list, which is the state of the log a moment earlier.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn whole_limit(&self) -> Result<u32, CodedError> {
        Ok(u32::try_from(self.stats()?.rows).unwrap_or(u32::MAX))
    }

    /// The stored answer of one call; `None` if the call is not there or has none (ADR 0273).
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn answer(&self, id: u64) -> Result<Option<McpAnswer>, CodedError>;

    /// The switch and the level; the defaults while nothing was written.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn state(&self) -> Result<McpState, CodedError>;

    /// Writes the switch and the level.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn set_state(&self, state: McpState) -> Result<(), CodedError>;
}

/// What the MCP server needs of the log and the switch while it runs a call: both are cheap and
/// never wait for the catalog.
pub trait McpObserver: Send + Sync {
    /// The switch and the level as they stand now.
    fn state(&self) -> McpState;

    /// Hands a call to the log; the call is dropped if the log cannot take it.
    fn record(&self, call: McpCall);
}
