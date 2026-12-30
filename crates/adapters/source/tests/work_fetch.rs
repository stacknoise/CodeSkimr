//! The fetch of the tip of a followed branch (ADR 0315).
#![allow(missing_docs)]

mod common;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{FetchLimits, FetchTarget, ListLimits, WorkRemote};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    BranchName, BranchPattern, GitUrl, ProjectId, ProjectSource, WorkId, WorkName,
};
use codeskimr_source::{BaseFetchLimits, GitCache, GitWorkRemote, SourceFetcher, WorkListLimits};
use common::{TestResult, cloned_main, git, git_output, origin_with, write};

const WIDE: BaseFetchLimits = BaseFetchLimits {
    seconds: 60,
    bytes: 1 << 30,
};
const DEPTH: u32 = 5;
const WORK: WorkId = WorkId::new(7);

struct World {
    remote: tempfile::TempDir,
    cache: GitCache,
    _cache_dir: tempfile::TempDir,
    url: GitUrl,
    branch: BranchName,
}

/// A remote with `main` and a branch `claude/example` that is one commit ahead, and a clone of `main`.
fn world() -> TestResult<World> {
    let remote = tempfile::tempdir()?;
    let url = origin_with(remote.path(), &[("a.txt", "one")])?;
    git(remote.path(), &["checkout", "-q", "-b", "claude/example"])?;
    write(remote.path(), "a.txt", "two")?;
    git(remote.path(), &["commit", "-q", "-am", "two"])?;
    git(remote.path(), &["checkout", "-q", "main"])?;
    let (cache, cache_dir, branch) = cloned_main(&url)?;
    Ok(World {
        remote,
        cache,
        _cache_dir: cache_dir,
        url,
        branch,
    })
}

impl World {
    fn fetcher(&self) -> SourceFetcher<common::TestStore> {
        SourceFetcher::new(
            self.cache.clone(),
            std::sync::Arc::new(common::TestStore::default()),
        )
    }

    fn fetch(&self, name: &str, limits: BaseFetchLimits) -> Result<(), ErrorCode> {
        self.cache
            .fetch_work_tip(
                (&self.url, &self.branch),
                (WORK, name, DEPTH),
                (None, &CancelToken::new()),
                limits,
            )
            .map_err(|error| error.code())
    }

    fn clone_dir(&self) -> std::path::PathBuf {
        self.cache.checkout_dir(&self.url, &self.branch)
    }
}

#[test]
fn the_tip_lands_in_the_namespace_of_its_work_and_head_does_not_move() -> TestResult {
    let world = world()?;
    let head = git_output(&world.clone_dir(), &["rev-parse", "HEAD"])?;
    world.fetch("claude/example", WIDE).unwrap();
    assert_eq!(
        git_output(&world.clone_dir(), &["rev-parse", "HEAD"])?,
        head
    );
    let refs = git_output(&world.clone_dir(), &["for-each-ref", "--format=%(refname)"])?;
    assert!(
        refs.contains("refs/codeskimr/work/7/claude/example"),
        "{refs}"
    );
    assert!(!refs.contains("refs/heads/claude"), "{refs}");
    Ok(())
}

#[test]
fn a_branch_that_the_remote_lacks_is_wrk_302_and_a_hostile_name_too() -> TestResult {
    let world = world()?;
    for name in ["gone", "a:b", "*", "-f"] {
        assert_eq!(
            world.fetch(name, WIDE),
            Err(ErrorCode::WorkBranchNotOnRemote),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn a_limit_is_wrk_301_and_nothing_is_kept() -> TestResult {
    let world = world()?;
    let tight = BaseFetchLimits {
        seconds: 60,
        bytes: 0,
    };
    assert_eq!(
        world.fetch("claude/example", tight),
        Err(ErrorCode::WorkFetchOverLimit)
    );
    let refs = git_output(&world.clone_dir(), &["for-each-ref", "--format=%(refname)"])?;
    assert!(!refs.contains("codeskimr/work"), "{refs}");
    Ok(())
}

impl World {
    fn list(
        &self,
        text: &str,
        limits: WorkListLimits,
    ) -> TestResult<Result<Vec<(String, String)>, ErrorCode>> {
        let pattern = BranchPattern::new(text)?;
        Ok(self
            .cache
            .list_work_tips(
                (&self.url, &self.branch),
                &pattern,
                (None, &CancelToken::new()),
                limits,
            )
            .map(|tips| tips.into_iter().map(|t| (t.name, t.commit)).collect())
            .map_err(|error| error.code()))
    }
}

const LIST: WorkListLimits = WorkListLimits {
    max_refs: 100,
    max_bytes: 1 << 20,
    seconds: 60,
};

#[test]
fn only_branches_that_match_the_pattern_are_listed_and_nothing_is_written() -> TestResult {
    let world = world()?;
    git(world.remote.path(), &["branch", "claude/second"])?;
    git(world.remote.path(), &["branch", "other"])?;
    let before = git_output(&world.clone_dir(), &["for-each-ref"])?;
    let tips = world.list("claude/*", LIST)?.unwrap();
    let names: Vec<_> = tips.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["claude/example", "claude/second"]);
    let expected = git_output(world.remote.path(), &["rev-parse", "claude/example"])?;
    assert_eq!(tips[0].1, expected);
    assert_eq!(git_output(&world.clone_dir(), &["for-each-ref"])?, before);
    Ok(())
}

#[test]
fn more_branches_or_bytes_than_the_limits_allow_fail_the_listing() -> TestResult {
    let world = world()?;
    let few = WorkListLimits {
        max_refs: 1,
        ..LIST
    };
    assert_eq!(world.list("*", few)?, Err(ErrorCode::WorkFetchOverLimit));
    let small = WorkListLimits {
        max_bytes: 10,
        ..LIST
    };
    assert_eq!(world.list("*", small)?, Err(ErrorCode::WorkFetchOverLimit));
    Ok(())
}

const LISTING: ListLimits = ListLimits {
    max_refs: 100,
    max_bytes: 1 << 20,
    seconds: 60,
};

#[test]
fn the_port_lists_and_fetches_through_the_source_of_the_project() -> TestResult {
    let world = world()?;
    let fetcher = world.fetcher();
    let source = ProjectSource::Git {
        url: world.url.clone(),
        branch: world.branch.clone(),
        credential: None,
    };
    let remote = GitWorkRemote::new(&fetcher, &source);
    let (project, cancel) = (ProjectId::new(1), CancelToken::new());
    let tips = remote.list_tips(project, &BranchPattern::new("claude/*")?, LISTING, &cancel)?;
    assert_eq!(
        tips.iter().map(|tip| tip.name.as_str()).collect::<Vec<_>>(),
        ["claude/example"]
    );
    let name = WorkName::new("claude/example")?;
    let target = FetchTarget {
        work: WORK,
        name: &name,
    };
    let limits = FetchLimits {
        depth: DEPTH,
        max_bytes: 1 << 30,
        seconds: 60,
    };
    remote.fetch_tip(project, target, limits, &cancel)?;
    let refs = git_output(&world.clone_dir(), &["for-each-ref", "--format=%(refname)"])?;
    assert!(
        refs.contains("refs/codeskimr/work/7/claude/example"),
        "{refs}"
    );
    Ok(())
}

#[test]
fn a_folder_project_has_no_remote() -> TestResult {
    let world = world()?;
    let fetcher = world.fetcher();
    let source = ProjectSource::Folder(common::folder(world.remote.path())?);
    let remote = GitWorkRemote::new(&fetcher, &source);
    let listed = remote.list_tips(
        ProjectId::new(1),
        &BranchPattern::new("*")?,
        LISTING,
        &CancelToken::new(),
    );
    assert_eq!(
        listed.map_err(|error| error.code()),
        Err(ErrorCode::WorkBranchNotOnRemote)
    );
    Ok(())
}
