//! Errors of the indexer adapter, each mapped to one registered code.

use codeskimr_application::ports::ToolProblem;
use codeskimr_codes::{Coded, ErrorCode};

/// Why an indexer did not deliver an index. The index of level 1 stays in every case.
#[derive(Debug, thiserror::Error)]
pub enum IndexerError {
    /// The indexer or a tool of its toolchain is missing or too old.
    #[error("{}", ErrorCode::IndexerUnavailable.description())]
    Unavailable(Vec<ToolProblem>),
    /// The run took longer than `level2.timeout_seconds`.
    #[error("{}", ErrorCode::IndexerTimeout.description())]
    Timeout {
        /// The end of the console output, after redaction, for the log.
        excerpt: String,
    },
    /// The run wrote more than `level2.max_output_bytes`.
    #[error("{}", ErrorCode::IndexerOutputTooLarge.description())]
    OutputTooLarge,
    /// The run used more than `level2.max_memory_mb`.
    #[error("{}", ErrorCode::IndexerMemoryLimit.description())]
    MemoryLimit {
        /// The end of the console output, after redaction; empty if the watch stopped the run
        /// and the indexer did not say it ran out of memory itself.
        excerpt: String,
    },
    /// The run could not be started, ended with an error or wrote no index.
    #[error("{}", ErrorCode::IndexerFailed.description())]
    Failed {
        /// What went wrong, without the output of the indexer.
        reason: FailureReason,
        /// The end of the console output, after redaction.
        excerpt: String,
    },
    /// The consent was withdrawn, or the project changed, after the permit was issued.
    #[error("{}", ErrorCode::IndexerNotConfirmed.description())]
    NotConfirmed(#[source] codeskimr_application::error::CodedError),
    /// The indexer said it had nothing to index (a project of a few scripts without project file):
    /// a hint, not a failure (ADR 0170).
    #[error("{}", ErrorCode::ScipTooLittleMaterial.description())]
    NothingToIndex {
        /// The end of the console output, after redaction, for the log.
        excerpt: String,
    },
    /// The caller cancelled the run.
    #[error("{}", ErrorCode::ScanCancelled.description())]
    Cancelled,
}

/// What failed in a run that did not time out or hit a limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FailureReason {
    /// The process could not be started or watched; the text is the operating system's.
    Io(String),
    /// The output folder could not be created; the text is the operating system's.
    OutputDir(String),
    /// The script or the list of files of the run could not be written or no longer is what was
    /// written; the text is the operating system's or names the script.
    Inputs(String),
    /// The process ended with an error; the code is absent if a signal ended it.
    Exit(Option<i32>),
    /// The process ended well but wrote no index file.
    NoIndex,
    /// The folder of the run is not a folder inside the project (ADR 0100).
    Workspace,
    /// The indexer reads a compilation database of the project, which only the container run
    /// checks before the indexer reads it (ADR 0186); a native run never starts it.
    NeedsContainer,
}

impl Coded for IndexerError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::Unavailable(_) => ErrorCode::IndexerUnavailable,
            Self::Timeout { .. } => ErrorCode::IndexerTimeout,
            Self::OutputTooLarge => ErrorCode::IndexerOutputTooLarge,
            Self::MemoryLimit { .. } => ErrorCode::IndexerMemoryLimit,
            Self::Failed { .. } => ErrorCode::IndexerFailed,
            Self::NothingToIndex { .. } => ErrorCode::ScipTooLittleMaterial,
            Self::NotConfirmed(cause) => cause.code(),
            Self::Cancelled => ErrorCode::ScanCancelled,
        }
    }
}
