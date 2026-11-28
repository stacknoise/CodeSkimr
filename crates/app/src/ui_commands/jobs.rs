//! The command that lists the jobs of the job register (ADR 0120): the scans that run in other
//! processes now and the ones that ended lately. The answer holds ids, labels and numbers only.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{JobLimits, JobRegister, JobRow};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Permission;
use serde::Serialize;

use super::consts::{
    JOB_KIND_SCAN, JOBS_LIST, JOBS_LIST_DESCRIPTION, JOBS_LIST_TITLE, JOBS_SCHEMA,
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

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use codeskimr_application::ports::{JobEnd, JobStart};
    use codeskimr_application::registry::CommandExt;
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
}
