//! Tests of the pruning of the base references of a clone (issue #2519; tests only).

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::{prune_base_refs, prune_to};
use crate::consts::{BASE_REFS_DIR, GIT_DIR_NAME};

/// A reference file written `age` seconds ago.
fn reference(clone: &Path, name: &str, age: u64) {
    let path = clone.join(GIT_DIR_NAME).join(BASE_REFS_DIR).join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "0000").unwrap();
    let time = SystemTime::now() - Duration::from_secs(age);
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(time)
        .unwrap();
}

fn exists(clone: &Path, name: &str) -> bool {
    clone
        .join(GIT_DIR_NAME)
        .join(BASE_REFS_DIR)
        .join(name)
        .exists()
}

#[test]
fn the_newest_references_stay_and_the_older_ones_go_in_every_place() {
    let clone = tempfile::tempdir().unwrap();
    reference(clone.path(), "tags/v1", 400);
    reference(clone.path(), "heads/feature/a", 300);
    reference(clone.path(), "commits/abc", 200);
    reference(clone.path(), "heads/feature/b", 100);
    prune_to(clone.path(), 2);
    assert!(!exists(clone.path(), "tags/v1"));
    assert!(!exists(clone.path(), "heads/feature/a"));
    assert!(exists(clone.path(), "commits/abc"));
    assert!(exists(clone.path(), "heads/feature/b"));
}

#[test]
fn nothing_goes_while_there_are_not_more_than_the_limit() {
    let clone = tempfile::tempdir().unwrap();
    reference(clone.path(), "tags/v1", 400);
    reference(clone.path(), "tags/v2", 100);
    prune_to(clone.path(), 2);
    assert!(exists(clone.path(), "tags/v1") && exists(clone.path(), "tags/v2"));
}

#[test]
fn a_clone_without_base_references_is_left_alone() {
    let clone = tempfile::tempdir().unwrap();
    prune_to(clone.path(), 1);
    assert!(fs::read_dir(clone.path()).unwrap().next().is_none());
}

#[cfg(unix)]
#[test]
fn a_link_is_not_followed_and_nothing_outside_the_references_is_removed() {
    let clone = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("keep.txt"), "x").unwrap();
    reference(clone.path(), "tags/old", 500);
    reference(clone.path(), "tags/new", 10);
    let dir = clone.path().join(GIT_DIR_NAME).join(BASE_REFS_DIR);
    std::os::unix::fs::symlink(outside.path(), dir.join("linked")).unwrap();
    prune_to(clone.path(), 1);
    assert!(outside.path().join("keep.txt").exists());
    assert!(exists(clone.path(), "tags/new"));
}

#[test]
fn the_reference_that_the_fetch_asked_for_stays_however_old_its_file_is() {
    let clone = tempfile::tempdir().unwrap();
    let total = crate::consts::BASE_REFS_KEEP + 2;
    reference(clone.path(), "tags/needed", 100_000);
    for number in 0..total {
        reference(
            clone.path(),
            &format!("tags/other{number}"),
            10 + number as u64,
        );
    }
    let target = format!("{BASE_REFS_DIR}/tags/needed");
    prune_base_refs(clone.path(), Some(&target));
    assert!(
        exists(clone.path(), "tags/needed"),
        "the asked reference was removed"
    );
    assert!(!exists(clone.path(), &format!("tags/other{}", total - 1)));
}
