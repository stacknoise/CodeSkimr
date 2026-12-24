//! The names of releases: naming, clearing, uniqueness and listing (ADR 0290).

#[cfg(test)]
mod common;

use codeskimr_application::ports::ReleaseStore;
use codeskimr_domain::{ProjectId, ReleaseName, ReleaseNote, SnapshotId};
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

#[cfg(test)]
fn name(text: &str) -> ReleaseName {
    ReleaseName::new(text).unwrap()
}

#[test]
fn a_named_snapshot_is_listed_with_its_note_and_found_by_name() {
    let store = three_snapshots((vec![], vec![]), (vec![], vec![]), (vec![], vec![]));
    let note = ReleaseNote::new(NOTE).unwrap();
    store
        .name_snapshot(project(), SnapshotId::new(FIRST), &name(NAME), Some(&note))
        .unwrap();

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
    let store = three_snapshots((vec![], vec![]), (vec![], vec![]), (vec![], vec![]));
    store
        .name_snapshot(project(), SnapshotId::new(FIRST), &name("v1"), None)
        .unwrap();
    store
        .name_snapshot(project(), SnapshotId::new(SECOND), &name("v2"), None)
        .unwrap();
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
    let store = three_snapshots((vec![], vec![]), (vec![], vec![]), (vec![], vec![]));
    store
        .name_snapshot(project(), SnapshotId::new(FIRST), &name(NAME), None)
        .unwrap();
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
    let store = three_snapshots((vec![], vec![]), (vec![], vec![]), (vec![], vec![]));
    let note = ReleaseNote::new(NOTE).unwrap();
    store
        .name_snapshot(project(), SnapshotId::new(FIRST), &name(NAME), Some(&note))
        .unwrap();
    store
        .name_snapshot(project(), SnapshotId::new(FIRST), &name(NAME), None)
        .unwrap();
    assert!(store.releases(project()).unwrap()[0].note.is_none());
    store
        .name_snapshot(project(), SnapshotId::new(FIRST), &name("v2.3.1"), None)
        .unwrap();
    assert_eq!(
        store.release_snapshot(project(), &name(NAME)).unwrap(),
        None
    );
}

#[test]
fn a_snapshot_of_another_project_or_an_unknown_one_cannot_be_named() {
    let store = three_snapshots((vec![], vec![]), (vec![], vec![]), (vec![], vec![]));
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
    let store = three_snapshots((vec![], vec![]), (vec![], vec![]), (vec![], vec![]));
    store
        .name_snapshot(project(), SnapshotId::new(FIRST), &name(NAME), None)
        .unwrap();
    assert_eq!(store.expire_snapshots(project(), &[FIRST]).unwrap(), 1);
    assert!(store.releases(project()).unwrap().is_empty());
    store
        .name_snapshot(project(), SnapshotId::new(SECOND), &name(NAME), None)
        .unwrap();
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
