//! Tests of the removal of the references of an ended work (tests only).

use std::fs;
use std::path::Path;

use codeskimr_domain::WorkId;

use super::remove_work_refs;
use crate::consts::{GIT_DIR_NAME, WORK_FETCH_TARGET};

fn reference(clone: &Path, work: u64, name: &str) -> std::path::PathBuf {
    let path = clone
        .join(GIT_DIR_NAME)
        .join(WORK_FETCH_TARGET)
        .join(work.to_string())
        .join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "0000").unwrap();
    path
}

#[test]
fn only_the_references_of_the_ended_work_go() {
    let clone = tempfile::tempdir().unwrap();
    let ended = reference(clone.path(), 7, "agent/a");
    let other = reference(clone.path(), 8, "agent/b");
    remove_work_refs(clone.path(), WorkId::new(7));
    assert!(!ended.exists());
    assert!(other.exists());
}

#[test]
fn a_clone_without_references_of_the_work_is_left_alone() {
    let clone = tempfile::tempdir().unwrap();
    let other = reference(clone.path(), 8, "agent/b");
    remove_work_refs(clone.path(), WorkId::new(7));
    assert!(other.exists());
}

#[cfg(unix)]
#[test]
fn a_link_in_place_of_the_folder_is_not_followed() {
    let clone = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("keep"), "x").unwrap();
    let folder = clone.path().join(GIT_DIR_NAME).join(WORK_FETCH_TARGET);
    fs::create_dir_all(&folder).unwrap();
    std::os::unix::fs::symlink(outside.path(), folder.join("7")).unwrap();
    remove_work_refs(clone.path(), WorkId::new(7));
    assert!(outside.path().join("keep").exists());
}
