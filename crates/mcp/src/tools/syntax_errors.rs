//! `find_syntax_errors`.

use codeskimr_application::access;
use codeskimr_domain::{Principal, SyntaxProblem, SyntaxProblemKind};
use serde::Serialize;
use serde_json::Value;

use super::{SnapshotInfo, Tools, to_json};
use crate::args::SyntaxErrorsArgs;
use crate::consts::{
    COLUMN_OFFSET, LINE_OFFSET, PROBLEM_MISSING, PROBLEM_UNEXPECTED, READ_TOOL_PERMISSION,
};
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct FirstSymbol {
    qualified_name: String,
    kind: String,
}

/// One syntax problem; line and column are one-based.
#[derive(Serialize)]
struct Problem {
    /// `unexpected` text or a `missing` token.
    kind: &'static str,
    line: u32,
    column: u32,
    /// The token the grammar expects (missing) or the start of the unexpected text.
    detail: String,
    /// The line of the file that holds the problem.
    snippet: String,
}

#[derive(Serialize)]
struct File {
    path: String,
    language: String,
    loc: u32,
    /// The first symbol the file declares that is not a namespace or module; `None` if the parser
    /// found none.
    symbol: Option<FirstSymbol>,
    /// The first problems of the file in its order; empty for a scan from before they were stored.
    problems: Vec<Problem>,
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    total: usize,
    /// The `offset` of the next page of `files`; nothing if the last file is listed.
    next_offset: Option<usize>,
    files: Vec<File>,
    notice: Option<CodeReport>,
}

impl Tools {
    /// Lists the files of the newest scan that the parser read with syntax errors (`PRS-103`), so
    /// that an agent knows where symbols and usages may be missing and does not take "no usage" for
    /// the truth there.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project, or the
    /// code of a failing port.
    pub fn find_syntax_errors(
        &self,
        principal: &Principal,
        args: &SyntaxErrorsArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let found = self.catalog().syntax_error_files(scope.project.id)?;
        let next_offset = window.next_offset(found.len());
        to_json(&Answer {
            snapshot: scope.info.clone(),
            total: found.len(),
            next_offset,
            files: window
                .take(&found)
                .map(|file| File {
                    path: file.path.as_str().to_owned(),
                    language: file.language.as_str().to_owned(),
                    loc: file.loc,
                    symbol: file.symbol.as_ref().map(|symbol| FirstSymbol {
                        qualified_name: symbol.name.clone(),
                        kind: symbol.kind.clone(),
                    }),
                    problems: file.problems.iter().map(problem).collect(),
                })
                .collect(),
            notice: window.notice(next_offset, Some(found.len())),
        })
    }
}

fn problem(found: &SyntaxProblem) -> Problem {
    Problem {
        kind: match found.kind {
            SyntaxProblemKind::Unexpected => PROBLEM_UNEXPECTED,
            SyntaxProblemKind::Missing => PROBLEM_MISSING,
        },
        line: found.line.saturating_add(LINE_OFFSET),
        column: found.column.saturating_add(COLUMN_OFFSET),
        detail: found.detail.clone(),
        snippet: found.snippet.clone(),
    }
}
