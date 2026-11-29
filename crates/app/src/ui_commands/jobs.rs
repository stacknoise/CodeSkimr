//! The commands of the job register (ADR 0120): listing the scans that run in other processes now
//! and the ones that ended lately, and asking one of them to stop. The answers hold ids, labels
//! and numbers only.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{JobLimits, JobRegister, JobRow};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{JobId, Permission};
use serde::{Deserialize, Serialize};

use super::consts::{
    JOB_KIND_SCAN, JOBS_CANCEL, JOBS_CANCEL_DESCRIPTION, JOBS_CANCEL_TITLE, JOBS_LIST,
    JOBS_LIST_DESCRIPTION, JOBS_LIST_TITLE, JOBS_SCHEMA,
};
use crate::job_mirror::now_ms;

/// One job as the screens see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobWire {
    /// The row of the register.
    pub id: u64,
    /// What the job does: `scan`.
    pub kind: &'static str,
    /// The project that is scanned.
    pub project: u64,
    /// The channel that started the scan: `terminal`, `watch` or `mcp`.
    pub origin: &'static str,
    /// `full` or `incremental`.
    pub mode: &'static str,
    /// `running`, `finished`, `failed`, `cancelled` or `lost`.
    pub status: &'static str,
    /// The stage that reports, while there is one.
    pub stage: Option<&'static str>,
    /// Units the stage has finished.
    pub done: u32,
    /// Units the stage has in total; zero if that is not known.
    pub total: u32,
    /// Milliseconds since the stage started.
    pub stage_elapsed_ms: u64,
    /// When the job started, in milliseconds since the Unix epoch.
    pub started_ms: i64,
    /// When its process reported last.
    pub updated_ms: i64,
    /// When it ended.
    pub ended_ms: Option<i64>,
    /// The code of the failure of a failed job.
    pub code: Option<&'static str>,
    /// The snapshot a finished scan wrote or confirmed.
    pub snapshot: Option<u64>,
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
        id: row.id.get(),
        kind: JOB_KIND_SCAN,
        project: row.project.get(),
        origin: row.origin.label(),
        mode: row.mode.label(),
        status: row.status.label(),
        stage: row
            .progress
            .stage
            .map(codeskimr_application::stage::StageKind::label),
        done: row.progress.done,
        total: row.progress.total,
        stage_elapsed_ms: row.progress.stage_elapsed_ms,
        started_ms: row.started_ms,
        updated_ms: row.updated_ms,
        ended_ms: row.ended_ms,
        code: row.code.map(ErrorCode::id),
        snapshot: row.snapshot.map(codeskimr_domain::SnapshotId::get),
    }
}

/// Lists the running and the recently closed jobs of the register.
pub struct JobsList {
    pub(super) register: Arc<dyn JobRegister>,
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
        let rows = self.register.list(now_ms(), &JobLimits::STANDARD)?;
        Ok(JobsOut {
            schema: JOBS_SCHEMA,
            jobs: rows.iter().map(wire).collect(),
        })
    }
}

/// The input of `jobs.cancel`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct JobCancelInput {
    /// The row of the register, from `jobs.list`.
    pub job: u64,
}

/// The answer of `jobs.cancel`: the request is made, the scan ends when its process sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobCancelOut {
    /// The row that was asked to stop.
    pub job: u64,
}

/// Asks a scan of another process to stop. Only the flag in the register is set; the process that
/// runs the scan reads it and ends the scan itself (ADR 0120).
pub struct JobsCancel {
    pub(super) register: Arc<dyn JobRegister>,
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
        if self.register.request_cancel(JobId::new(job))? {
            Ok(JobCancelOut { job })
        } else {
            Err(CodedError::new(ErrorCode::JobNotCancellable))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use codeskimr_application::ports::{JobEnd, JobStart};
    use codeskimr_application::registry::CommandExt;
    use codeskimr_codes::Coded;
    use codeskimr_domain::{JobStatus, ProjectId, ScanMode, ScanOrigin, SnapshotId};
    use codeskimr_storage::SqliteStore;

    use super::*;
    use crate::principal;

    #[test]
    fn the_command_lists_what_the_register_holds_newest_first() {
        let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
        for project in [1, 2] {
            let id = store
                .begin(
                    &JobStart {
                        project: ProjectId::new(project),
                        origin: ScanOrigin::Terminal,
                        mode: ScanMode::Full,
                        owner: String::from("someone"),
                    },
                    now_ms(),
                    &JobLimits::STANDARD,
                )
                .unwrap();
            if project == 1 {
                let end = JobEnd {
                    status: JobStatus::Finished,
                    code: None,
                    snapshot: Some(SnapshotId::new(9)),
                };
                store.end(id, &end, now_ms()).unwrap();
            }
        }
        let list = JobsList { register: store };
        let answer = list.run(&principal::resolve(), ()).unwrap();
        assert_eq!(answer.schema, 1);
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

    fn running(store: &SqliteStore, origin: ScanOrigin) -> JobId {
        store
            .begin(
                &JobStart {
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
    fn the_cancel_command_flags_a_running_job_and_refuses_the_others() {
        let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
        let id = running(&store, ScanOrigin::Terminal);
        let mcp = running(&store, ScanOrigin::Mcp);
        let cancel = JobsCancel {
            register: store.clone(),
        };
        let who = principal::resolve();

        let done = cancel.run(&who, JobCancelInput { job: id.get() }).unwrap();
        assert_eq!(done.job, id.get());
        assert!(store.cancel_requested(id).unwrap());

        let unknown = cancel.run(&who, JobCancelInput { job: 999 }).unwrap_err();
        assert_eq!(unknown.code(), ErrorCode::JobNotCancellable);
        let refused = cancel
            .run(&who, JobCancelInput { job: mcp.get() })
            .unwrap_err();
        assert_eq!(refused.code(), ErrorCode::JobNotCancellable);
    }
}
