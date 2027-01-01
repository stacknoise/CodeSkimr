//! `review.code_diff` (ADR 0291, stage 2): the code of one item of a review before and after, for
//! the working mode. It reads source text from the clone of a Git project at the commits of the
//! scans, so it needs `read_source`, and what it says about the text never reaches a log or an
//! error.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_application::review::code::{
    CodeAnswer, CodeReads, CodeSide, Unavailable, code_diff,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{DiffRow, Permission, ProjectId, ReviewId, RowKind};
use serde::{Deserialize, Serialize};

use crate::consts::{
    CODE_REASON_NO_CODE, CODE_REASON_NO_COMMIT, CODE_REASON_NOT_GIT, CODE_ROW_ADDED,
    CODE_ROW_CHANGED, CODE_ROW_EQUAL, CODE_ROW_REMOVED, REVIEW_CODE_DIFF,
    REVIEW_CODE_DIFF_DESCRIPTION, REVIEW_CODE_DIFF_TITLE,
};
use crate::project_command::project_command;
use crate::review::{ReviewPorts, item_target};

/// The input of `review.code_diff`: the item is a symbol (`kind`, `name`, `parameters`) or a file
/// (`path`), as for `review.set_state`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodeInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the review.
    pub review: u64,
    /// The kind of the symbol, such as `method`.
    #[serde(default)]
    pub kind: Option<String>,
    /// The qualified name of the symbol.
    #[serde(default)]
    pub name: Option<String>,
    /// The parameter types of the symbol, in order; tells overloads apart.
    #[serde(default)]
    pub parameters: Vec<String>,
    /// The path of the file.
    #[serde(default)]
    pub path: Option<String>,
}

/// Where one side of the code stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SideOut {
    /// The file.
    pub path: String,
    /// The line of the file the first line of the side is, counted from 1.
    pub first_line: u32,
    /// Whether the side was cut at the limit.
    pub truncated: bool,
}

/// One row of the difference, with the text of the line of each side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CodeRowOut {
    /// `equal`, `removed`, `added` or `changed`.
    pub kind: &'static str,
    /// The line of the old side, `None` where only the new side has one.
    pub old: Option<String>,
    /// The line of the new side, `None` where only the old side has one.
    pub new: Option<String>,
}

/// The answer of `review.code_diff`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CodeOut {
    /// Whether the code is shown.
    pub available: bool,
    /// Why not: `not_git`, `no_commit` or `no_code`.
    pub reason: Option<&'static str>,
    /// Where the old side stands, `None` if the symbol or file did not exist then.
    pub old: Option<SideOut>,
    /// Where the new side stands, `None` if the symbol or file is gone.
    pub new: Option<SideOut>,
    /// The rows of the difference in the order of the text.
    pub rows: Vec<CodeRowOut>,
}

fn reason_label(reason: Unavailable) -> &'static str {
    match reason {
        Unavailable::NotGit => CODE_REASON_NOT_GIT,
        Unavailable::NoCommit => CODE_REASON_NO_COMMIT,
        Unavailable::NoCode => CODE_REASON_NO_CODE,
    }
}

/// The label of a kind of row of a line difference: `equal`, `removed`, `added` or `changed`.
#[must_use]
pub fn row_label(kind: RowKind) -> &'static str {
    const LABELS: &[(RowKind, &str)] = &[
        (RowKind::Equal, CODE_ROW_EQUAL),
        (RowKind::Removed, CODE_ROW_REMOVED),
        (RowKind::Added, CODE_ROW_ADDED),
        (RowKind::Changed, CODE_ROW_CHANGED),
    ];
    LABELS
        .iter()
        .find_map(|(each, label)| (*each == kind).then_some(*label))
        .unwrap_or(CODE_ROW_CHANGED)
}

fn side_out(side: &CodeSide) -> SideOut {
    SideOut {
        path: side.path.as_str().to_owned(),
        first_line: side.first_line,
        truncated: side.truncated,
    }
}

fn row_out(row: &DiffRow, old: Option<&CodeSide>, new: Option<&CodeSide>) -> CodeRowOut {
    let line = |side: Option<&CodeSide>, index: Option<usize>| {
        side.zip(index)
            .and_then(|(each, at)| each.lines.get(at))
            .cloned()
    };
    CodeRowOut {
        kind: row_label(row.kind),
        old: line(old, row.left),
        new: line(new, row.right),
    }
}

fn out_of(answer: &CodeAnswer) -> CodeOut {
    match answer {
        CodeAnswer::Unavailable(reason) => CodeOut {
            available: false,
            reason: Some(reason_label(*reason)),
            old: None,
            new: None,
            rows: Vec::new(),
        },
        CodeAnswer::Diff(shown) => CodeOut {
            available: true,
            reason: None,
            old: shown.old.as_ref().map(side_out),
            new: shown.new.as_ref().map(side_out),
            rows: shown
                .diff
                .rows
                .iter()
                .map(|row| row_out(row, shown.old.as_ref(), shown.new.as_ref()))
                .collect(),
        },
    }
}

fn read(ports: &ReviewPorts, project: ProjectId, input: &CodeInput) -> Result<CodeOut, CodedError> {
    let target = item_target(
        input.path.as_deref(),
        input.kind.as_deref(),
        input.name.as_deref(),
        &input.parameters,
    )?;
    let detail = ports.store.review(project, ReviewId::new(input.review))?;
    if !detail.items.iter().any(|item| item.target == target) {
        return Err(CodedError::new(ErrorCode::ReviewItemNotFound));
    }
    let found = ports.projects.project(project)?;
    let states = ports.work_states_of(project, ReviewId::new(input.review))?;
    let reads = CodeReads {
        index: ports.index.as_ref(),
        roots: ports.roots.as_ref(),
        at: ports.at_commit.as_ref(),
        states: &states,
    };
    let answer = code_diff(&reads, &found, &detail.review.scope, &target)?;
    Ok(out_of(&answer))
}

project_command!(
    ReviewPorts,
    ReviewCodeDiff,
    CodeInput,
    CodeOut,
    (
        REVIEW_CODE_DIFF,
        REVIEW_CODE_DIFF_TITLE,
        REVIEW_CODE_DIFF_DESCRIPTION,
        true,
        Permission::ReadSource
    ),
    |ports, project, input| read(ports, project, input)
);

/// Registers `review.code_diff` next to the other commands of the reviews.
///
/// # Errors
/// A coded error if the registry refuses the command (registered twice).
pub fn register_code(registry: &mut Registry, ports: Arc<ReviewPorts>) -> Result<(), CodedError> {
    registry
        .register(ReviewCodeDiff { ports })
        .map_err(CodedError::caused_by)
}
