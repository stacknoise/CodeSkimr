//! Tests of the fork point of a followed branch (tests only).

use std::path::Path;
use std::process::Command;

use super::fork_point;

const WORK_REF: &str = "refs/codeskimr/work/1/agent/a";
const PROJECT_REF: &str = "refs/remotes/origin/main";

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// An empty commit on the current branch, which `reference` then points to; returns its hash.
fn commit(dir: &Path, message: &str, reference: Option<&str>) -> String {
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
    if let Some(name) = reference {
        git(dir, &["update-ref", name, "HEAD"]);
    }
    git(dir, &["rev-parse", "HEAD"])
}

fn found(dir: &Path, work: &str, project: &str) -> Option<String> {
    fork_point(dir, work, project).map(|point| point.commit.as_str().to_owned())
}

fn approximate(dir: &Path, work: &str, project: &str) -> Option<bool> {
    fork_point(dir, work, project).map(|point| point.approximate)
}

fn init() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    dir
}

/// A repository whose `main` has moved on after the work forked from it; the fork commit.
fn moved_on() -> (tempfile::TempDir, String) {
    let dir = init();
    let fork = commit(dir.path(), "one", None);
    git(dir.path(), &["checkout", "-q", "-b", "agent/a"]);
    commit(dir.path(), "work", Some(WORK_REF));
    git(dir.path(), &["checkout", "-q", "main"]);
    commit(dir.path(), "two", Some(PROJECT_REF));
    (dir, fork)
}

#[test]
fn the_fork_point_is_the_merge_base_even_when_the_project_branch_moved_on() {
    let (dir, fork) = moved_on();
    assert_eq!(found(dir.path(), WORK_REF, PROJECT_REF), Some(fork));
    assert_eq!(approximate(dir.path(), WORK_REF, PROJECT_REF), Some(false));
}

#[test]
fn a_missing_reference_gives_no_fork_point() {
    let (dir, _) = moved_on();
    assert!(found(dir.path(), "refs/codeskimr/work/2/none", PROJECT_REF).is_none());
    assert!(found(dir.path(), WORK_REF, "refs/remotes/origin/none").is_none());
}

#[test]
fn histories_that_do_not_meet_give_the_tip_of_the_project_branch() {
    let dir = init();
    let project = commit(dir.path(), "project", Some(PROJECT_REF));
    // A second root commit: what a shallow clone shows when the fork lies beyond its depth.
    git(dir.path(), &["checkout", "-q", "--orphan", "agent/a"]);
    commit(dir.path(), "work", Some(WORK_REF));
    assert_eq!(found(dir.path(), WORK_REF, PROJECT_REF), Some(project));
    assert_eq!(approximate(dir.path(), WORK_REF, PROJECT_REF), Some(true));
}
