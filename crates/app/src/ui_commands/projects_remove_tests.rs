//! `projects.remove` through the same path the server takes, and its refusal while a scan runs.

use std::fs;
use std::num::NonZeroU32;
use std::sync::Arc;

use codeskimr_application::ports::{ProjectRepository, ProjectToolCheck};
use codeskimr_application::registry::CommandExt;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{BranchName, GitUrl, Project, ProjectId, ProjectName, ProjectSource};
use codeskimr_source::GitCache;
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use super::projects_remove::{RemoveInput, RemoveProject};
use super::projects_tests::{BrokenFirst, context, demo_project};
use super::tests::Fixture;
use crate::principal;
use crate::running::RunningScans;

#[test]
fn a_removed_project_is_gone_from_the_list_and_its_files_stay() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let removed = fixture
        .call("projects.remove", json!({ "project": project }))
        .unwrap();
    assert_eq!(removed["project"], project);
    assert!(removed.get("left_behind").is_none());
    let list = fixture.call("projects.list", Value::Null).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 0);
    assert!(fs::metadata(fixture.root.path().join("app/Calculator.cs")).is_ok());
    for id in ["projects.rescan", "projects.remove"] {
        let again = fixture.call(id, json!({ "project": project }));
        assert_eq!(again, Err("PRJ-201"), "{id}");
    }
}

#[test]
fn a_project_can_be_added_again_after_its_removal() {
    let fixture = Fixture::installed(None);
    let first = fixture.scanned();
    fixture
        .call("projects.remove", json!({ "project": first }))
        .unwrap();
    let second = fixture.scanned();
    let list = fixture.call("projects.list", Value::Null).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["id"], second);
}

#[test]
fn removing_a_git_project_deletes_its_clone_in_the_data_folder() {
    let fixture = Fixture::installed(None);
    let url = GitUrl::new("https://example.org/demo.git").unwrap();
    let branch = BranchName::new("main").unwrap();
    let store = SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap();
    let project = Project {
        id: ProjectId::new(1),
        name: ProjectName::new("demo").unwrap(),
        source: ProjectSource::Git {
            url: url.clone(),
            branch: branch.clone(),
            credential: None,
        },
        layers: Vec::new(),
    };
    store.save_project(&project).unwrap();
    let cache = GitCache::new(fixture.locations.git_cache());
    let clone = cache.checkout_dir(&url, &branch);
    fs::create_dir_all(&clone).unwrap();
    fs::write(clone.join("lib.rs"), "fn one() {}").unwrap();
    fixture
        .call("projects.remove", json!({ "project": 1 }))
        .unwrap();
    assert!(!clone.exists());
}

#[test]
fn a_clone_that_cannot_be_deleted_is_named_in_the_answer_and_the_removal_stands() {
    let fixture = Fixture::installed(None);
    let url = GitUrl::new("https://example.org/held.git").unwrap();
    let branch = BranchName::new("main").unwrap();
    let store = SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap();
    let project = Project {
        id: ProjectId::new(1),
        name: ProjectName::new("held").unwrap(),
        source: ProjectSource::Git {
            url: url.clone(),
            branch: branch.clone(),
            credential: None,
        },
        layers: Vec::new(),
    };
    store.save_project(&project).unwrap();
    // A file where the cache folder should be: the clone can be neither found nor deleted.
    let cache_root = fixture.locations.git_cache();
    fs::create_dir_all(cache_root.parent().unwrap()).unwrap();
    fs::write(&cache_root, "in the way").unwrap();
    let expected = GitCache::new(cache_root).checkout_dir(&url, &branch);
    let removed = fixture
        .call("projects.remove", json!({ "project": 1 }))
        .unwrap();
    assert_eq!(removed["project"], 1);
    assert_eq!(removed["left_behind"], expected.to_string_lossy().as_ref());
    let list = fixture.call("projects.list", Value::Null).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 0);
}

/// A store with one folder project and the command that removes it; `running` reads the
/// register of that store when a scan or a removal starts.
fn demo(running: &RunningScans) -> (Arc<SqliteStore>, Project, RemoveProject, RemoveInput) {
    let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
    running.read_register_on_start(store.clone());
    let project = demo_project(&store);
    let tools: Arc<dyn ProjectToolCheck> = Arc::new(BrokenFirst);
    let command = RemoveProject {
        projects: store.clone(),
        removal: store.clone(),
        locks: Arc::new(crate::scan_lock::FreeLocks),
        context: context(tools, running.clone()),
    };
    let input = RemoveInput {
        project: project.id.get(),
    };
    (store, project, command, input)
}

#[test]
fn a_project_with_a_running_scan_is_not_removed() {
    let running = RunningScans::default();
    let (store, project, command, input) = demo(&running);
    let scanning = running.start(project.id).unwrap();
    let refused = command.run(&principal::resolve(), input).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::SnapshotInProgress);
    assert_eq!(store.project(project.id).unwrap(), project);
    drop(scanning);
    command.run(&principal::resolve(), input).unwrap();
    let gone = store.project(project.id).unwrap_err();
    assert_eq!(gone.code(), ErrorCode::ProjectNotFound);
    // The scan lock is released again.
    assert!(!running.is_running(project.id));
}

#[test]
fn a_caller_without_the_right_to_register_cannot_remove() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let reader = principal::reader();
    let refused = fixture.call_as(reader, "projects.remove", json!({ "project": project }));
    assert_eq!(refused, Err("AUTH-401"));
    let list = fixture.call("projects.list", Value::Null).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 1);
}

#[test]
fn a_project_that_another_process_scans_is_not_removed_even_when_nobody_watches() {
    use codeskimr_application::ports::{JobLimits, JobRegister, JobStart};
    use codeskimr_domain::{JobKind, ScanMode, ScanOrigin};

    use crate::job_mirror::now_ms;

    let running = RunningScans::default();
    let (store, project, command, input) = demo(&running);
    let start = JobStart {
        kind: JobKind::Scan,
        project: project.id,
        origin: ScanOrigin::Terminal,
        mode: ScanMode::Full,
        owner: String::from("another process"),
    };
    let job = store.begin(&start, now_ms(), &JobLimits::STANDARD).unwrap();
    let refused = command.run(&principal::resolve(), input).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::SnapshotInProgress);
    assert_eq!(store.project(project.id).unwrap(), project);
    let end = codeskimr_application::jobs::end_of(Err(ErrorCode::SnapshotInProgress));
    store.end(job, &end, now_ms()).unwrap();
    command.run(&principal::resolve(), input).unwrap();
}
