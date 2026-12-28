//! Tests of the lookup of a base name in a clone (ADR 0305; tests only).

use std::fs;
use std::path::Path;

use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_codes::{Coded, ErrorCode};

use crate::base_resolve::resolve_base_commit;
use crate::refs::of_folder;
use crate::testing_git::git;

fn commit(dir: &Path, text: &str) {
    fs::write(dir.join("a.txt"), text).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", text]);
}

fn resolve(dir: &Path, kind: BaseKind, name: &str) -> Result<String, ErrorCode> {
    let request = BaseRequest::parse(kind, name).unwrap();
    resolve_base_commit(dir, &request)
        .map(|hash| hash.as_str().to_owned())
        .map_err(|error| error.code())
}

fn repository() -> (tempfile::TempDir, String, String) {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    commit(dir.path(), "one");
    let first = of_folder(dir.path()).unwrap().0.as_str().to_owned();
    git(dir.path(), &["tag", "-a", "-m", "release", "v1"]);
    git(dir.path(), &["branch", "side/work"]);
    commit(dir.path(), "two");
    let second = of_folder(dir.path()).unwrap().0.as_str().to_owned();
    (dir, first, second)
}

#[test]
fn a_tag_a_branch_and_a_hash_find_their_commit() {
    let (dir, first, second) = repository();
    let path = dir.path();
    assert_eq!(resolve(path, BaseKind::Tag, "v1"), Ok(first.clone()));
    assert_eq!(
        resolve(path, BaseKind::Branch, "side/work"),
        Ok(first.clone())
    );
    assert_eq!(resolve(path, BaseKind::Branch, "main"), Ok(second));
    assert_eq!(
        resolve(path, BaseKind::Commit, &first[..10]),
        Ok(first.clone())
    );
    assert_eq!(resolve(path, BaseKind::Commit, &first), Ok(first));
}

#[test]
fn a_name_that_fits_nothing_is_not_found() {
    let (dir, ..) = repository();
    let path = dir.path();
    assert_eq!(
        resolve(path, BaseKind::Tag, "v2"),
        Err(ErrorCode::BaseNotFound)
    );
    assert_eq!(
        resolve(path, BaseKind::Tag, "main"),
        Err(ErrorCode::BaseNotFound)
    );
    assert_eq!(
        resolve(path, BaseKind::Branch, "v1"),
        Err(ErrorCode::BaseNotFound)
    );
    assert_eq!(
        resolve(path, BaseKind::Commit, "deadbeef"),
        Err(ErrorCode::BaseNotFound)
    );
}

#[test]
fn a_folder_without_history_cannot_be_used() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        resolve(dir.path(), BaseKind::Tag, "v1"),
        Err(ErrorCode::BaseWorkFailed)
    );
}
