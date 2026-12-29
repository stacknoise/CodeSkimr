//! The fetch of a commit that a shallow clone lacks (ADR 0305).
#![allow(missing_docs)]

mod common;

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::ports::SourceProvider;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{BranchName, GitUrl, ProjectSource};
use codeskimr_source::{BaseFetchLimits, GitCache, SourceFetcher, resolve_base_commit};
use common::{TestResult, TestStore, git, origin_with, write};

const WIDE: BaseFetchLimits = BaseFetchLimits {
    seconds: 60,
    bytes: 1 << 30,
};

/// A remote with a tag on an old commit and a newer commit on `main`, and a shallow clone of it
/// that holds the newer commit only.
struct World {
    remote: tempfile::TempDir,
    cache: GitCache,
    _cache_dir: tempfile::TempDir,
    url: GitUrl,
    branch: BranchName,
}

fn world() -> TestResult<World> {
    let remote = tempfile::tempdir()?;
    let url = origin_with(remote.path(), &[("a.txt", "one")])?;
    git(remote.path(), &["tag", "-a", "-m", "release", "v1"])?;
    git(remote.path(), &["branch", "old"])?;
    write(remote.path(), "a.txt", "two")?;
    git(remote.path(), &["commit", "-q", "-am", "two"])?;
    let cache_dir = tempfile::tempdir()?;
    let cache = GitCache::new(cache_dir.path().to_path_buf());
    let branch = BranchName::new("main")?;
    let source = ProjectSource::Git {
        url: url.clone(),
        branch: branch.clone(),
        credential: None,
    };
    SourceFetcher::new(cache.clone(), Arc::new(TestStore::default()))
        .fetch(&source, &CancelToken::new())?;
    Ok(World {
        remote,
        cache,
        _cache_dir: cache_dir,
        url,
        branch,
    })
}

impl World {
    fn clone_dir(&self) -> std::path::PathBuf {
        self.cache.checkout_dir(&self.url, &self.branch)
    }

    fn fetch(&self, kind: BaseKind, name: &str, limits: BaseFetchLimits) -> Result<(), ErrorCode> {
        let request = BaseRequest::parse(kind, name).map_err(|error| error.code())?;
        self.cache
            .fetch_base(
                (&self.url, &self.branch),
                &request,
                (None, &CancelToken::new()),
                limits,
            )
            .map_err(|error| error.code())
    }

    fn resolves(&self, kind: BaseKind, name: &str) -> bool {
        BaseRequest::parse(kind, name)
            .is_ok_and(|request| resolve_base_commit(&self.clone_dir(), &request).is_ok())
    }

    fn head(&self) -> TestResult<String> {
        git_output(&self.clone_dir(), &["rev-parse", "HEAD"])
    }
}

fn git_output(dir: &Path, args: &[&str]) -> TestResult<String> {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()?;
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

#[test]
fn a_tag_that_the_shallow_clone_lacks_is_fetched_into_its_own_namespace() -> TestResult {
    let world = world()?;
    assert!(!world.resolves(BaseKind::Tag, "v1"));
    let head = world.head()?;
    world.fetch(BaseKind::Tag, "v1", WIDE).unwrap();
    assert!(world.resolves(BaseKind::Tag, "v1"));
    assert_eq!(world.head()?, head, "HEAD must not move");
    let refs = git_output(&world.clone_dir(), &["for-each-ref", "--format=%(refname)"])?;
    assert!(refs.contains("refs/codeskimr/base/tags/v1"), "{refs}");
    assert!(
        !refs.contains("refs/tags/v1\n"),
        "no tag over a tag: {refs}"
    );
    Ok(())
}

#[test]
fn a_branch_is_fetched_too() -> TestResult {
    let world = world()?;
    assert!(!world.resolves(BaseKind::Branch, "old"));
    world.fetch(BaseKind::Branch, "old", WIDE).unwrap();
    assert!(world.resolves(BaseKind::Branch, "old"));
    Ok(())
}

#[test]
fn a_full_hash_is_fetched_and_found_by_its_start() -> TestResult {
    let world = world()?;
    let old = git_output(world.remote.path(), &["rev-parse", "v1^{commit}"])?;
    assert!(!world.resolves(BaseKind::Commit, &old[..10]));
    world.fetch(BaseKind::Commit, &old, WIDE).unwrap();
    assert!(world.resolves(BaseKind::Commit, &old[..10]));
    Ok(())
}

#[test]
fn a_name_that_the_remote_lacks_is_not_found_and_changes_nothing() -> TestResult {
    let world = world()?;
    let before = state_of(&world.clone_dir())?;
    assert_eq!(
        world.fetch(BaseKind::Tag, "nope", WIDE),
        Err(ErrorCode::BaseNotFound)
    );
    assert_eq!(state_of(&world.clone_dir())?, before);
    Ok(())
}

/// The references and the files of the packs of a clone.
fn state_of(clone: &Path) -> TestResult<String> {
    let refs = git_output(clone, &["for-each-ref"])?;
    let mut packs: Vec<String> = std::fs::read_dir(clone.join(".git/objects/pack"))?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    packs.sort();
    Ok(format!("{refs}\n{packs:?}"))
}

#[test]
fn the_start_of_a_hash_is_not_found() -> TestResult {
    let world = world()?;
    assert_eq!(
        world.fetch(BaseKind::Commit, "abc1234", WIDE),
        Err(ErrorCode::BaseNotFound)
    );
    Ok(())
}

#[test]
fn a_byte_limit_and_a_time_limit_stop_the_fetch_and_leave_nothing_behind() -> TestResult {
    let world = world()?;
    let before = state_of(&world.clone_dir())?;
    let bytes = BaseFetchLimits {
        seconds: 60,
        bytes: 0,
    };
    assert_eq!(
        world.fetch(BaseKind::Tag, "v1", bytes),
        Err(ErrorCode::BaseFetchOverLimit)
    );
    assert_eq!(
        state_of(&world.clone_dir())?,
        before,
        "no reference, no pack"
    );
    assert!(
        !world.resolves(BaseKind::Tag, "v1"),
        "a second try must fetch again"
    );
    let seconds = BaseFetchLimits {
        seconds: 0,
        bytes: 1 << 30,
    };
    std::thread::sleep(std::time::Duration::from_millis(5));
    assert_eq!(
        world.fetch(BaseKind::Branch, "old", seconds),
        Err(ErrorCode::BaseFetchOverLimit)
    );
    assert_eq!(state_of(&world.clone_dir())?, before);
    Ok(())
}

#[test]
fn a_cancel_ends_the_fetch() -> TestResult {
    let world = world()?;
    let cancel = CancelToken::new();
    cancel.cancel();
    let request = BaseRequest::parse(BaseKind::Tag, "v1").unwrap();
    let result =
        world
            .cache
            .fetch_base((&world.url, &world.branch), &request, (None, &cancel), WIDE);
    assert!(result.is_err());
    assert!(
        !world.resolves(BaseKind::Tag, "v1"),
        "a cancel leaves nothing behind"
    );
    Ok(())
}

#[test]
fn a_clone_that_does_not_exist_is_not_created() -> TestResult {
    let world = world()?;
    let other = BranchName::new("other")?;
    let request = BaseRequest::parse(BaseKind::Tag, "v1").unwrap();
    let result = world.cache.fetch_base(
        (&world.url, &other),
        &request,
        (None, &CancelToken::new()),
        WIDE,
    );
    assert_eq!(result.unwrap_err().code(), ErrorCode::BaseWorkFailed);
    assert!(!world.cache.checkout_dir(&world.url, &other).exists());
    Ok(())
}

#[test]
fn a_failed_fetch_leaves_the_shallow_file_and_the_next_normal_fetch_works() -> TestResult {
    let world = world()?;
    let shallow = world.clone_dir().join(".git/shallow");
    let before = std::fs::read_to_string(&shallow)?;
    let tiny = BaseFetchLimits {
        seconds: 60,
        bytes: 0,
    };
    assert!(world.fetch(BaseKind::Tag, "v1", tiny).is_err());
    assert_eq!(std::fs::read_to_string(&shallow)?, before);
    write(world.remote.path(), "a.txt", "three")?;
    git(world.remote.path(), &["commit", "-q", "-am", "three"])?;
    let source = ProjectSource::Git {
        url: world.url.clone(),
        branch: world.branch.clone(),
        credential: None,
    };
    let fetched = SourceFetcher::new(world.cache.clone(), Arc::new(TestStore::default()))
        .fetch(&source, &CancelToken::new())?;
    let remote_head = git_output(world.remote.path(), &["rev-parse", "HEAD"])?;
    assert_eq!(
        fetched.commit.map(|hash| hash.to_string()),
        Some(remote_head)
    );
    Ok(())
}

#[test]
fn a_branch_below_the_name_of_another_is_refused_and_the_first_stays() -> TestResult {
    let world = world()?;
    git(world.remote.path(), &["branch", "topic"])?;
    world.fetch(BaseKind::Branch, "topic", WIDE).unwrap();
    // A name that would have to be a folder where the reference of the first one is a file.
    assert!(world.fetch(BaseKind::Branch, "topic/inner", WIDE).is_err());
    assert!(world.resolves(BaseKind::Branch, "topic"));
    Ok(())
}
