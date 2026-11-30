//! The syntax problems of the files of a snapshot (`PRS-103`, table `file_syntax_problems`).

use std::collections::HashMap;

use codeskimr_domain::{SnapshotId, SourceFile, SyntaxProblem, SyntaxProblemKind};
use rusqlite::{Connection, params};

use crate::codec::{column_int, ordinals, rows_of_snapshot, small_from};
use crate::consts::{PROBLEM_MISSING, PROBLEM_UNEXPECTED};
use crate::error::StorageResult;
use crate::sql;

/// Stores the problems of `file` in its snapshot.
pub fn insert(conn: &Connection, snapshot: i64, file: &SourceFile) -> StorageResult<()> {
    let mut insert = conn.prepare_cached(sql::SYNTAX_PROBLEM_INSERT)?;
    for (ordinal, problem) in ordinals().zip(&file.syntax_problems) {
        insert.execute(params![
            snapshot,
            column_int(file.id.get())?,
            ordinal,
            label(problem.kind),
            i64::from(problem.line),
            i64::from(problem.column),
            problem.detail,
            problem.snippet,
        ])?;
    }
    Ok(())
}

/// The problems of every file of `snapshot` by the id of the file; a file of a scan from before the
/// problems were stored has none.
pub fn load(
    conn: &Connection,
    snapshot: SnapshotId,
) -> StorageResult<HashMap<i64, Vec<SyntaxProblem>>> {
    let rows = rows_of_snapshot(conn, sql::SYNTAX_PROBLEMS, snapshot, |cols| {
        Ok((
            cols.take::<i64>()?,
            cols.take::<String>()?,
            cols.take::<i64>()?,
            cols.take::<i64>()?,
            cols.take::<String>()?,
            cols.take::<String>()?,
        ))
    })?;
    let mut by_file: HashMap<i64, Vec<SyntaxProblem>> = HashMap::new();
    for (file, kind, line, column, detail, snippet) in rows {
        by_file.entry(file).or_default().push(SyntaxProblem {
            kind: kind_of(&kind),
            line: small_from(line)?,
            column: small_from(column)?,
            detail,
            snippet,
        });
    }
    Ok(by_file)
}

/// The problems of a file that the flag `syntax_errors` marks: a file of a scan from before the
/// problems were stored has none, and keeps one problem without a place, so that it still counts.
pub fn with_flag(found: Vec<SyntaxProblem>, flagged: bool) -> Vec<SyntaxProblem> {
    if found.is_empty() && flagged {
        vec![SyntaxProblem {
            kind: SyntaxProblemKind::Unexpected,
            line: 0,
            column: 0,
            detail: String::new(),
            snippet: String::new(),
        }]
    } else {
        found
    }
}

const fn label(kind: SyntaxProblemKind) -> &'static str {
    match kind {
        SyntaxProblemKind::Unexpected => PROBLEM_UNEXPECTED,
        SyntaxProblemKind::Missing => PROBLEM_MISSING,
    }
}

fn kind_of(label: &str) -> SyntaxProblemKind {
    if label == PROBLEM_MISSING {
        SyntaxProblemKind::Missing
    } else {
        SyntaxProblemKind::Unexpected
    }
}
