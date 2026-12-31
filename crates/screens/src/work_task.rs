//! The command `work.task` (ADR 0315, package 4): the task of a work and what the work changed
//! against it. The task text comes from a person or from the file `.codeskimr/task.md` of the
//! branch tip. It is text of an agent or a person and untrusted: the answer carries it as text, it
//! is never executed and never part of an AI prompt, a log or an error.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::compare::ComparisonAnswer;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectRepository, SourceAtCommit, SourceRoots, WorkStore};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::work_task::{
    Names, TaskFileState, TaskReport, read_task_file, task_report,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    CommitHash, FolderPath, Permission, ProjectId, ProjectSource, TaskFile, TaskSource, Work,
    WorkId, WorkKind,
};
use serde::{Deserialize, Serialize};

use crate::consts::{
    TASK_FILE_MISSING, TASK_FILE_READ, TASK_FILE_SKIPPED, TASK_FILE_TOO_LARGE,
    TASK_FILE_UNAVAILABLE, WORK_TASK, WORK_TASK_DESCRIPTION, WORK_TASK_OUT_DEBUG_FILE,
    WORK_TASK_OUT_DEBUG_NAME, WORK_TASK_OUT_DEBUG_SOURCE, WORK_TASK_TITLE,
};
use crate::work_changes::{WorkChangesPorts, compare_work};

/// The ports of the command.
pub struct WorkTaskPorts {
    /// The comparison of the work, as `work.changes` makes it.
    pub changes: Arc<WorkChangesPorts>,
    /// The projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// Where the clone of a project lies.
    pub roots: Arc<dyn SourceRoots>,
    /// The files of the tree of a commit.
    pub at_commit: Arc<dyn SourceAtCommit>,
    /// The largest task file that is read (`work.task_file_bytes`).
    pub task_file_bytes: u64,
}

impl WorkTaskPorts {
    fn store(&self) -> &dyn WorkStore {
        self.changes.store.as_ref()
    }
}

/// The input of `work.task`: the project and the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkTaskInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the work.
    pub work: u64,
}

/// A list of names with the count before the cut.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NamesOut {
    /// How many there were before the cut.
    pub total: usize,
    /// The names that are listed.
    pub items: Vec<String>,
}

impl From<Names> for NamesOut {
    fn from(names: Names) -> Self {
        Self {
            total: names.total,
            items: names.items,
        }
    }
}

/// The changed symbols of the work against its task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReportOut {
    /// Changed inside the task.
    pub inside: NamesOut,
    /// Changed beyond the task.
    pub beyond: NamesOut,
    /// Named by the task but not changed.
    pub unchanged: NamesOut,
}

impl From<TaskReport> for ReportOut {
    fn from(report: TaskReport) -> Self {
        Self {
            inside: report.inside.into(),
            beyond: report.beyond.into(),
            unchanged: report.unchanged.into(),
        }
    }
}

/// The answer of `work.task`. `text`, `modules` and `symbols` are untrusted text.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct WorkTaskOut {
    /// Where the task text came from: `file`, `person` or `agent`; `None` without a task.
    pub source: Option<&'static str>,
    /// What reading the file gave: `read`, `missing`, `too_large`, `unavailable`, or `skipped` where
    /// a person or an agent set the task, so the file was not asked for.
    pub file: &'static str,
    /// The free text of the task.
    pub text: Option<String>,
    /// The modules the task names.
    pub modules: Vec<String>,
    /// The symbols the task names.
    pub symbols: Vec<String>,
    /// The changed symbols against the task; `None` while the task names nothing to hold them
    /// against or the work has no changes to compare yet.
    pub report: Option<ReportOut>,
    /// Whether the list of changes was cut, so the report may miss a symbol.
    pub changes_cut: bool,
}

/// The answer holds text of the task file or of a person: `Debug` shows only how it was read.
impl std::fmt::Debug for WorkTaskOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(WORK_TASK_OUT_DEBUG_NAME)
            .field(WORK_TASK_OUT_DEBUG_SOURCE, &self.source)
            .field(WORK_TASK_OUT_DEBUG_FILE, &self.file)
            .finish_non_exhaustive()
    }
}

/// The newest state of the work that is not its fork state: the tip the task file is read at.
fn tip_of(ports: &WorkTaskPorts, work: &Work) -> Result<Option<CommitHash>, CodedError> {
    let scans = ports.store().work_scans(work.project, work.id)?;
    Ok(scans
        .into_iter()
        .filter(|entry| entry.commit != work.fork_commit)
        .find_map(|entry| entry.commit))
}

/// The clone of the project of a branch work and the commit of its newest state; `None` where the
/// file cannot be read.
fn place_of(
    ports: &WorkTaskPorts,
    work: &Work,
) -> Result<Option<(FolderPath, CommitHash)>, CodedError> {
    let project = ports.projects.project(work.project)?;
    if work.kind != WorkKind::Branch || !matches!(project.source, ProjectSource::Git { .. }) {
        return Ok(None);
    }
    let (Some(root), Some(tip)) = (ports.roots.root_of(&project), tip_of(ports, work)?) else {
        return Ok(None);
    };
    Ok(Some((root.code, tip)))
}

/// The names of the symbols the work changed, and whether the lists were cut. Empty while there is
/// nothing to compare yet.
fn changed_names(ports: &WorkTaskPorts, work: &Work) -> Result<(Vec<String>, bool), CodedError> {
    let answer: ComparisonAnswer = match compare_work(&ports.changes, work.project, work.id) {
        Ok(answer) => answer,
        Err(error) if error.code() == ErrorCode::SnapshotNotFound => {
            return Ok((Vec::new(), false));
        }
        Err(error) => return Err(error),
    };
    let names = answer
        .added
        .items
        .iter()
        .chain(&answer.removed.items)
        .map(|symbol| symbol.qualified_name.clone())
        .chain(
            answer
                .changed
                .items
                .iter()
                .map(|pair| pair.target.qualified_name.clone()),
        )
        .collect();
    let cut = answer.added.is_cut || answer.removed.is_cut || answer.changed.is_cut;
    Ok((names, cut))
}

/// The answer for a task of the file.
fn from_file(
    ports: &WorkTaskPorts,
    work: &Work,
    file: TaskFile,
) -> Result<WorkTaskOut, CodedError> {
    let (changed, changes_cut) = changed_names(ports, work)?;
    let report = task_report(&file, &changed).map(ReportOut::from);
    Ok(WorkTaskOut {
        source: Some(TaskSource::File.label()),
        file: TASK_FILE_READ,
        text: Some(file.text).filter(|text| !text.is_empty()),
        modules: file.modules,
        symbols: file.symbols,
        report,
        changes_cut,
    })
}

/// An answer without a task or a report, for the way the file was (not) read.
fn without_file(
    file: &'static str,
    source: Option<&'static str>,
    text: Option<String>,
) -> WorkTaskOut {
    WorkTaskOut {
        source,
        file,
        text,
        modules: Vec::new(),
        symbols: Vec::new(),
        report: None,
        changes_cut: false,
    }
}

/// The task of a work: the text a person or an agent set, else the file of the branch tip.
fn task_of(ports: &WorkTaskPorts, work: &Work) -> Result<WorkTaskOut, CodedError> {
    if let Some((text, source)) = work
        .task
        .as_ref()
        .filter(|(_, source)| *source != TaskSource::File)
    {
        return Ok(without_file(
            TASK_FILE_SKIPPED,
            Some(source.label()),
            Some(text.as_str().to_owned()),
        ));
    }
    let Some((root, tip)) = place_of(ports, work)? else {
        return Ok(without_file(TASK_FILE_UNAVAILABLE, None, None));
    };
    match read_task_file(
        ports.at_commit.as_ref(),
        (&root, &tip),
        ports.task_file_bytes,
    )? {
        TaskFileState::Missing => Ok(without_file(TASK_FILE_MISSING, None, None)),
        TaskFileState::TooLarge => Ok(without_file(TASK_FILE_TOO_LARGE, None, None)),
        TaskFileState::Read(file) => from_file(ports, work, file),
    }
}

/// Reads the task of a work and sorts its changes against it.
pub struct WorkTask {
    /// The ports of the command.
    pub ports: Arc<WorkTaskPorts>,
}

impl Command for WorkTask {
    type Input = WorkTaskInput;
    type Output = WorkTaskOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_TASK),
        title_key: WORK_TASK_TITLE,
        description_key: WORK_TASK_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    /// # Errors
    /// `AUTH-401` without the right to read source text, `PRJ-201` for an unknown project,
    /// `WRK-201` if the project has no such work, otherwise a coded failure of the reads.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkTaskOut, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        let project = ProjectId::new(request.input.project);
        let work = self
            .ports
            .store()
            .work(project, WorkId::new(request.input.work))?;
        task_of(&self.ports, &work)
    }
}
