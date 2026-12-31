//! Tests of the fork point of a followed branch (tests only).

use std::path::Path;
use std::process::Command;

use super::fork_point;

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

/// A repository whose `main` has moved on after the work forked from it.
fn repository() -> (tempfile::TempDir, String, String) {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["commit", "-q", "--allow-empty", "-m", "one"]);
    let fork = git(dir.path(), &["rev-parse", "HEAD"]);
    git(dir.path(), &["checkout", "-q", "-b", "agent/a"]);
    git(dir.path(), &["commit", "-q", "--allow-empty", "-m", "work"]);
    git(
        dir.path(),
        &["update-ref", "refs/codeskimr/work/1/agent/a", "HEAD"],
    );
    git(dir.path(), &["checkout", "-q", "main"]);
    git(dir.path(), &["commit", "-q", "--allow-empty", "-m", "two"]);
    let moved = git(dir.path(), &["rev-parse", "HEAD"]);
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    (dir, fork, moved)
}

#[test]
fn the_fork_point_is_the_merge_base_even_when_the_project_branch_moved_on() {
    let (dir, fork, moved) = repository();
    let found = fork_point(
        dir.path(),
        "refs/codeskimr/work/1/agent/a",
        "refs/remotes/origin/main",
    );
    assert_eq!(
        found.map(|hash| hash.as_str().to_owned()),
        Some(fork.clone())
    );
    assert_ne!(fork, moved);
}

#[test]
fn a_missing_reference_gives_no_fork_point() {
    let (dir, _, _) = repository();
    assert!(
        fork_point(
            dir.path(),
            "refs/codeskimr/work/2/none",
            "refs/remotes/origin/main"
        )
        .is_none()
    );
    assert!(
        fork_point(
            dir.path(),
            "refs/codeskimr/work/1/agent/a",
            "refs/remotes/origin/none"
        )
        .is_none()
    );
}

#[test]
fn histories_that_do_not_meet_give_the_tip_of_the_project_branch() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "project"],
    );
    let project = git(dir.path(), &["rev-parse", "HEAD"]);
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    // A second root commit: what a shallow clone shows when the fork lies beyond its depth.
    git(dir.path(), &["checkout", "-q", "--orphan", "agent/a"]);
    git(dir.path(), &["commit", "-q", "--allow-empty", "-m", "work"]);
    git(
        dir.path(),
        &["update-ref", "refs/codeskimr/work/1/agent/a", "HEAD"],
    );
    let found = fork_point(
        dir.path(),
        "refs/codeskimr/work/1/agent/a",
        "refs/remotes/origin/main",
    );
    assert_eq!(found.map(|hash| hash.as_str().to_owned()), Some(project));
}
