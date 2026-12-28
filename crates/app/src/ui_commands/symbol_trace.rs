//! The command behind the screen "Stack trace" (ADR 0311): a pasted .NET or Java stack trace is
//! mapped onto the symbols of a snapshot of the project, frame by frame.
//!
//! The text is foreign input. It is read as text only, cut at the limits of the reader, never
//! stored, never logged (the input prints no content in `Debug`) and no path in it is opened. The
//! answer holds names, paths and lines of the snapshot, so the right to read is enough.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::stack_trace::TRACE_BUDGET;
use codeskimr_application::stack_trace_report::{TraceReport, trace_report};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId, SnapshotId, StackLanguage};
use codeskimr_storage::SqliteStore;
use serde::Deserialize;

use super::consts::{
    SYMBOLS_TRACE, SYMBOLS_TRACE_DESCRIPTION, SYMBOLS_TRACE_TITLE, TRACE_FIELD_PROJECT,
    TRACE_FIELD_SNAPSHOT, TRACE_INPUT_NAME, TRACE_LANGUAGE_CSHARP, TRACE_LANGUAGE_JAVA,
};

/// The input of `symbols.trace`.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct TraceInput {
    /// Id of the project.
    pub project: u64,
    /// The snapshot to map onto (an id of the scan list); the newest if absent.
    #[serde(default)]
    pub snapshot: Option<u64>,
    /// The pasted text.
    pub text: String,
    /// `csharp` or `java`; recognised from the text if absent.
    #[serde(default)]
    pub language: Option<String>,
}

impl std::fmt::Debug for TraceInput {
    /// Prints no content: a trace must not reach a log through a debug print.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(TRACE_INPUT_NAME)
            .field(TRACE_FIELD_PROJECT, &self.project)
            .field(TRACE_FIELD_SNAPSHOT, &self.snapshot)
            .finish_non_exhaustive()
    }
}

/// The command `symbols.trace`.
pub struct SymbolTrace {
    /// The index of the scans.
    pub(super) store: Arc<SqliteStore>,
}

fn language_of(label: Option<&str>) -> Result<Option<StackLanguage>, CodedError> {
    match label {
        None => Ok(None),
        Some(TRACE_LANGUAGE_CSHARP) => Ok(Some(StackLanguage::CSharp)),
        Some(TRACE_LANGUAGE_JAVA) => Ok(Some(StackLanguage::Java)),
        Some(_) => Err(CodedError::new(ErrorCode::ToolArgumentsInvalid)),
    }
}

impl SymbolTrace {
    /// The snapshot to map onto: a snapshot of the project's scans, or the newest.
    fn snapshot_of(
        &self,
        project: ProjectId,
        wanted: Option<u64>,
    ) -> Result<SnapshotId, CodedError> {
        match wanted {
            Some(id) => self
                .store
                .scan_history(project)?
                .into_iter()
                .map(|entry| entry.snapshot)
                .find(|snapshot| snapshot.get() == id)
                .ok_or_else(|| CodedError::new(ErrorCode::ToolArgumentsInvalid)),
            None => self
                .store
                .latest_snapshot(project)?
                .map(|snapshot| snapshot.id)
                .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned)),
        }
    }

    /// The answer of the command.
    pub(super) fn answer(&self, input: &TraceInput) -> Result<TraceReport, CodedError> {
        let language = language_of(input.language.as_deref())?;
        let project = ProjectId::new(input.project);
        self.store.project(project)?;
        let snapshot = self.snapshot_of(project, input.snapshot)?;
        trace_report(
            self.store.as_ref(),
            snapshot,
            &input.text,
            language,
            TRACE_BUDGET,
        )
    }
}

impl Command for SymbolTrace {
    type Input = TraceInput;
    type Output = TraceReport;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SYMBOLS_TRACE),
        title_key: SYMBOLS_TRACE_TITLE,
        description_key: SYMBOLS_TRACE_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<TraceReport, CodedError> {
        self.answer(&request.input)
    }
}
