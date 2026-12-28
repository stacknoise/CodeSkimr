//! The console command `trace` (ADR 0311): reads the pasted stack trace from a file or the
//! standard input and maps it onto the symbols of a snapshot.
//!
//! The text is foreign input: at most `MAX_TRACE_BYTES` are read, it is neither stored nor
//! logged, and no path in it is opened. The file named on the command line is the user's own
//! choice and is the only file that is read.

use std::io::Read;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::CodeIndex;
use codeskimr_application::stack_trace::TRACE_BUDGET;
use codeskimr_application::stack_trace_report::trace_report;
use codeskimr_cli::TraceQuery;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{MAX_TRACE_BYTES, ProjectId, SnapshotId, StackLanguage};
use serde_json::Value;

mod consts;
use self::consts::{LANGUAGE_CSHARP, LANGUAGE_JAVA, STANDARD_INPUT};

/// The text of the trace: at most one byte more than the limit, so that the reader can tell that
/// the text was cut.
fn read_text(file: &str) -> Result<String, CodedError> {
    let unreadable = || CodedError::new(ErrorCode::StackTraceInputUnreadable);
    let limit = u64::try_from(MAX_TRACE_BYTES)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut bytes = Vec::new();
    if file == STANDARD_INPUT {
        std::io::stdin().lock().take(limit).read_to_end(&mut bytes)
    } else {
        std::fs::File::open(file).and_then(|opened| opened.take(limit).read_to_end(&mut bytes))
    }
    .map_err(|_| unreadable())?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn language_of(label: Option<&str>) -> Option<StackLanguage> {
    match label {
        Some(LANGUAGE_CSHARP) => Some(StackLanguage::CSharp),
        Some(LANGUAGE_JAVA) => Some(StackLanguage::Java),
        _ => None,
    }
}

/// The snapshot to map onto: that of the scan with the given number, or the newest.
fn snapshot_of(
    store: &dyn CodeIndex,
    project: ProjectId,
    scan: Option<u64>,
) -> Result<SnapshotId, CodedError> {
    match scan {
        Some(number) => store
            .scan_history(project)?
            .into_iter()
            .find(|entry| entry.scan == number)
            .map(|entry| entry.snapshot)
            .ok_or_else(|| CodedError::new(ErrorCode::ToolArgumentsInvalid)),
        None => store
            .latest_snapshot(project)?
            .map(|snapshot| snapshot.id)
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned)),
    }
}

/// The answer of `trace`: the report of the mapped frames as JSON.
pub(crate) fn trace_answer(
    store: &dyn CodeIndex,
    project: u64,
    query: &TraceQuery,
) -> Result<Value, CodedError> {
    let text = read_text(&query.file)?;
    let snapshot = snapshot_of(store, ProjectId::new(project), query.scan)?;
    let language = language_of(query.language.as_deref());
    let report = trace_report(store, snapshot, &text, language, TRACE_BUDGET)?;
    serde_json::to_value(report).map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))
}
