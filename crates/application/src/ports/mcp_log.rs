//! The MCP call log and the MCP switch (ADR 0131; adapter: `codeskimr_storage`, the catalog).
//!
//! A row holds the tool, the client, ids, numbers and the parameters in the form the level of the
//! log allows. The answer of a call is never stored, only its size and its main count.

use codeskimr_codes::ErrorCode;

use crate::consts::{
    MCP_LEVEL_METADATA, MCP_LEVEL_OFF, MCP_LEVEL_PARAMS_FULL, MCP_LEVEL_PARAMS_SHORT,
    MCP_LOG_KEEP_BYTES, MCP_LOG_KEEP_COUNT, MCP_LOG_KEEP_MS, MCP_TRANSPORT_HTTP,
    MCP_TRANSPORT_STDIO,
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
}

impl Default for McpState {
    fn default() -> Self {
        Self {
            enabled: true,
            stdio: true,
            http: true,
            level: McpLogLevel::default(),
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
    /// The code of a failure.
    pub code: Option<ErrorCode>,
}

/// A stored call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCallRow {
    /// The row number; newer calls have higher numbers.
    pub id: u64,
    /// The call.
    pub call: McpCall,
}

/// What the page asks for; an empty filter lists the newest calls.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpLogFilter {
    /// Only this client.
    pub client: Option<String>,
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
    /// At most this many rows.
    pub limit: u32,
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
    /// The limits of the program (ADR 0131).
    pub const STANDARD: Self = Self {
        keep_ms: MCP_LOG_KEEP_MS,
        keep_count: MCP_LOG_KEEP_COUNT,
        keep_bytes: MCP_LOG_KEEP_BYTES,
    };
}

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

    /// The newest rows that match `filter`, newest first.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn list(&self, filter: &McpLogFilter) -> Result<Vec<McpCallRow>, CodedError>;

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
