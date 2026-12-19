//! The commands of the job list (ADR 0120, ADR 0123): the jobs of this process and the scans of
//! other processes in one list, asking one of them to stop, and clearing the closed ones. The
//! answers hold ids, labels and numbers only.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::activity::{Activity, ActivityRow};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{JobLimits, JobRegister, JobRow};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{JobKind, JobRef, Permission, ScanOrigin};
use serde::{Deserialize, Serialize};

use super::consts::{
    JOBS_CANCEL, JOBS_CANCEL_DESCRIPTION, JOBS_CANCEL_TITLE, JOBS_CLEAR, JOBS_CLEAR_DESCRIPTION,
    JOBS_CLEAR_TITLE, JOBS_ENDED_SHOWN, JOBS_LIST, JOBS_LIST_DESCRIPTION, JOBS_LIST_TITLE,
    JOBS_SCHEMA,
};
use crate::job_mirror::now_ms;

/// One job as the screens see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobWire {
    /// `r<n>` for a row of the register, `s<n>` for a job of this process.
    pub id: String,
    /// What the job does: `scan`, `level2`, `stats`, `export`, `rules`, `compact` or `sweep`.
    pub kind: &'static str,
    /// The project the job works on.
    pub project: u64,
    /// The channel that started the scan: `browser`, `terminal`, `watch` or `mcp`.
    pub origin: &'static str,
    /// `full` or `incremental`, for a scan of the register.
    pub mode: Option<&'static str>,
    /// `waiting`, `running`, `finished`, `failed`, `cancelled` or `lost`.
    pub status: &'static str,
    /// The stage that reports, while there is one.
    pub stage: Option<&'static str>,
    /// The language a stage 2 run works on.
    pub language: Option<String>,
    /// Every language of the indexer run of a stage 2 job, the shared run of TypeScript,
    /// JavaScript and TSX for example; empty for other jobs.
    pub languages: Vec<String>,
    /// Units the stage has finished.
    pub done: u32,
    /// Units the stage has in total; zero if that is not known.
    pub total: u32,
    /// Milliseconds since the stage started.
    pub stage_elapsed_ms: u64,
    /// When the job started, in milliseconds since the Unix epoch.
    pub started_ms: i64,
    /// When it reported last.
    pub updated_ms: i64,
    /// When it ended.
    pub ended_ms: Option<i64>,
    /// The code of the failure of a failed job.
    pub code: Option<&'static str>,
    /// The snapshot a finished scan wrote or confirmed.
    pub snapshot: Option<u64>,
    /// Whether the job can be asked to stop.
    pub cancelable: bool,
    /// Why a stage 2 run did not start (`paused`, `busy`, `not_confirmed` …).
    pub skip: Option<&'static str>,
    /// The qualified name of the symbol of an AI code review (ADR 0257).
    pub symbol: Option<String>,
    /// The label of the kind of that symbol (`class`, `method` …), for the jump to it.
    pub symbol_kind: Option<String>,
    /// The number that `symbols.review_ai_get` takes, for an AI code review.
    pub review: Option<u64>,
    /// How many findings a finished AI code review has.
    pub findings: Option<u32>,
}

/// The answer of `jobs.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobsOut {
    /// The version of this answer.
    pub schema: u32,
    /// The jobs, newest first.
    pub jobs: Vec<JobWire>,
}

fn wire(row: &JobRow) -> JobWire {
    JobWire {
        id: JobRef::Register(row.id).to_string(),
        kind: row.kind.label(),
        project: row.project.get(),
        origin: row.origin.label(),
        mode: Some(row.mode.label()),
        status: row.status.label(),
        stage: row
            .progress
            .stage
            .map(codeskimr_application::stage::StageKind::label),
        language: None,
        languages: Vec::new(),
        done: row.progress.done,
        total: row.progress.total,
        stage_elapsed_ms: row.progress.stage_elapsed_ms,
        started_ms: row.started_ms,
        updated_ms: row.updated_ms,
        ended_ms: row.ended_ms,
        code: row.code.map(ErrorCode::id),
        snapshot: row.snapshot.map(codeskimr_domain::SnapshotId::get),
        // A scan of the MCP process cannot be stopped from here (ADR 0120), and shrinking the
        // file of a project cannot be stopped at all.
        cancelable: row.status.is_running()
            && row.origin != ScanOrigin::Mcp
            && row.kind != JobKind::Compact,
        skip: None,
        symbol: None,
        symbol_kind: None,
        review: None,
        findings: None,
    }
}

fn wire_activity(row: &ActivityRow, now: i64) -> JobWire {
    JobWire {
        id: JobRef::Server(row.id).to_string(),
        kind: row.kind.label(),
        project: row.project.get(),
        origin: ScanOrigin::Browser.label(),
        mode: None,
        status: row.status.label(),
        stage: row
            .stage
            .map(codeskimr_application::stage::StageKind::label),
        // A run that covers several languages names none of them alone, so that a retry or a
        // failure shows all of them.
        language: row
            .language
            .as_ref()
            .filter(|_| row.languages.len() <= 1)
            .map(ToString::to_string),
        languages: row.languages.iter().map(ToString::to_string).collect(),
        done: row.done,
        total: row.total,
        stage_elapsed_ms: 0,
        started_ms: row.started_ms,
        updated_ms: row.ended_ms.unwrap_or(now),
        ended_ms: row.ended_ms,
        code: row.code.map(ErrorCode::id),
        snapshot: row.snapshot.map(codeskimr_domain::SnapshotId::get),
        cancelable: row.cancelable && row.status.is_open(),
        skip: row.skip.map(codeskimr_domain::SkipReason::label),
        symbol: row.review.as_ref().map(|tag| tag.symbol.clone()),
        symbol_kind: row.review.as_ref().map(|tag| tag.symbol_kind.clone()),
        review: row.review.as_ref().map(|tag| tag.review),
        findings: row.review.as_ref().and_then(|tag| tag.findings),
    }
}

/// Puts the jobs of this process and the rows of the register in one list: every open job, and
/// the newest closed ones; closed rows of the register that ended before the list was cleared
/// stay out.
fn merged(activity: &Activity, register: &[JobRow], now: i64) -> Vec<JobWire> {
    let cleared = activity.cleared_ms();
    let mut all: Vec<JobWire> = activity
        .list()
        .iter()
        .map(|row| wire_activity(row, now))
        .chain(
            register
                .iter()
                .filter(|row| row.ended_ms.is_none_or(|ended| ended > cleared))
                .map(wire),
        )
        .collect();
    all.sort_by_key(|job| std::cmp::Reverse(job.started_ms));
    let mut closed = 0;
    all.retain(|job| {
        if job.ended_ms.is_none() {
            return true;
        }
        closed += 1;
        closed <= JOBS_ENDED_SHOWN
    });
    all
}

/// Lists the running and the recently closed jobs of this process and of the register.
pub struct JobsList {
    pub(super) register: Arc<dyn JobRegister>,
    pub(super) activity: Activity,
}

impl Command for JobsList {
    type Input = ();
    type Output = JobsOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(JOBS_LIST),
        title_key: JOBS_LIST_TITLE,
        description_key: JOBS_LIST_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<JobsOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let now = now_ms();
        let rows = self.register.list(now, &JobLimits::STANDARD)?;
        Ok(JobsOut {
            schema: JOBS_SCHEMA,
            jobs: merged(&self.activity, &rows, now),
        })
    }
}

/// The input of `jobs.cancel`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct JobCancelInput {
    /// The id from `jobs.list`: `r<n>` or `s<n>`.
    pub job: String,
}

/// The answer of `jobs.cancel`: the request is made, the job ends when it sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobCancelOut {
    /// The job that was asked to stop.
    pub job: String,
}

/// Asks a job to stop. For a scan of another process only the flag in the register is set; the
/// process that runs the scan reads it and ends the scan itself (ADR 0120). A job of this process
/// is stopped through its token (ADR 0123).
pub struct JobsCancel {
    pub(super) register: Arc<dyn JobRegister>,
    pub(super) activity: Activity,
}

impl Command for JobsCancel {
    type Input = JobCancelInput;
    type Output = JobCancelOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(JOBS_CANCEL),
        title_key: JOBS_CANCEL_TITLE,
        description_key: JOBS_CANCEL_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<JobCancelOut, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let job = request.input.job;
        let asked = match job.parse::<JobRef>() {
            Ok(JobRef::Register(id)) => self.register.request_cancel(id)?,
            Ok(JobRef::Server(id)) => self.activity.cancel(id),
            Err(_) => false,
        };
        if asked {
            Ok(JobCancelOut { job })
        } else {
            Err(CodedError::new(ErrorCode::JobNotCancellable))
        }
    }
}

/// The answer of `jobs.clear`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobsClearOut {
    /// When the list was cleared, in milliseconds since the Unix epoch.
    pub cleared_ms: i64,
}

/// Forgets the closed jobs of the list. Nothing that runs is touched, and the register keeps its
/// rows; they are only hidden from the list.
pub struct JobsClear {
    pub(super) activity: Activity,
}

impl Command for JobsClear {
    type Input = ();
    type Output = JobsClearOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(JOBS_CLEAR),
        title_key: JOBS_CLEAR_TITLE,
        description_key: JOBS_CLEAR_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<JobsClearOut, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        Ok(JobsClearOut {
            cleared_ms: self.activity.clear(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use codeskimr_application::ports::{JobEnd, JobStart};
    use codeskimr_application::registry::CommandExt;
    use codeskimr_codes::Coded;
    use codeskimr_domain::{JobId, JobStatus, ProjectId, ScanMode, ScanOrigin, SnapshotId};
    use codeskimr_storage::SqliteStore;

    use super::*;
    use crate::principal;

    fn activity() -> Activity {
        Activity::new(codeskimr_application::events::EventBus::new(), now_ms)
    }

    #[test]
    fn the_command_lists_what_the_register_holds_newest_first() {
        let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
        let first = begin(&store, 1, ScanOrigin::Terminal);
        begin(&store, 2, ScanOrigin::Terminal);
        let end = JobEnd {
            status: JobStatus::Finished,
            code: None,
            snapshot: Some(SnapshotId::new(9)),
        };
        store.end(first, &end, now_ms()).unwrap();
        let list = JobsList {
            register: store,
            activity: activity(),
        };
        let answer = list.run(&principal::resolve(), ()).unwrap();
        assert_eq!(answer.schema, 2);
        assert_eq!(answer.jobs.len(), 2);
        assert_eq!(
            (answer.jobs[0].project, answer.jobs[0].status),
            (2, "running")
        );
        assert_eq!(
            (
                answer.jobs[1].status,
                answer.jobs[1].snapshot,
                answer.jobs[1].origin
            ),
            ("finished", Some(9), "terminal")
        );
        assert_eq!(answer.jobs[0].kind, "scan");
    }

    fn begin(store: &SqliteStore, project: u64, origin: ScanOrigin) -> JobId {
        let start = JobStart {
            kind: JobKind::Scan,
            project: ProjectId::new(project),
            origin,
            mode: ScanMode::Full,
            owner: String::from("someone"),
        };
        store.begin(&start, now_ms(), &JobLimits::STANDARD).unwrap()
    }

    fn running(store: &SqliteStore, origin: ScanOrigin) -> JobId {
        store
            .begin(
                &JobStart {
                    kind: JobKind::Scan,
                    project: ProjectId::new(1),
                    origin,
                    mode: ScanMode::Full,
                    owner: String::from("someone"),
                },
                now_ms(),
                &JobLimits::STANDARD,
            )
            .unwrap()
    }

    #[test]
    fn a_shrinking_of_the_file_is_listed_by_its_kind_and_cannot_be_cancelled() {
        let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
        let start = JobStart {
            kind: JobKind::Compact,
            project: ProjectId::new(1),
            origin: ScanOrigin::Terminal,
            mode: ScanMode::Full,
            owner: String::from("someone"),
        };
        store.begin(&start, now_ms(), &JobLimits::STANDARD).unwrap();
        let rows = store.list(now_ms(), &JobLimits::STANDARD).unwrap();
        let job = wire(&rows[0]);
        assert_eq!(
            (job.kind, job.status, job.cancelable),
            ("compact", "running", false)
        );
    }

    #[test]
    fn the_cancel_command_flags_a_running_job_and_refuses_the_others() {
        let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
        let id = running(&store, ScanOrigin::Terminal);
        let mcp = running(&store, ScanOrigin::Mcp);
        let cancel = JobsCancel {
            register: store.clone(),
            activity: activity(),
        };
        let who = principal::resolve();

        let done = cancel
            .run(
                &who,
                JobCancelInput {
                    job: format!("r{}", id.get()),
                },
            )
            .unwrap();
        assert_eq!(done.job, format!("r{}", id.get()));
        assert!(store.cancel_requested(id).unwrap());

        let unknown = cancel
            .run(
                &who,
                JobCancelInput {
                    job: String::from("r999"),
                },
            )
            .unwrap_err();
        assert_eq!(unknown.code(), ErrorCode::JobNotCancellable);
        let refused = cancel
            .run(
                &who,
                JobCancelInput {
                    job: format!("r{}", mcp.get()),
                },
            )
            .unwrap_err();
        assert_eq!(refused.code(), ErrorCode::JobNotCancellable);
    }

    #[test]
    fn a_job_of_this_process_is_listed_and_stopped() {
        let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
        let list_of = activity();
        let who = principal::resolve();
        let handle = list_of.begin(
            JobKind::Export,
            ProjectId::new(3),
            Some(codeskimr_application::cancel::CancelToken::new()),
        );
        let list = JobsList {
            register: store.clone(),
            activity: list_of.clone(),
        };
        let job = list.run(&who, ()).unwrap().jobs.remove(0);
        assert_eq!(
            (job.id.as_str(), job.kind, job.origin, job.cancelable),
            ("s1", "export", "browser", true)
        );

        let cancel = JobsCancel {
            register: store,
            activity: list_of.clone(),
        };
        cancel
            .run(
                &who,
                JobCancelInput {
                    job: job.id.clone(),
                },
            )
            .unwrap();
        assert!(handle.cancelled());
        let bad = cancel
            .run(
                &who,
                JobCancelInput {
                    job: String::from("x1"),
                },
            )
            .unwrap_err();
        assert_eq!(bad.code(), ErrorCode::JobNotCancellable);
    }

    #[test]
    fn a_stopped_job_stays_listed_until_the_list_is_cleared() {
        let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
        let list_of = activity();
        let who = principal::resolve();
        let handle = list_of.begin(JobKind::Stats, ProjectId::new(3), None);
        let list = JobsList {
            register: store,
            activity: list_of.clone(),
        };
        handle.finish(Err(ErrorCode::JobCancelled));
        let shown = list.run(&who, ()).unwrap().jobs;
        assert_eq!((shown[0].status, shown[0].cancelable), ("cancelled", false));
        let _ = JobsClear { activity: list_of }.run(&who, ()).unwrap();
        assert_eq!(list.run(&who, ()).unwrap().jobs.len(), 0);
    }
}
