//! The base scans of the browser, through the path the server takes (ADR 0305, package 4).

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::*;
use crate::git_canary_tests::git;
use crate::ui_commands::tests::Fixture;

/// Makes the folder a repository with one commit that carries the tag `v1`.
fn tagged_repository(dir: &Path) {
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", "one"]);
    git(dir, &["tag", "v1"]);
}

/// A project whose folder is a repository with the tag `v1` on its first commit and one more
/// commit; the project is added and scanned at the newest state.
fn project_with_tag(fixture: &Fixture) -> u64 {
    let dir = Path::new(&fixture.folder()).to_path_buf();
    tagged_repository(&dir);
    fs::write(dir.join("Extra.cs"), "class Extra { void Run() { } }\n").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "two"]);
    fixture.scanned()
}

fn scan_base(
    fixture: &Fixture,
    project: u64,
    kind: &str,
    name: &str,
) -> Result<Value, &'static str> {
    fixture.call(
        "snapshots.scan_base",
        json!({ "project": project, "kind": kind, "name": name }),
    )
}

/// The rows of `snapshots.list` that are no base scans, and the number of those that are.
fn snapshot_count(fixture: &Fixture, project: u64) -> (usize, usize) {
    let listed = fixture
        .call("snapshots.list", json!({ "project": project }))
        .unwrap();
    let rows = listed["snapshots"].as_array().unwrap();
    let bases = rows.iter().filter(|row| row["base"] == json!(true)).count();
    (rows.len() - bases, bases)
}

#[test]
fn a_base_scan_from_the_browser_leaves_the_history_alone_and_can_be_deleted() {
    let fixture = Fixture::installed(None);
    let project = project_with_tag(&fixture);
    assert_eq!(snapshot_count(&fixture, project), (1, 0));

    let scanned = scan_base(&fixture, project, "tag", "v1").unwrap();
    assert_eq!(scanned["project"], json!(project));
    assert!(scanned["symbols"].as_u64().unwrap() > 0, "{scanned}");
    assert_eq!(
        snapshot_count(&fixture, project),
        (1, 1),
        "the history stays"
    );

    let deleted = fixture
        .call("snapshots.delete_base", json!({ "project": project }))
        .unwrap();
    assert_eq!(deleted["deleted"], json!(1));
    assert_eq!(snapshot_count(&fixture, project), (1, 0));
    let again = fixture
        .call("snapshots.delete_base", json!({ "project": project }))
        .unwrap();
    assert_eq!(again["deleted"], json!(0));
}

#[test]
fn a_name_that_fits_no_commit_and_a_hostile_name_are_refused_with_their_codes() {
    let fixture = Fixture::installed(None);
    let project = project_with_tag(&fixture);
    assert_eq!(scan_base(&fixture, project, "tag", "v9"), Err("CMP-403"));
    assert_eq!(scan_base(&fixture, project, "tag", "a:b"), Err("API-101"));
    assert_eq!(
        scan_base(&fixture, project, "release", "v1"),
        Err("API-101")
    );
}

/// A result that a scan may end with.
fn a_result() -> BaseScanned {
    BaseScanned {
        project: 1,
        snapshot: 7,
        files: 2,
        symbols: 3,
        seconds: 0.5,
    }
}

type Waiter = std::thread::JoinHandle<Result<BaseScanned, CodedError>>;

/// A scan that runs, and a request that joined it and waits in a thread.
fn leader_and_waiter<'a>(flights: &'a Flights, key: &Key) -> (Leader<'a>, Waiter) {
    let leader = flights.join(key.clone()).ok().unwrap();
    let joined = flights.join(key.clone()).err().unwrap();
    (leader, std::thread::spawn(move || joined.wait()))
}

#[test]
fn a_request_for_a_base_that_runs_joins_it_and_gets_its_result() {
    let flights = Flights::default();
    let key = (1, "tag".to_owned(), "v1".to_owned());
    let (leader, waiter) = leader_and_waiter(&flights, &key);
    let result = a_result();
    leader.flight.finish(Ok(result.clone()));
    assert_eq!(waiter.join().unwrap().unwrap(), result);
    drop(leader);
    assert!(
        flights.join(key).is_ok(),
        "the base is free again after the scan"
    );
}

#[test]
fn a_scan_that_ends_without_a_result_fails_those_who_wait() {
    let flights = Flights::default();
    let key = (1, "tag".to_owned(), "v1".to_owned());
    let leader = flights.join(key.clone()).ok().unwrap();
    let joined = flights.join(key).err().unwrap();
    drop(leader);
    let error = joined.wait().unwrap_err();
    assert_eq!(error.code(), ErrorCode::BaseWorkFailed);
}

#[test]
fn other_bases_do_not_join_each_other() {
    let flights = Flights::default();
    let first = flights.join((1, "tag".to_owned(), "v1".to_owned()));
    let other_name = flights.join((1, "tag".to_owned(), "v2".to_owned()));
    let other_project = flights.join((2, "tag".to_owned(), "v1".to_owned()));
    assert!(first.is_ok() && other_name.is_ok() && other_project.is_ok());
}

#[test]
fn a_reader_may_neither_scan_a_base_nor_delete_the_base_scans() {
    let fixture = Fixture::installed(None);
    let project = project_with_tag(&fixture);
    let as_reader = |id: &str, input: Value| fixture.call_as(crate::principal::reader(), id, input);
    let scan = json!({ "project": project, "kind": "tag", "name": "v1" });
    assert_eq!(as_reader("snapshots.scan_base", scan), Err("AUTH-401"));
    scan_base(&fixture, project, "tag", "v1").unwrap();
    let delete = json!({ "project": project });
    assert_eq!(as_reader("snapshots.delete_base", delete), Err("AUTH-401"));
    assert_eq!(
        snapshot_count(&fixture, project),
        (1, 1),
        "nothing was deleted"
    );
}

#[test]
fn the_hourly_limit_holds_for_the_browser_too() {
    let fixture = Fixture::installed_with(None, Some("[compare]\nbase_scan_per_hour = 1\n"));
    let project = project_with_tag(&fixture);
    scan_base(&fixture, project, "tag", "v1").unwrap();
    assert_eq!(scan_base(&fixture, project, "tag", "v1"), Err("CMP-406"));
    assert_eq!(
        snapshot_count(&fixture, project),
        (1, 1),
        "only the first scan is kept"
    );
}

#[test]
fn deleting_the_base_scans_of_an_unknown_project_changes_nothing_of_another() {
    let fixture = Fixture::installed(None);
    let project = project_with_tag(&fixture);
    scan_base(&fixture, project, "tag", "v1").unwrap();
    let other = project + 1000;
    assert!(
        fixture
            .call("snapshots.delete_base", json!({ "project": other }))
            .is_err()
    );
    assert_eq!(snapshot_count(&fixture, project), (1, 1));
}

/// A second project: its own folder, a repository with the tag `v1`, added to the fixture.
fn second_project(fixture: &Fixture) -> u64 {
    let dir = fixture.root.path().join("second");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("Other.cs"), "class Other { void Run() { } }\n").unwrap();
    tagged_repository(&dir);
    let added = fixture
        .call("projects.add", json!({ "source": dir.to_string_lossy() }))
        .unwrap();
    added["project"].as_u64().unwrap()
}

#[test]
fn deleting_the_base_scans_touches_only_the_project_that_was_named() {
    let fixture = Fixture::installed(None);
    let first = project_with_tag(&fixture);
    let second = second_project(&fixture);
    scan_base(&fixture, first, "tag", "v1").unwrap();
    scan_base(&fixture, second, "tag", "v1").unwrap();
    let deleted = fixture
        .call("snapshots.delete_base", json!({ "project": first }))
        .unwrap();
    assert_eq!(deleted["deleted"], json!(1));
    assert_eq!(snapshot_count(&fixture, first).1, 0);
    assert_eq!(
        snapshot_count(&fixture, second).1,
        1,
        "the other keeps its base scan"
    );
}

#[test]
fn a_stopped_base_scan_fails_those_who_wait_with_its_code_and_frees_the_base() {
    let flights = Flights::default();
    let key = (1, "tag".to_owned(), "v1".to_owned());
    let (leader, waiter) = leader_and_waiter(&flights, &key);
    leader.flight.finish(Err(ErrorCode::ScanCancelled));
    assert_eq!(
        waiter.join().unwrap().unwrap_err().code(),
        ErrorCode::ScanCancelled
    );
    drop(leader);
    assert!(
        flights.join(key).is_ok(),
        "a stopped scan does not keep the base"
    );
}

#[test]
fn a_request_that_joins_a_finished_scan_gets_its_result_at_once() {
    let flights = Flights::default();
    let key = (1, "tag".to_owned(), "v1".to_owned());
    let leader = flights.join(key.clone()).ok().unwrap();
    let result = a_result();
    leader.flight.finish(Ok(result.clone()));
    // Between `finish` and the removal of the flight a new request joins it and does not wait.
    let late = flights.join(key).err().unwrap();
    assert_eq!(late.wait().unwrap(), result);
    // A later result never replaces the first one.
    leader.flight.finish(Err(ErrorCode::ScanCancelled));
    assert_eq!(late.wait().unwrap(), result);
}

/// A tool check that is never asked: deleting base scans does not look at tools.
struct NoTools;

impl codeskimr_application::ports::ProjectToolCheck for NoTools {
    fn check(&self, _project: ProjectId) -> Result<codeskimr_domain::ToolReport, CodedError> {
        Err(CodedError::new(ErrorCode::DatabaseFailed))
    }

    fn stored(
        &self,
        _project: ProjectId,
    ) -> Result<Option<codeskimr_domain::ToolReport>, CodedError> {
        Ok(None)
    }
}

/// The environment of a service in a test: the folders and the running scans of a fixture.
struct TestEnv {
    global: GlobalOptions,
    locations: Locations,
    events: EventBus,
    secrets: Arc<Secrets>,
    tools: Arc<dyn ProjectToolCheck>,
    running: RunningScans,
}

/// One getter of `ScanEnv` that hands out a field.
macro_rules! getter {
    ($name:ident, $field:ident, $kind:ty) => {
        fn $name(&self) -> &$kind {
            &self.$field
        }
    };
}

impl ScanEnv for TestEnv {
    getter!(global, global, GlobalOptions);
    getter!(locations, locations, Locations);
    getter!(events, events, EventBus);
    getter!(secrets, secrets, Arc<Secrets>);
    getter!(tools, tools, Arc<dyn ProjectToolCheck>);
    getter!(running, running, RunningScans);
}

#[test]
fn deleting_the_base_scans_while_a_scan_runs_ends_with_prj_302_and_deletes_nothing() {
    let fixture = Fixture::installed(None);
    let project = project_with_tag(&fixture);
    scan_base(&fixture, project, "tag", "v1").unwrap();
    let env = Arc::new(TestEnv {
        global: GlobalOptions::default(),
        locations: fixture.locations.clone(),
        events: fixture.events.clone(),
        secrets: Arc::clone(&fixture.secrets),
        tools: Arc::new(NoTools),
        running: RunningScans::default(),
    });
    let store = Arc::new(
        SqliteStore::open(&fixture.locations.database(), std::num::NonZeroU32::MIN).unwrap(),
    );
    let service = BaseScanService {
        context: env.clone(),
        store,
        flights: Flights::default(),
        for_work: false,
    };
    let id = ProjectId::new(project);
    let guard = env.running.start_scan(id).unwrap();
    let refused = service.delete(id).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::SnapshotInProgress);
    assert_eq!(
        snapshot_count(&fixture, project),
        (1, 1),
        "nothing was deleted"
    );
    drop(guard);
    assert_eq!(service.delete(id).unwrap(), 1, "after the scan it works");
}
