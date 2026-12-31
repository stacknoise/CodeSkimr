//! The task of a work against its result (ADR 0315, package 4): the task file of the branch tip is
//! read once, and the symbols the work changed are sorted into those inside the task, those beyond
//! it, and those the task expects but the work did not change.
//!
//! The text of the file is text of an agent or a person: untrusted, only shown, never run and
//! never put into an AI prompt or a log.

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{CommitHash, FolderPath, QualifiedName, RelativePath, TaskFile};

use crate::consts::{
    WORK_TASK_DEBUG_BEYOND, WORK_TASK_DEBUG_INSIDE, WORK_TASK_DEBUG_NAMES, WORK_TASK_DEBUG_REPORT,
    WORK_TASK_DEBUG_TOTAL, WORK_TASK_DEBUG_UNCHANGED, WORK_TASK_FILE_LINES, WORK_TASK_FILE_PATH,
    WORK_TASK_FIRST_LINE, WORK_TASK_LINE_BREAK, WORK_TASK_REPORT_MAX,
};
use crate::error::CodedError;
use crate::ports::{Excerpt, SourceAtCommit};

/// What reading the task file of a branch tip gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskFileState {
    /// The branch has no task file.
    Missing,
    /// The file is larger than `work.task_file_bytes` and was not read.
    TooLarge,
    /// The file was read.
    Read(TaskFile),
}

/// Reads `.codeskimr/task.md` of the tree of `commit` of the clone at `root`.
///
/// # Errors
/// A coded failure of the read other than a missing or a too large file.
pub fn read_task_file(
    at: &dyn SourceAtCommit,
    place: (&FolderPath, &CommitHash),
    max_bytes: u64,
) -> Result<TaskFileState, CodedError> {
    let Ok(path) = RelativePath::new(WORK_TASK_FILE_PATH) else {
        return Ok(TaskFileState::Missing);
    };
    let limits = (WORK_TASK_FILE_LINES, max_bytes);
    match at.excerpt_at(
        place,
        &path,
        (WORK_TASK_FIRST_LINE, WORK_TASK_FILE_LINES),
        limits,
    ) {
        Ok(Excerpt {
            truncated: true, ..
        }) => Ok(TaskFileState::TooLarge),
        Ok(Excerpt { lines, .. }) => Ok(TaskFileState::Read(TaskFile::parse(
            &lines.join(WORK_TASK_LINE_BREAK),
        ))),
        Err(error) if error.code() == ErrorCode::SourcePathNotFound => Ok(TaskFileState::Missing),
        Err(error) if error.code() == ErrorCode::SourceTooLarge => Ok(TaskFileState::TooLarge),
        Err(error) => Err(error),
    }
}

/// A list of names, cut to [`WORK_TASK_REPORT_MAX`].
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Names {
    /// How many there were before the cut.
    pub total: usize,
    /// The names that are listed, in order and without doubles.
    pub items: Vec<String>,
}

impl Names {
    fn of(mut names: Vec<String>) -> Self {
        names.sort();
        names.dedup();
        let total = names.len();
        names.truncate(WORK_TASK_REPORT_MAX);
        Self {
            total,
            items: names,
        }
    }
}

/// The changed symbols of a work sorted against its task.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct TaskReport {
    /// Changed symbols inside a module or at a symbol of the task.
    pub inside: Names,
    /// Changed symbols that lie in none of them.
    pub beyond: Names,
    /// Symbols of the task that the work did not change.
    pub unchanged: Names,
}

/// The names come from a foreign task file: `Debug` shows only how many there are.
impl std::fmt::Debug for Names {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(WORK_TASK_DEBUG_NAMES)
            .field(WORK_TASK_DEBUG_TOTAL, &self.total)
            .finish_non_exhaustive()
    }
}

/// The lists hold names of the task file and of the branch: `Debug` shows only their counts.
impl std::fmt::Debug for TaskReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(WORK_TASK_DEBUG_REPORT)
            .field(WORK_TASK_DEBUG_INSIDE, &self.inside)
            .field(WORK_TASK_DEBUG_BEYOND, &self.beyond)
            .field(WORK_TASK_DEBUG_UNCHANGED, &self.unchanged)
            .finish()
    }
}

/// Sorts `changed` (the qualified names of the symbols the work added, removed or changed)
/// against the entries of `task`. `None` if the task names no module and no symbol: then it says
/// nothing that a result could be held against.
#[must_use]
pub fn task_report(task: &TaskFile, changed: &[String]) -> Option<TaskReport> {
    if task.modules.is_empty() && task.symbols.is_empty() {
        return None;
    }
    let named = |name: &String| QualifiedName::new(name.as_str()).ok();
    let covered = |name: &QualifiedName| {
        task.modules
            .iter()
            .chain(&task.symbols)
            .any(|entry| name.is_inside(entry))
    };
    let (inside, beyond): (Vec<String>, Vec<String>) = changed
        .iter()
        .filter(|name| named(name).is_some())
        .cloned()
        .partition(|name| named(name).is_some_and(|each| covered(&each)));
    let unchanged = task
        .symbols
        .iter()
        .filter(|entry| {
            !changed
                .iter()
                .any(|name| named(name).is_some_and(|each| each.is_inside(entry)))
        })
        .cloned()
        .collect();
    Some(TaskReport {
        inside: Names::of(inside),
        beyond: Names::of(beyond),
        unchanged: Names::of(unchanged),
    })
}
