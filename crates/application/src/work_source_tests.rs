//! Tests of one poll of a source of work (ADR 0315; tests only).

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    BranchPattern, CommitHash, ProjectId, Timestamp, WorkId, WorkKind, WorkName, WorkPhase,
};

use super::{PollPorts, WorkSource};
use crate::cancel::CancelToken;
use crate::config::{Config, Work as WorkConfig};
use crate::error::CodedError;
use crate::ports::{
    FetchLimits, FetchTarget, ForkPoint, ListLimits, RemoteTip, WorkRemote, WorkStore,
};
use crate::work_doubles::{FakeStore, state_at};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROJECT: ProjectId = ProjectId::new(1);
const NOW: Timestamp = Timestamp(1);

#[derive(Default)]
struct FakeRemote {
    tips: Mutex<Vec<(String, String)>>,
    fail: Mutex<Option<ErrorCode>>,
    lists: AtomicUsize,
    fetches: AtomicUsize,
    fetch_fails_for: Mutex<Option<String>>,
    forgotten: Mutex<Vec<WorkId>>,
}

impl FakeRemote {
    fn serving(tips: &[(&str, &str)]) -> Self {
        let own = tips
            .iter()
            .map(|(name, commit)| ((*name).to_owned(), (*commit).to_owned()))
            .collect();
        Self {
            tips: Mutex::new(own),
            ..Self::default()
        }
    }

    fn calls(&self) -> usize {
        self.lists.load(Ordering::SeqCst) + self.fetches.load(Ordering::SeqCst)
    }
}

impl WorkRemote for FakeRemote {
    fn list_tips(
        &self,
        _project: ProjectId,
        _pattern: &BranchPattern,
        _limits: ListLimits,
        _cancel: &CancelToken,
    ) -> Result<Vec<RemoteTip>, CodedError> {
        self.lists.fetch_add(1, Ordering::SeqCst);
        if let Some(code) = self.fail.lock().ok().and_then(|code| *code) {
            return Err(CodedError::new(code));
        }
        let tips = self
            .tips
            .lock()
            .map(|tips| tips.clone())
            .unwrap_or_default();
        Ok(tips
            .into_iter()
            .filter_map(|(name, commit)| {
                Some(RemoteTip {
                    name: WorkName::new(name).ok()?,
                    commit,
                })
            })
            .collect())
    }

    fn fork_point(
        &self,
        _project: ProjectId,
        _work: WorkId,
        _name: &WorkName,
        _cancel: &CancelToken,
    ) -> Result<Option<ForkPoint>, CodedError> {
        Ok(None)
    }

    fn forget_work(
        &self,
        _project: ProjectId,
        work: WorkId,
        _cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        if let Ok(mut forgotten) = self.forgotten.lock() {
            forgotten.push(work);
        }
        Ok(())
    }

    fn fetch_tip(
        &self,
        _project: ProjectId,
        target: FetchTarget<'_>,
        _limits: FetchLimits,
        _cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        self.fetches.fetch_add(1, Ordering::SeqCst);
        let failing = self
            .fetch_fails_for
            .lock()
            .ok()
            .and_then(|name| name.clone());
        if failing.as_deref() == Some(target.name.as_str()) {
            return Err(CodedError::new(ErrorCode::WorkFetchOverLimit));
        }
        Ok(())
    }
}

fn config(enabled: bool) -> Result<WorkConfig, Box<dyn std::error::Error>> {
    let mut work = Config::defaults()?.work;
    work.enabled = enabled;
    Ok(work)
}

fn pattern() -> Result<BranchPattern, Box<dyn std::error::Error>> {
    Ok(BranchPattern::new("agent/*")?)
}

fn poll(
    source: &mut WorkSource,
    (remote, store): (&FakeRemote, &FakeStore),
    config: &WorkConfig,
) -> Result<Option<super::PollReport>, Box<dyn std::error::Error>> {
    let ports = PollPorts { remote, store };
    let cancel = CancelToken::new();
    Ok(source.poll(ports, (config, &pattern()?), (PROJECT, NOW, &cancel))?)
}

#[test]
fn with_the_area_off_nothing_is_asked_and_nothing_is_written() -> TestResult {
    let (remote, store) = (
        FakeRemote::serving(&[("agent/a", "c1")]),
        FakeStore::default(),
    );
    let config = config(false)?;
    let mut source = WorkSource::new(&config);
    assert_eq!(poll(&mut source, (&remote, &store), &config)?, None);
    assert_eq!(remote.calls(), 0);
    assert_eq!(store.writes.load(Ordering::SeqCst), 0);
    Ok(())
}

#[test]
fn a_new_tip_is_followed_and_fetched_once_and_again_only_when_it_moves() -> TestResult {
    let (remote, store) = (
        FakeRemote::serving(&[("agent/a", "c1")]),
        FakeStore::default(),
    );
    let config = config(true)?;
    let mut source = WorkSource::new(&config);
    let first = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!((first.followed, first.fetched), (1, 1));
    let second = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!((second.followed, second.fetched), (1, 0));
    *remote.tips.lock().map_err(|_| "lock")? = vec![("agent/a".to_owned(), "c2".to_owned())];
    let third = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(third.fetched, 1);
    assert_eq!(remote.fetches.load(Ordering::SeqCst), 2);
    Ok(())
}

#[test]
fn no_more_branches_than_the_limit_are_followed() -> TestResult {
    let remote = FakeRemote::serving(&[("agent/a", "1"), ("agent/b", "2"), ("agent/c", "3")]);
    let store = FakeStore::default();
    let mut config = config(true)?;
    config.max_branches = 2;
    let mut source = WorkSource::new(&config);
    let report = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(report.followed, 2);
    assert_eq!(store.works.lock().map_err(|_| "lock")?.len(), 2);
    Ok(())
}

#[test]
fn a_failure_lengthens_the_wait_and_a_refused_login_stops_the_source() -> TestResult {
    let (remote, store) = (FakeRemote::serving(&[]), FakeStore::default());
    let config = config(true)?;
    let mut source = WorkSource::new(&config);
    let interval = source.delay();
    *remote.fail.lock().map_err(|_| "lock")? = Some(ErrorCode::GitFetchFailed);
    assert!(poll(&mut source, (&remote, &store), &config).is_err());
    assert!(source.delay() > interval);
    *remote.fail.lock().map_err(|_| "lock")? = Some(ErrorCode::GitAuthRequired);
    assert!(poll(&mut source, (&remote, &store), &config).is_err());
    assert!(source.is_stopped());
    let asked = remote.calls();
    assert_eq!(poll(&mut source, (&remote, &store), &config)?, None);
    assert_eq!(remote.calls(), asked, "a stopped source asks nothing");
    Ok(())
}

#[test]
fn a_branch_over_the_limits_does_not_hold_back_the_others() -> TestResult {
    let remote = FakeRemote::serving(&[("agent/a", "1"), ("agent/b", "2")]);
    *remote.fetch_fails_for.lock().map_err(|_| "lock")? = Some("agent/a".to_owned());
    let store = FakeStore::default();
    let config = config(true)?;
    let mut source = WorkSource::new(&config);
    let interval = source.delay();
    let report = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!((report.fetched, report.skipped), (1, 1));
    assert_eq!(
        source.delay(),
        interval,
        "a branch of its own does not lengthen the wait"
    );
    let again = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!((again.fetched, again.skipped), (0, 0));
    assert_eq!(
        remote.fetches.load(Ordering::SeqCst),
        2,
        "a refused tip is not fetched again until it moves"
    );
    *remote.tips.lock().map_err(|_| "lock")? = vec![
        ("agent/a".to_owned(), "9".to_owned()),
        ("agent/b".to_owned(), "2".to_owned()),
    ];
    let moved = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(moved.skipped, 1, "a moved tip is tried again");
    assert_eq!(remote.fetches.load(Ordering::SeqCst), 3);
    Ok(())
}

#[test]
fn ended_works_take_no_place_and_followed_ones_come_first() -> TestResult {
    let remote = FakeRemote::serving(&[("agent/a", "1"), ("agent/b", "2"), ("agent/c", "3")]);
    let store = FakeStore::default();
    let mut config = config(true)?;
    config.max_branches = 1;
    let mut source = WorkSource::new(&config);
    let first = WorkName::new("agent/b")?;
    store.follow_work(PROJECT, WorkKind::Branch, &first, NOW)?;
    poll(&mut source, (&remote, &store), &config)?;
    let names: Vec<String> = store
        .works
        .lock()
        .map_err(|_| "lock")?
        .iter()
        .map(|work| work.name.to_string())
        .collect();
    assert_eq!(names, ["agent/b"], "the followed branch keeps its place");
    Ok(())
}

type Fixture = (FakeRemote, FakeStore, WorkConfig, WorkSource);

fn one_branch_fixture() -> Result<Fixture, Box<dyn std::error::Error>> {
    let config = config(true)?;
    let source = WorkSource::new(&config);
    Ok((
        FakeRemote::serving(&[("agent/a", "1")]),
        FakeStore::default(),
        config,
        source,
    ))
}

#[test]
fn a_cancelled_poll_does_not_count_as_a_success() -> TestResult {
    let (remote, store, config, mut source) = one_branch_fixture()?;
    let cancel = CancelToken::new();
    cancel.cancel();
    let ports = PollPorts {
        remote: &remote,
        store: &store,
    };
    let report = source.poll(ports, (&config, &pattern()?), (PROJECT, NOW, &cancel))?;
    assert_eq!(report.map(|report| report.cancelled), Some(true));
    Ok(())
}

/// Sets the phase and the tip a work ended on, for the work at `index`.
fn end_work(
    store: &FakeStore,
    (index, phase): (usize, WorkPhase),
    end_commit: Option<&str>,
) -> TestResult {
    let mut works = store.works.lock().map_err(|_| "lock")?;
    let work = works.get_mut(index).ok_or("no such work")?;
    work.phase = phase;
    work.end_commit = end_commit.map(CommitHash::new).transpose()?;
    Ok(())
}

/// The remote serves `agent/a` at the tip "1"; the store holds its work, ended as given.
fn ended_fixture(
    phase: WorkPhase,
    ended_on: Option<&str>,
) -> Result<Fixture, Box<dyn std::error::Error>> {
    let (remote, store, config, source) = one_branch_fixture()?;
    let name = WorkName::new("agent/a")?;
    store.follow_work(PROJECT, WorkKind::Branch, &name, NOW)?;
    end_work(&store, (0, phase), ended_on)?;
    Ok((remote, store, config, source))
}

/// The works the store holds, as (name, phase) pairs.
fn kept(store: &FakeStore) -> Result<Vec<(String, WorkPhase)>, Box<dyn std::error::Error>> {
    let works = store.works.lock().map_err(|_| "lock")?;
    Ok(works
        .iter()
        .map(|work| (work.name.to_string(), work.phase))
        .collect())
}

#[test]
fn a_dropped_work_is_not_fetched_again_and_keeps_its_name() -> TestResult {
    let (remote, store, config, mut source) = ended_fixture(WorkPhase::Dropped, Some("1"))?;
    let report = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!((report.followed, report.fetched), (0, 0));
    assert_eq!(remote.fetches.load(Ordering::SeqCst), 0);
    assert_eq!(
        kept(&store)?.len(),
        1,
        "a dropped name never starts a new work"
    );
    Ok(())
}

#[test]
fn a_done_work_whose_branch_comes_back_with_the_tip_it_ended_on_is_the_same_history() -> TestResult
{
    let (remote, store, config, mut source) = ended_fixture(WorkPhase::Done, Some("1"))?;
    let report = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(report.fetched, 0);
    assert_eq!(remote.fetches.load(Ordering::SeqCst), 0);
    assert_eq!(kept(&store)?, [("agent/a".to_owned(), WorkPhase::Done)]);
    Ok(())
}

#[test]
fn a_done_work_whose_branch_comes_back_with_another_tip_is_a_new_work() -> TestResult {
    for ended_on in [Some("9"), None] {
        let (remote, store, config, mut source) = ended_fixture(WorkPhase::Done, ended_on)?;
        let report = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
        assert_eq!(report.fetched, 1, "ended on {ended_on:?}");
        assert_eq!(
            kept(&store)?,
            [
                ("agent/a".to_owned(), WorkPhase::Done),
                ("agent/a".to_owned(), WorkPhase::Work)
            ]
        );
        let again = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
        assert_eq!(
            again.fetched, 0,
            "the tip is fetched once, and no third work starts"
        );
        assert_eq!(kept(&store)?.len(), 2);
    }
    Ok(())
}

#[test]
fn a_done_work_on_its_end_tip_does_not_take_a_place_of_the_poll() -> TestResult {
    let remote = FakeRemote::serving(&[("agent/a", "1"), ("agent/b", "2")]);
    let store = FakeStore::default();
    let mut config = config(true)?;
    config.max_branches = 1;
    let mut source = WorkSource::new(&config);
    store.follow_work(PROJECT, WorkKind::Branch, &WorkName::new("agent/a")?, NOW)?;
    end_work(&store, (0, WorkPhase::Done), Some("1"))?;
    let report = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!((report.followed, report.fetched), (1, 1));
    let names: Vec<String> = kept(&store)?.into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        ["agent/a", "agent/b"],
        "the free place went to the other branch"
    );
    Ok(())
}

#[test]
fn a_name_finds_the_running_work_and_otherwise_the_newest() -> TestResult {
    let store = FakeStore::default();
    let name = WorkName::new("agent/a")?;
    let first = store.follow_work(PROJECT, WorkKind::Branch, &name, NOW)?;
    end_work(&store, (0, WorkPhase::Done), None)?;
    let second = store.renew_work(PROJECT, WorkKind::Branch, &name, NOW)?;
    assert_ne!(first.id, second.id);
    let found = store.follow_work(PROJECT, WorkKind::Branch, &name, NOW)?;
    assert_eq!(found.id, second.id, "the running work wins");
    end_work(&store, (1, WorkPhase::Dropped), None)?;
    let found = store.follow_work(PROJECT, WorkKind::Branch, &name, NOW)?;
    assert_eq!(found.id, second.id, "no running work: the newest one");
    let again = store.renew_work(PROJECT, WorkKind::Branch, &name, NOW)?;
    assert_eq!(again.id, second.id, "a dropped work is not renewed");
    Ok(())
}

#[test]
fn ending_a_work_keeps_the_tip_it_ended_on() -> TestResult {
    let remote = FakeRemote::serving(&[("agent/a", "1"), ("agent/b", "2")]);
    let (store, config, mut source) = started(&remote)?;
    serve(&remote, &[("agent/b", "2")])?;
    poll(&mut source, (&remote, &store), &config)?;
    poll(&mut source, (&remote, &store), &config)?;
    let works = store.works.lock().map_err(|_| "lock")?;
    let ended = works.iter().find(|work| work.name.as_str() == "agent/a");
    assert_eq!(
        ended.and_then(|work| work.end_commit.as_ref().map(CommitHash::as_str)),
        Some("1")
    );
    Ok(())
}

#[test]
fn after_a_restart_the_newest_state_that_is_not_the_fork_state_is_the_tip_it_ended_on() -> TestResult
{
    let remote = FakeRemote::serving(&[("agent/a", "1")]);
    let (store, config, _) = started(&remote)?;
    store.works.lock().map_err(|_| "lock")?[0].fork_commit = Some(CommitHash::new("f0")?);
    store.states.lock().map_err(|_| "lock")?.extend([
        state_at(3, "f0")?,
        state_at(2, "aa")?,
        state_at(1, "bb")?,
    ]);
    let mut restarted = WorkSource::new(&config);
    serve(&remote, &[("agent/b", "2")])?;
    poll(&mut restarted, (&remote, &store), &config)?;
    poll(&mut restarted, (&remote, &store), &config)?;
    let works = store.works.lock().map_err(|_| "lock")?;
    let tip = works[0].end_commit.as_ref().map(CommitHash::as_str);
    assert_eq!(tip, Some("aa"));
    Ok(())
}

fn serve(remote: &FakeRemote, tips: &[(&str, &str)]) -> TestResult {
    let own = tips
        .iter()
        .map(|(name, commit)| ((*name).to_owned(), (*commit).to_owned()))
        .collect();
    *remote.tips.lock().map_err(|_| "lock")? = own;
    Ok(())
}

/// A store, a config and a source that have polled the remote once.
fn started(
    remote: &FakeRemote,
) -> Result<(FakeStore, WorkConfig, WorkSource), Box<dyn std::error::Error>> {
    let store = FakeStore::default();
    let config = config(true)?;
    let mut source = WorkSource::new(&config);
    poll(&mut source, (remote, &store), &config)?;
    Ok((store, config, source))
}

fn phase_of(
    store: &FakeStore,
    name: &str,
) -> Result<Option<WorkPhase>, Box<dyn std::error::Error>> {
    let works = store.works.lock().map_err(|_| "lock")?;
    Ok(works
        .iter()
        .find(|work| work.name.as_str() == name)
        .map(|work| work.phase))
}

#[test]
fn a_branch_gone_from_the_remote_ends_its_work_after_two_polls_in_a_row() -> TestResult {
    let remote = FakeRemote::serving(&[("agent/a", "1"), ("agent/b", "2")]);
    let (store, config, mut source) = started(&remote)?;
    serve(&remote, &[("agent/b", "2")])?;
    let first = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(first.ended, 0, "one miss ends nothing");
    assert_eq!(phase_of(&store, "agent/a")?, Some(WorkPhase::Work));
    let second = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(second.ended, 1);
    assert_eq!(phase_of(&store, "agent/a")?, Some(WorkPhase::Done));
    assert_eq!(phase_of(&store, "agent/b")?, Some(WorkPhase::Work));
    let third = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(third.ended, 0, "an ended work is not ended again");
    Ok(())
}

/// A source that has seen four empty answers in a row after it listed one branch.
fn after_four_empty_answers()
-> Result<(FakeRemote, FakeStore, WorkConfig, WorkSource), Box<dyn std::error::Error>> {
    let remote = FakeRemote::serving(&[("agent/a", "1")]);
    let (store, config, mut source) = started(&remote)?;
    serve(&remote, &[])?;
    for _ in 0..4 {
        let report = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
        assert_eq!(report.ended, 0, "an empty answer may be a fault");
    }
    assert_eq!(phase_of(&store, "agent/a")?, Some(WorkPhase::Work));
    Ok((remote, store, config, source))
}

#[test]
fn an_empty_listing_needs_more_polls_in_a_row_before_the_works_end() -> TestResult {
    let (remote, store, config, mut source) = after_four_empty_answers()?;
    let last = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(last.ended, 1, "the fifth empty answer in a row ends it");
    assert_eq!(phase_of(&store, "agent/a")?, Some(WorkPhase::Done));
    Ok(())
}

#[test]
fn a_branch_that_comes_back_after_four_empty_answers_starts_counting_anew() -> TestResult {
    let (remote, store, config, mut source) = after_four_empty_answers()?;
    one_miss_after_the_branch_came_back(&remote, (&store, &config, &mut source))
}

/// The branch is listed again, then missing once: the misses before are forgiven.
fn one_miss_after_the_branch_came_back(
    remote: &FakeRemote,
    (store, config, source): (&FakeStore, &WorkConfig, &mut WorkSource),
) -> TestResult {
    serve(remote, &[("agent/a", "1")])?;
    poll(source, (remote, store), config)?;
    serve(remote, &[])?;
    let again = poll(source, (remote, store), config)?.unwrap_or_default();
    assert_eq!(again.ended, 0, "the misses before were forgiven");
    assert_eq!(phase_of(store, "agent/a")?, Some(WorkPhase::Work));
    Ok(())
}

#[test]
fn misses_in_empty_listings_do_not_add_to_misses_in_listings_with_other_branches() -> TestResult {
    let (remote, store, config, mut source) = after_four_empty_answers()?;
    serve(&remote, &[("agent/b", "2")])?;
    let first = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(first.ended, 0, "the four empty answers do not count here");
    assert_eq!(phase_of(&store, "agent/a")?, Some(WorkPhase::Work));
    let second = poll(&mut source, (&remote, &store), &config)?.unwrap_or_default();
    assert_eq!(
        second.ended, 1,
        "the second miss in a listing with a branch ends it"
    );
    Ok(())
}

#[test]
fn a_branch_that_comes_back_after_one_miss_stays_a_running_work() -> TestResult {
    let remote = FakeRemote::serving(&[("agent/a", "1")]);
    let (store, config, mut source) = started(&remote)?;
    serve(&remote, &[])?;
    poll(&mut source, (&remote, &store), &config)?;
    one_miss_after_the_branch_came_back(&remote, (&store, &config, &mut source))
}

#[test]
fn a_failed_listing_ends_nothing() -> TestResult {
    let remote = FakeRemote::serving(&[("agent/a", "1")]);
    let (store, config, mut source) = started(&remote)?;
    *remote.fail.lock().map_err(|_| "lock")? = Some(ErrorCode::GitFetchFailed);
    for _ in 0..3 {
        assert!(poll(&mut source, (&remote, &store), &config).is_err());
    }
    assert_eq!(phase_of(&store, "agent/a")?, Some(WorkPhase::Work));
    Ok(())
}
