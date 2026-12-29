//! `trace_to_code`: a pasted stack trace mapped onto the symbols of the newest scan (ADR 0311).
//!
//! The text is foreign input: it is read within the limits of the reader, never stored, never
//! logged and no path in it is opened. The answer is that of `codeskimr trace`.

use codeskimr_application::access;
use codeskimr_application::stack_trace::TRACE_BUDGET;
use codeskimr_application::stack_trace_report::{FrameReport, trace_report};
use codeskimr_domain::{Principal, StackLanguage};
use serde::Serialize;
use serde_json::Value;

use super::{SnapshotInfo, Tools, to_json};
use crate::args::TraceArgs;
use crate::consts::{ARG_LANGUAGE, LANGUAGE_CSHARP, LANGUAGE_JAVA, READ_TOOL_PERMISSION};
use crate::error::McpError;

#[derive(Serialize)]
struct TraceAnswer {
    snapshot: SnapshotInfo,
    /// `csharp` or `java`.
    language: String,
    /// Whether the text, its lines or its frames were cut at a limit.
    cut: bool,
    /// The frames in the order of the text.
    frames: Vec<FrameReport>,
}

fn language_of(label: Option<&str>) -> Result<Option<StackLanguage>, McpError> {
    match label {
        None => Ok(None),
        Some(LANGUAGE_CSHARP) => Ok(Some(StackLanguage::CSharp)),
        Some(LANGUAGE_JAVA) => Ok(Some(StackLanguage::Java)),
        Some(_) => Err(McpError::ArgumentsInvalid(ARG_LANGUAGE.to_owned())),
    }
}

impl Tools {
    /// Maps a stack trace onto the symbols of the newest scan: for each frame the symbol, how sure
    /// the match is and where the failing line lies.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-101` for an invalid `language`, `MCP-201`
    /// and `MCP-203` for the project, `TRC-101` to `TRC-103` for a text that holds no frame,
    /// `TRC-501` if the time budget ends first, or the code of a failing port.
    pub fn trace_to_code(
        &self,
        principal: &Principal,
        args: &TraceArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let language = language_of(args.language.as_deref())?;
        let scope = self.scope(args.project)?;
        let report = trace_report(
            self.index(),
            scope.snapshot.id,
            &args.text,
            language,
            TRACE_BUDGET,
        )?;
        to_json(&TraceAnswer {
            snapshot: scope.info.clone(),
            language: report.language,
            cut: report.cut,
            frames: report.frames,
        })
    }
}
