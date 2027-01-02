//! Tests of the timer of the work of agents (ADR 0315; tests only).

use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::WorkStore as _;
use codeskimr_application::ports::{
    FetchLimits, FetchTarget, ForkPoint, ListLimits, ProjectGroups, RemoteTip, WorkNotable,
    WorkNotables, WorkRemote, WorkScanner, WorkSignals,
};
use codeskimr_application::work_gate::PollGate;
use codeskimr_application::work_source::FetchedTip;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    BranchName, BranchPattern, CommitHash, FolderPath, GitUrl, ProjectId, ProjectName,
    ProjectSource, SnapshotId, Timestamp, WorkId, WorkKind, WorkName, WorkPhase,
};
use codeskimr_storage::SqliteStore;

use super::{Round, Slot, Slots, TimerPorts, WorkTimer, WorkWorld, costs_a_place, needs_count};
use crate::clock::SystemClock;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The fork point that the fake remote finds for every work.
const FORK_COMMIT: &str = "1111111111111111111111111111111111111111";

struct Counting(Arc<AtomicUsize>);

impl WorkRemote for Counting {
    fn list_tips(
        &self,
        _: ProjectId,
        _: &BranchPattern,
        _: ListLimits,
        _: &CancelToken,
    ) -> Result<Vec<RemoteTip>, CodedError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(Vec::new())
    }

    fn fork_point(
        &self,
        _: ProjectId,
        _: WorkId,
        _: &WorkName,
        _: &CancelToken,
    ) -> Result<Option<ForkPoint>, CodedError> {
        // The first answer is an approximation, every later one is the real fork point.
        let before = self.0.fetch_add(1, Ordering::SeqCst);
        Ok(CommitHash::new(FORK_COMMIT).ok().map(|commit| ForkPoint {
            commit,
            approximate: before == 0,
        }))
    }

    fn forget_work(&self, _: ProjectId, _: WorkId, _: &CancelToken) -> Result<(), CodedError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn fetch_tip(
        &self,
        _: ProjectId,
        _: FetchTarget<'_>,
        _: FetchLimits,
        _: &CancelToken,
    ) -> Result<(), CodedError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

/// A scanner that is never asked: the remote of these tests lists no branch.
struct NoScans;

impl WorkScanner for NoScans {
    fn scan_commit(
        &self,
        _: ProjectId,
        _: &str,
        _: &CancelToken,
    ) -> Result<SnapshotId, CodedError> {
        Err(CodedError::new(ErrorCode::BaseWorkFailed))
    }
}

/// The count of what stands out, which counts nothing.
struct NoNotables;

impl WorkNotables for NoNotables {
    fn refresh(&self, _: ProjectId, _: WorkId, _: &CancelToken) -> Result<bool, CodedError> {
        Ok(false)
    }
}

struct World {
    projects: Vec<(ProjectId, ProjectSource)>,
    clone: bool,
    asked: Arc<AtomicUsize>,
}

impl WorkWorld for World {
    fn projects(&self) -> Result<Vec<(ProjectId, ProjectSource)>, CodedError> {
        Ok(self.projects.clone())
    }

    fn has_clone(&self, _: &ProjectSource) -> bool {
        self.clone
    }

    fn remote<'a>(&'a self, _: &'a ProjectSource) -> Box<dyn WorkRemote + 'a> {
        Box::new(Counting(Arc::clone(&self.asked)))
    }
}

struct Fixture {
    world: World,
    store: SqliteStore,
    config: codeskimr_application::config::Work,
}

fn fixture(clone: bool) -> Result<Fixture, Box<dyn std::error::Error>> {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).ok_or("zero")?)?;
    let git = ProjectSource::Git {
        url: GitUrl::new("https://example.invalid/app.git")?,
        branch: BranchName::new("main")?,
        credential: None,
    };
    let group = store.add_group(ProjectName::new("app")?, git.clone(), &[])?;
    let mut config = Config::defaults()?.work;
    config.enabled = true;
    let world = World {
        projects: vec![(group.main.id, git)],
        clone,
        asked: Arc::new(AtomicUsize::new(0)),
    };
    Ok(Fixture {
        world,
        store,
        config,
    })
}

/// A round over the fixture with the machine gate `gate`.
fn round_of<'a>(fixture: &'a Fixture, pattern: &'a BranchPattern, gate: &'a PollGate) -> Round<'a> {
    Round {
        world: &fixture.world,
        store: &fixture.store,
        scanner: &NoScans,
        signals: &fixture.store,
        notables: &NoNotables,
        clock: &SystemClock,
        config: &fixture.config,
        pattern,
        gate,
    }
}

fn run_at(fixture: &Fixture, slots: &mut Slots, gate: &PollGate, now: Instant) -> TestResult {
    let pattern = BranchPattern::new("claude/*")?;
    let round = round_of(fixture, &pattern, gate);
    round.run(slots, (&fixture.world.projects, now), &CancelToken::new());
    Ok(())
}

/// One round on fresh state, at the machine limit `room`.
fn run_once(fixture: &Fixture, room: u32) -> TestResult {
    run_at(
        fixture,
        &mut Slots::default(),
        &PollGate::new(room),
        Instant::now(),
    )
}

fn asked(fixture: &Fixture) -> usize {
    fixture.world.asked.load(Ordering::SeqCst)
}

#[test]
fn a_project_without_its_clone_is_not_asked() -> TestResult {
    let fixture = fixture(false)?;
    run_once(&fixture, 2)?;
    assert_eq!(asked(&fixture), 0);
    Ok(())
}

#[test]
fn a_source_is_asked_when_it_is_due_and_not_before() -> TestResult {
    let fixture = fixture(true)?;
    let (gate, mut slots, start) = (PollGate::new(2), Slots::default(), Instant::now());
    run_at(&fixture, &mut slots, &gate, start)?;
    run_at(&fixture, &mut slots, &gate, start)?;
    assert_eq!(asked(&fixture), 1);
    let later = start + Duration::from_secs(u64::from(fixture.config.poll_seconds));
    run_at(&fixture, &mut slots, &gate, later)?;
    assert_eq!(asked(&fixture), 2);
    Ok(())
}

#[test]
fn a_machine_that_is_full_asks_nothing() -> TestResult {
    let fixture = fixture(true)?;
    run_once(&fixture, 0)?;
    assert_eq!(asked(&fixture), 0);
    Ok(())
}

#[test]
fn a_folder_project_has_nothing_to_ask() -> TestResult {
    let mut fixture = fixture(false)?;
    let folder = ProjectSource::Folder(FolderPath::new("/work/app")?);
    fixture.world.projects = vec![(fixture.world.projects[0].0, folder)];
    run_once(&fixture, 2)?;
    assert_eq!(asked(&fixture), 0);
    Ok(())
}

#[test]
fn with_the_area_off_no_timer_starts() -> TestResult {
    let mut fixture = fixture(true)?;
    fixture.config.enabled = false;
    let world: Arc<dyn WorkWorld> = Arc::new(fixture.world);
    let store = Arc::new(fixture.store);
    let ports = TimerPorts {
        store: store.clone(),
        scanner: Arc::new(NoScans),
        signals: store,
        notables: Arc::new(NoNotables),
    };
    assert!(WorkTimer::start(world, ports, fixture.config).is_none());
    Ok(())
}

/// A source that has not polled yet.
fn idle_slot(fixture: &Fixture) -> Slot {
    Slot {
        source: codeskimr_application::work_source::WorkSource::new(&fixture.config),
        due: Instant::now(),
        waiting: Vec::new(),
        tries: std::collections::HashMap::new(),
        stopped: false,
        forgotten: std::collections::HashSet::new(),
        marks_gone: std::collections::HashSet::new(),
        fork_tries: std::collections::HashMap::new(),
        notable_failed: std::collections::HashMap::new(),
    }
}

#[test]
fn a_tip_that_fails_again_and_again_is_dropped_so_it_cannot_use_up_the_scans_of_the_others()
-> TestResult {
    let mut slot = idle_slot(&fixture(true)?);
    let broken = codeskimr_application::work_source::FetchedTip {
        work: codeskimr_domain::WorkId::new(1),
        name: codeskimr_domain::WorkName::new("claude/broken")?,
        commit: "abc1234".to_owned(),
    };
    for _ in 1..crate::consts::WORK_SCAN_ATTEMPTS {
        slot.waiting = vec![broken.clone()];
        slot.give_up_on(std::slice::from_ref(&broken));
        assert_eq!(slot.waiting.len(), 1, "it is tried again");
    }
    slot.give_up_on(std::slice::from_ref(&broken));
    assert!(slot.waiting.is_empty(), "the last failure drops the tip");
    Ok(())
}

/// Runs `check` with the fixture and a round over it.
fn with_round(check: impl FnOnce(&Fixture, &Round<'_>, ProjectId) -> TestResult) -> TestResult {
    let fixture = fixture(true)?;
    let (pattern, gate) = (BranchPattern::new("claude/*")?, PollGate::new(1));
    check(
        &fixture,
        &round_of(&fixture, &pattern, &gate),
        ProjectId::new(1),
    )
}

#[test]
fn a_stopped_source_takes_up_polling_again_when_a_command_asked_and_only_then() -> TestResult {
    with_round(|fixture, round, project| {
        let (mut slot, now) = (idle_slot(fixture), Instant::now());
        let later = now + Duration::from_secs(3600);
        slot.due = later;
        fixture.store.request_resume(project)?;
        round.resume_if_asked(&mut slot, project, now);
        assert_eq!(
            slot.due, later,
            "a source that did not stop ignores the request"
        );
        slot.stopped = true;
        round.resume_if_asked(&mut slot, project, now);
        assert_eq!(slot.due, now, "a stopped source is due at once");
        assert!(
            !fixture.store.take_resume(project)?,
            "the request is used up"
        );
        Ok(())
    })
}

#[test]
fn a_new_source_forgets_the_stop_and_the_request_of_an_earlier_run() -> TestResult {
    with_round(|fixture, round, project| {
        fixture.store.set_stopped(project, true)?;
        fixture.store.request_resume(project)?;
        let slot = round.new_slot(project, Instant::now());
        assert!(!slot.stopped);
        assert!(!fixture.store.is_stopped(project)?, "the old stop is gone");
        assert!(
            !fixture.store.take_resume(project)?,
            "the old request is gone"
        );
        Ok(())
    })
}

/// Follows the branch `name` of the project in the fixture.
fn follow_branch(
    fixture: &Fixture,
    project: ProjectId,
    name: &str,
) -> Result<codeskimr_domain::Work, Box<dyn std::error::Error>> {
    let name = WorkName::new(name)?;
    Ok(fixture
        .store
        .follow_work(project, WorkKind::Branch, &name, Timestamp(1))?)
}

#[test]
fn the_refs_of_an_ended_work_are_removed_once() -> TestResult {
    let fixture = fixture(true)?;
    let project = fixture.world.projects[0].0;
    let follow = |name: &str| follow_branch(&fixture, project, name);
    let ended = follow("claude/ended")?;
    fixture
        .store
        .set_phase(project, ended.id, WorkPhase::Done, Timestamp(2))?;
    let (gate, mut slots, start) = (PollGate::new(2), Slots::default(), Instant::now());
    run_at(&fixture, &mut slots, &gate, start)?;
    assert_eq!(asked(&fixture), 2, "one listing and one removal");
    let later = start + Duration::from_secs(u64::from(fixture.config.poll_seconds));
    run_at(&fixture, &mut slots, &gate, later)?;
    assert_eq!(asked(&fixture), 3, "only the listing again");
    Ok(())
}

#[test]
fn the_marks_of_an_ended_work_go_with_its_states_and_the_others_stay() -> TestResult {
    let fixture = fixture(true)?;
    let project = fixture.world.projects[0].0;
    let follow = |name: &str| follow_branch(&fixture, project, name);
    let (ended, running) = (follow("claude/ended")?, follow("claude/running")?);
    fixture
        .store
        .set_phase(project, ended.id, WorkPhase::Done, Timestamp(2))?;
    let seen = CommitHash::new("abc123")?;
    fixture.store.set_seen_commit(project, ended.id, &seen)?;
    fixture.store.set_seen_commit(project, running.id, &seen)?;
    let (gate, mut slots) = (PollGate::new(2), Slots::default());
    run_at(&fixture, &mut slots, &gate, Instant::now())?;
    assert_eq!(fixture.store.seen_commit(project, ended.id)?, None);
    assert_eq!(fixture.store.seen_commit(project, running.id)?, Some(seen));
    Ok(())
}

#[test]
fn an_ended_work_keeps_its_marks_until_its_states_expire() -> TestResult {
    let fixture = fixture(true)?;
    let project = fixture.world.projects[0].0;
    let work = follow_branch(&fixture, project, "claude/ended")?;
    let now = codeskimr_application::ports::Clock::now(&SystemClock);
    fixture
        .store
        .set_phase(project, work.id, WorkPhase::Done, now)?;
    let seen = CommitHash::new("abc123")?;
    fixture.store.set_seen_commit(project, work.id, &seen)?;
    let (gate, mut slots) = (PollGate::new(2), Slots::default());
    run_at(&fixture, &mut slots, &gate, Instant::now())?;
    assert_eq!(fixture.store.seen_commit(project, work.id)?, Some(seen));
    Ok(())
}

/// A followed work with a tip, in the first project of the fixture.
fn followed_tip(fixture: &Fixture) -> Result<(ProjectId, FetchedTip), Box<dyn std::error::Error>> {
    let project = fixture.world.projects[0].0;
    let name = WorkName::new("claude/example")?;
    let work = fixture
        .store
        .follow_work(project, WorkKind::Branch, &name, Timestamp(1))?;
    let tip = FetchedTip {
        work: work.id,
        name,
        commit: "abc".to_owned(),
    };
    Ok((project, tip))
}

#[test]
fn a_work_is_asked_for_its_fork_point_until_it_has_the_real_one() -> TestResult {
    let fixture = fixture(true)?;
    let (project, tip) = followed_tip(&fixture)?;
    let pattern = BranchPattern::new("claude/*")?;
    let gate = PollGate::new(2);
    let round = round_of(&fixture, &pattern, &gate);
    let remote = Counting(Arc::clone(&fixture.world.asked));
    round.set_fork_points(
        &mut idle_slot(&fixture),
        std::slice::from_ref(&tip),
        (project, &remote),
        &CancelToken::new(),
    );
    let found = fixture.store.work(project, tip.work)?.fork_commit;
    assert_eq!(
        found.map(|hash| hash.as_str().to_owned()),
        Some(FORK_COMMIT.to_owned())
    );
    assert!(
        fixture.store.fork_approximate(project, tip.work)?,
        "the remote said that it is an approximation"
    );
    round.set_fork_points(
        &mut idle_slot(&fixture),
        std::slice::from_ref(&tip),
        (project, &remote),
        &CancelToken::new(),
    );
    assert_eq!(asked(&fixture), 2, "an approximation is asked for again");
    assert!(
        !fixture.store.fork_approximate(project, tip.work)?,
        "the second answer is the real fork point"
    );
    round.set_fork_points(
        &mut idle_slot(&fixture),
        &[tip],
        (project, &remote),
        &CancelToken::new(),
    );
    assert_eq!(
        asked(&fixture),
        2,
        "a work that has its real fork point is not asked again"
    );
    Ok(())
}

#[test]
fn a_replaced_fork_point_gets_all_its_attempts_to_be_read_again() -> TestResult {
    let fixture = fixture(true)?;
    let (project, tip) = followed_tip(&fixture)?;
    let pattern = BranchPattern::new("claude/*")?;
    let gate = PollGate::new(2);
    let round = round_of(&fixture, &pattern, &gate);
    let remote = Counting(Arc::clone(&fixture.world.asked));
    let mut slot = idle_slot(&fixture);
    let fork = |slot: &mut Slot| {
        round.set_fork_points(
            slot,
            std::slice::from_ref(&tip),
            (project, &remote),
            &CancelToken::new(),
        );
    };
    fork(&mut slot);
    slot.fork_tries
        .insert(tip.work, crate::consts::WORK_SCAN_ATTEMPTS);
    fork(&mut slot);
    assert!(
        !slot.fork_tries.contains_key(&tip.work),
        "the real fork point is a new state to read"
    );
    Ok(())
}

#[test]
fn a_fork_commit_that_cannot_be_scanned_is_given_up_after_a_few_tries() -> TestResult {
    let fixture = fixture(true)?;
    let (project, tip) = followed_tip(&fixture)?;
    let fork = CommitHash::new(FORK_COMMIT)?;
    fixture
        .store
        .set_fork_commit(project, tip.work, &fork, Timestamp(2))?;
    let (pattern, gate) = (BranchPattern::new("claude/*")?, PollGate::new(2));
    let round = round_of(&fixture, &pattern, &gate);
    let mut slot = idle_slot(&fixture);
    let cancel = CancelToken::new();
    for _ in 0..=crate::consts::WORK_SCAN_ATTEMPTS {
        round.read_fork_states(&mut slot, std::slice::from_ref(&tip), (project, &cancel));
    }
    assert_eq!(
        slot.fork_tries.get(&tip.work),
        Some(&crate::consts::WORK_SCAN_ATTEMPTS),
        "the scans stop at the limit"
    );
    Ok(())
}

#[test]
fn a_state_needs_its_count_until_one_was_made_or_failed_for_it() -> TestResult {
    let (old, new) = (CommitHash::new("a1")?, CommitHash::new("b2")?);
    let counted = |commit: &CommitHash| WorkNotable {
        commit: commit.clone(),
        high: 0,
        layer_breaks: 0,
        changed_again: 0,
    };
    assert!(needs_count(None, None, &new), "nothing counted yet");
    assert!(
        needs_count(Some(&counted(&old)), None, &new),
        "a newer state"
    );
    assert!(!needs_count(Some(&counted(&new)), None, &new), "counted");
    assert!(
        !needs_count(None, Some(&new), &new),
        "failed for this state"
    );
    assert!(
        needs_count(None, Some(&old), &new),
        "failed for an older one"
    );
    Ok(())
}

#[test]
fn a_work_with_nothing_to_compare_does_not_take_the_place_of_one_that_can_be_counted() {
    assert!(!costs_a_place(&Ok(false)), "nothing to compare yet");
    assert!(costs_a_place(&Ok(true)), "compared");
    assert!(
        costs_a_place(&Err(CodedError::new(ErrorCode::WorkNotFound))),
        "a failed comparison was tried"
    );
}
