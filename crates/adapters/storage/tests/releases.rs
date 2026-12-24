//! The names of releases: naming, clearing, uniqueness and listing (ADR 0290).

#[cfg(test)]
mod common;

use codeskimr_application::ports::ReleaseStore;
use codeskimr_domain::{ProjectId, ReleaseName, ReleaseNote, SnapshotId};
use codeskimr_storage::ProjectDb;
use common::{code_of, three_snapshots};

const FIRST: u64 = 10;
const SECOND: u64 = 20;
const OTHER_PROJECT_SNAPSHOT: u64 = 30;
const NAME: &str = "v2.3.0";
const NOTE: &str = "Winter release";

#[cfg(test)]
fn project() -> ProjectId {
    ProjectId::new(1)
}

/// Two projects with the snapshots 10 and 20 (project 1) and 30 (project 2), nothing named.
#[cfg(test)]
fn fresh() -> ProjectDb {
    three_snapshots((vec![], vec![]), (vec![], vec![]), (vec![], vec![]))
}

/// Names a snapshot of project 1, with the note `NOTE` if `noted` is set.
#[cfg(test)]
fn put_noted(store: &ProjectDb, snapshot: u64, text: &str, noted: bool) {
    let note = noted.then(|| ReleaseNote::new(NOTE).unwrap());
    store
        .name_snapshot(
            project(),
            SnapshotId::new(snapshot),
            &name(text),
            note.as_ref(),
        )
        .unwrap();
}

/// Names a snapshot of project 1 without a note.
#[cfg(test)]
fn put(store: &ProjectDb, snapshot: u64, text: &str) {
    put_noted(store, snapshot, text, false);
}

#[cfg(test)]
fn name(text: &str) -> ReleaseName {
    ReleaseName::new(text).unwrap()
}

#[test]
fn a_named_snapshot_is_listed_with_its_note_and_found_by_name() {
    let store = fresh();
    put_noted(&store, FIRST, NAME, true);

    let releases = store.releases(project()).unwrap();
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].snapshot.id, SnapshotId::new(FIRST));
    assert_eq!(releases[0].name.as_str(), NAME);
    assert_eq!(
        releases[0].note.as_ref().map(ReleaseNote::as_str),
        Some(NOTE)
    );
    assert_eq!(
        store.release_snapshot(project(), &name(NAME)).unwrap(),
        Some(SnapshotId::new(FIRST))
    );
}

#[test]
fn releases_come_newest_first_and_ordinary_snapshots_are_left_out() {
    let store = fresh();
    put(&store, FIRST, "v1");
    put(&store, SECOND, "v2");
    let names: Vec<_> = store
        .releases(project())
        .unwrap()
        .iter()
        .map(|release| release.name.to_string())
        .collect();
    assert_eq!(names, ["v2", "v1"]);

    store
        .clear_release(project(), SnapshotId::new(SECOND))
        .unwrap();
    assert_eq!(store.releases(project()).unwrap().len(), 1);
    assert_eq!(
        store.release_snapshot(project(), &name("v2")).unwrap(),
        None
    );
}

#[test]
fn a_name_is_unique_within_a_project_but_not_across_projects() {
    let store = fresh();
    put(&store, FIRST, NAME);
    let error = store
        .name_snapshot(project(), SnapshotId::new(SECOND), &name(NAME), None)
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-131");

    store
        .name_snapshot(
            ProjectId::new(2),
            SnapshotId::new(OTHER_PROJECT_SNAPSHOT),
            &name(NAME),
            None,
        )
        .unwrap();
}

#[test]
fn naming_a_snapshot_again_replaces_name_and_note_without_a_clash_with_itself() {
    let store = fresh();
    put_noted(&store, FIRST, NAME, true);
    put(&store, FIRST, NAME);
    assert!(store.releases(project()).unwrap()[0].note.is_none());
    put(&store, FIRST, "v2.3.1");
    assert_eq!(
        store.release_snapshot(project(), &name(NAME)).unwrap(),
        None
    );
}

#[test]
fn a_snapshot_of_another_project_or_an_unknown_one_cannot_be_named() {
    let store = fresh();
    for snapshot in [OTHER_PROJECT_SNAPSHOT, 999] {
        let error = store
            .name_snapshot(project(), SnapshotId::new(snapshot), &name(NAME), None)
            .unwrap_err();
        assert_eq!(code_of(&error), "CMP-201");
    }
    let error = store
        .name_snapshot(ProjectId::new(9), SnapshotId::new(FIRST), &name(NAME), None)
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-201");
}

#[test]
fn a_hidden_snapshot_gives_its_name_back() {
    let store = fresh();
    put(&store, FIRST, NAME);
    assert_eq!(store.expire_snapshots(project(), &[FIRST]).unwrap(), 1);
    assert_eq!(store.releases(project()).unwrap().len(), 0);
    put(&store, SECOND, NAME);
}

#[test]
fn names_are_trimmed_and_checked() {
    assert_eq!(ReleaseName::new("  v1  ").unwrap().as_str(), "v1");
    assert!(ReleaseName::new("   ").is_err());
    assert!(ReleaseName::new("v1\nv2").is_err());
    assert!(ReleaseName::new("x".repeat(65)).is_err());
    assert!(ReleaseName::new("x".repeat(64)).is_ok());
    assert!(ReleaseNote::new("x".repeat(201)).is_err());
}
