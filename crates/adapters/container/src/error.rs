//! Errors of the container runner, each mapped to one registered code.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{EngineFailure, ToolProblem};
use codeskimr_codes::{Coded, ErrorCode};

use crate::args::ArgsError;
use crate::compile_db::Rejection;
use crate::files::FilesError;

/// Why the container run did not deliver an index. The index of level 1 stays in every case.
#[derive(Debug, thiserror::Error)]
pub enum ContainerRunError {
    /// The engine, the daemon or the image is not usable, or the language has no container run.
    #[error("{}", ErrorCode::IndexerUnavailable.description())]
    Unavailable(Vec<ToolProblem>),
    /// The run took longer than `level2.timeout_seconds`.
    #[error("{}", ErrorCode::IndexerTimeout.description())]
    Timeout,
    /// The index is larger than `level2.max_output_bytes`.
    #[error("{}", ErrorCode::IndexerOutputTooLarge.description())]
    OutputTooLarge,
    /// The engine killed the container for the memory limit.
    #[error("{}", ErrorCode::IndexerMemoryLimit.description())]
    MemoryLimit,
    /// The run could not be set up, ended with an error or wrote no index.
    #[error("{}", ErrorCode::IndexerFailed.description())]
    Failed(Failure),
    /// The compilation database is missing, too large, unreadable or refused by its check.
    #[error("{}", ErrorCode::IndexerCompileDbRefused.description())]
    CompileDb(DbProblem),
    /// The consent was withdrawn after the permit was issued.
    #[error("{}", ErrorCode::IndexerNotConfirmed.description())]
    NotConfirmed(#[source] CodedError),
    /// The caller cancelled the run.
    #[error("{}", ErrorCode::ScanCancelled.description())]
    Cancelled,
}

/// What failed in a run that did not time out or hit a limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The specification of the container is refused.
    Spec(ArgsError),
    /// The engine refused a call or did not answer; the text is short.
    Engine(String),
    /// The container ended with an error; the code is absent if a signal ended it.
    Exit(Option<i32>),
    /// The container ended well but wrote no index file.
    NoIndex,
    /// The project cannot be copied: a folder is unreadable or the copy limit is exceeded.
    Copy(FilesError),
    /// The temporary folder of the index could not be created or written.
    Io(String),
}

impl Coded for ContainerRunError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::NotConfirmed(cause) => cause.code(),
            Self::Cancelled => ErrorCode::ScanCancelled,
            Self::Failed(_) => ErrorCode::IndexerFailed,
            Self::MemoryLimit => ErrorCode::IndexerMemoryLimit,
            Self::OutputTooLarge => ErrorCode::IndexerOutputTooLarge,
            Self::Timeout => ErrorCode::IndexerTimeout,
            Self::Unavailable(_) => ErrorCode::IndexerUnavailable,
            Self::CompileDb(_) => ErrorCode::IndexerCompileDbRefused,
        }
    }
}

/// The short text of a failure of the engine, empty when the failure has none.
pub(crate) fn failure_text(failure: &EngineFailure) -> String {
    match failure {
        EngineFailure::Unavailable(text) | EngineFailure::Failed(text) => text.clone(),
        EngineFailure::TimedOut | EngineFailure::Cancelled | EngineFailure::TooLarge => {
            String::new()
        }
    }
}

/// Why the compilation database of the project cannot be given to the indexer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbProblem {
    /// None of the places where it is looked for holds one.
    Missing,
    /// It is larger than the limit.
    TooLarge,
    /// It cannot be read, or it is not a plain file.
    Unreadable,
    /// The check refused it.
    Refused(Rejection),
}
