//! `projects.database_sizes` through the path the server takes: the room of the tables and
//! indexes of the file of a scanned project.

use serde_json::json;

use super::stats_tests::project;
use super::tests::Fixture;

#[test]
fn the_tables_and_indexes_of_a_scanned_project_are_listed_largest_first() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let answer = fixture
        .call("projects.database_sizes", json!({ "project": id }))
        .unwrap();
    let entries = answer["entries"].as_array().unwrap();
    assert!(
        entries
            .iter()
            .any(|entry| entry["name"] == "files" && entry["kind"] == "table"),
        "{answer}"
    );
    let bytes: Vec<u64> = entries
        .iter()
        .map(|entry| entry["bytes"].as_u64().unwrap())
        .collect();
    assert!(bytes.windows(2).all(|pair| pair[0] >= pair[1]), "{bytes:?}");
    assert_eq!(answer["used_bytes"], json!(bytes.iter().sum::<u64>()));
    assert!(answer["page_bytes"].as_u64().unwrap() > 0, "{answer}");
}

#[test]
fn an_unknown_project_is_refused_with_its_code() {
    let fixture = Fixture::installed(None);
    let unknown = fixture.call("projects.database_sizes", json!({ "project": 9999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}

#[test]
fn shrinking_the_file_of_a_scanned_project_reports_both_sizes() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let answer = fixture
        .call("projects.compact", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["project"], json!(id), "{answer}");
    assert!(answer["before_bytes"].as_u64().unwrap() > 0, "{answer}");
    // A tiny file may come out a page larger (the pages of the new copy), so only that it is there.
    assert!(answer["after_bytes"].as_u64().unwrap() > 0, "{answer}");
    let unknown = fixture.call("projects.compact", json!({ "project": 9999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}

#[test]
fn a_project_with_a_running_scan_is_not_shrunk() {
    use std::num::NonZeroU32;

    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_domain::{FolderPath, ProjectName, ProjectSource};
    use codeskimr_storage::SqliteStore;

    use super::projects_compact::compact_answer;
    use crate::running::RunningScans;
    use crate::scan_lock::FreeLocks;

    let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
    let running = RunningScans::default();
    running.read_register_on_start(std::sync::Arc::new(
        SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap(),
    ));
    let project = store
        .register_project(
            ProjectName::new("demo").unwrap(),
            ProjectSource::Folder(FolderPath::new("/work/demo").unwrap()),
        )
        .unwrap();
    let scanning = running.start(project.id).unwrap();
    let refused = compact_answer(&store, (&running, &FreeLocks), project.id).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::SnapshotInProgress);
    drop(scanning);
    compact_answer(&store, (&running, &FreeLocks), project.id).unwrap();
    assert!(!running.is_running(project.id));
}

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
    let project = super::projects_tests::demo_project(&store);
    (store, project.id, running)
}

#[test]
fn shrinking_in_the_console_leaves_a_closed_row_in_the_job_register() {
    use codeskimr_application::ports::{JobLimits, JobRegister};
    use codeskimr_domain::{JobKind, JobStatus, ScanOrigin};

    use crate::compact_console::compact_in_console;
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

    use crate::compact_console::compact_in_console;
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

#[test]
fn shrinking_is_refused_while_another_program_holds_the_scan_lock() {
    use codeskimr_application::ports::ScanLocks;
    use codeskimr_codes::{Coded, ErrorCode};

    use super::projects_compact::compact_answer;
    use crate::scan_lock::FileScanLocks;

    let (store, project, running) = registered_project();
    let folder = tempfile::tempdir().unwrap();
    // Two lock objects over one folder stand for two programs.
    let other_program = FileScanLocks::in_folder(folder.path());
    let this_program = FileScanLocks::in_folder(folder.path());
    let scanning = other_program.try_lock(project).unwrap();
    let refused = compact_answer(store.as_ref(), (&running, &this_program), project).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::SnapshotInProgress);
    drop(scanning);
    compact_answer(store.as_ref(), (&running, &this_program), project).unwrap();
}
