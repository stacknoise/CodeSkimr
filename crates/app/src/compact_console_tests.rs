//! The console path of `codeskimr compact`: the row in the job register and the refusal while
//! another process scans.

/// A store that is the catalog and the job register at once, with a project in it.
fn registered_project() -> (
    std::sync::Arc<codeskimr_storage::SqliteStore>,
    codeskimr_domain::ProjectId,
    crate::running::RunningScans,
) {
    use std::num::NonZeroU32;

    use codeskimr_storage::SqliteStore;

    let store = std::sync::Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
    let running = crate::running::RunningScans::default();
    running.read_register_on_start(store.clone());
    let project = crate::ui_commands::projects_tests::demo_project(&store);
    (store, project.id, running)
}

#[test]
fn shrinking_in_the_console_leaves_a_closed_row_in_the_job_register() {
    use codeskimr_application::ports::{JobLimits, JobRegister};
    use codeskimr_domain::{JobKind, JobStatus, ScanOrigin};

    use super::compact_console::compact_in_console;
    use crate::job_mirror::now_ms;
    use crate::scan_lock::FreeLocks;

    let (store, project, running) = registered_project();
    compact_in_console(&store, (&running, &FreeLocks), project).unwrap();
    let rows = store.list(now_ms(), &JobLimits::STANDARD).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (
            rows[0].kind,
            rows[0].project,
            rows[0].origin,
            rows[0].status
        ),
        (
            JobKind::Compact,
            project,
            ScanOrigin::Terminal,
            JobStatus::Finished
        )
    );
    assert_eq!(rows[0].snapshot, None);
}

#[test]
fn shrinking_in_the_console_is_refused_while_another_process_scans_and_says_so_in_the_row() {
    use codeskimr_application::ports::{JobLimits, JobRegister, JobStart};
    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_domain::{JobKind, JobStatus, ScanMode, ScanOrigin};

    use super::compact_console::compact_in_console;
    use crate::job_mirror::now_ms;
    use crate::scan_lock::FreeLocks;

    let (store, project, running) = registered_project();
    let foreign = JobStart {
        kind: JobKind::Scan,
        project,
        origin: ScanOrigin::Watch,
        mode: ScanMode::Incremental,
        owner: "another-process".to_owned(),
    };
    store
        .begin(&foreign, now_ms(), &JobLimits::STANDARD)
        .unwrap();
    let refused = compact_in_console(&store, (&running, &FreeLocks), project).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::SnapshotInProgress);
    let rows = store.list(now_ms(), &JobLimits::STANDARD).unwrap();
    let ours = rows
        .iter()
        .find(|row| row.owner != "another-process")
        .unwrap();
    assert_eq!(
        (ours.status, ours.code),
        (JobStatus::Failed, Some(ErrorCode::SnapshotInProgress))
    );
}
