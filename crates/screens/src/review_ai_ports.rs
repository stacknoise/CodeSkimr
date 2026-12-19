//! What the AI code review (ADR 0257) reads and asks: the ports of the four commands and the
//! trait through which the composition root lets it read symbols.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use codeskimr_application::activity::Activity;
use codeskimr_application::config::ExplainAi;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiExplainer, CodeIndex, CodeOutline, ContentDigest, SourceText, SymbolDetail,
};
use codeskimr_domain::{FolderPath, Principal, SnapshotId};

use crate::explain_inflight::AiInflight;
use crate::review_ai_store::ReviewStore;

/// The masking of the log: the text with every secret of a known shape replaced. A text that it
/// would change is not sent.
pub type Redactor = fn(&str) -> String;

/// The settings `explain.ai` as they count now.
pub type SettingsFn = Arc<dyn Fn() -> ExplainAi + Send + Sync>;

/// Which symbol a review reads: its id or its qualified name, in a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolAsk {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol.
    pub symbol: Option<u64>,
    /// Qualified name of the symbol.
    pub name: Option<String>,
}

/// The whole code of a symbol that has a body or is a type.
#[derive(Debug, Clone)]
pub struct DeclaredCode {
    /// The symbol.
    pub detail: SymbolDetail,
    /// The first line of the symbol, counted from 0.
    pub first_line: u32,
    /// The lines of the symbol alone.
    pub lines: Vec<String>,
}

/// What the review reads from the explorer of the program.
pub trait ReviewReader: Send + Sync {
    /// The newest snapshot of the project.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, `MCP-203` before the first scan.
    fn newest(&self, project: u64) -> Result<SnapshotId, CodedError>;

    /// The symbol that `ask` names.
    ///
    /// # Errors
    /// `SymbolNotFound` or `ToolArgumentsInvalid` if nothing is named.
    fn find(&self, snapshot: SnapshotId, ask: &SymbolAsk) -> Result<SymbolDetail, CodedError>;

    /// The whole code of the symbol that `ask` names, from the file as it is now.
    ///
    /// # Errors
    /// `SymbolHasNoBody` for a symbol without code or a Git source, a coded failure of the read.
    fn declared(&self, principal: Principal, ask: &SymbolAsk) -> Result<DeclaredCode, CodedError>;

    /// The folder of the project; a Git source has none to read from.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, `SymbolHasNoBody` for a Git source.
    fn root(&self, project: u64) -> Result<FolderPath, CodedError>;
}

/// The milliseconds since the Unix epoch.
pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

/// What the four commands need.
pub struct ReviewAiPorts {
    /// Reads the symbol and the folder of the project.
    pub reader: Arc<dyn ReviewReader>,
    /// The index, to walk the members of a unit.
    pub index: Arc<dyn CodeIndex>,
    /// The outline, to find all the parts of a namespace.
    pub outline: Arc<dyn CodeOutline>,
    /// Reads the files of a unit, never out of the root.
    pub text: Arc<dyn SourceText>,
    /// Masks what looks like a secret.
    pub redact: Redactor,
    /// Asks the provider.
    pub provider: Arc<dyn AiExplainer>,
    /// The settings `explain.ai` as they count now.
    pub settings: SettingsFn,
    /// Hashes what the preview shows.
    pub digest: Arc<dyn ContentDigest>,
    /// The requests that run now, shared with the explanation (ADR 0199).
    pub inflight: Arc<AiInflight>,
    /// The list of jobs of the server.
    pub activity: Option<Activity>,
    /// The reviews of this process.
    pub store: Arc<ReviewStore>,
}
