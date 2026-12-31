//! Tests of the timer of the work of agents (ADR 0315; tests only).

use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    FetchLimits, FetchTarget, ListLimits, ProjectGroups, RemoteTip, WorkRemote, WorkScanner,
};
use codeskimr_application::work_gate::PollGate;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    BranchName, BranchPattern, FolderPath, GitUrl, ProjectId, ProjectName, ProjectSource,
    SnapshotId,
};
use codeskimr_storage::SqliteStore;

use super::{Round, Slots, WorkTimer, WorkWorld};
use crate::clock::SystemClock;

type TestResult = Result<(), Box<dyn std::error::Error>>;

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

fn run_at(fixture: &Fixture, slots: &mut Slots, gate: &PollGate, now: Instant) -> TestResult {
    let pattern = BranchPattern::new("claude/*")?;
    let round = Round {
        world: &fixture.world,
        store: &fixture.store,
        scanner: &NoScans,
        clock: &SystemClock,
        config: &fixture.config,
        pattern: &pattern,
        gate,
    };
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
    let (store, scanner) = (Arc::new(fixture.store), Arc::new(NoScans));
    assert!(WorkTimer::start(world, (store, scanner), fixture.config).is_none());
    Ok(())
}

#[test]
fn a_tip_that_fails_again_and_again_is_dropped_so_it_cannot_use_up_the_scans_of_the_others()
-> TestResult {
    let work = Config::defaults()?.work;
    let mut slot = super::Slot {
        source: codeskimr_application::work_source::WorkSource::new(&work),
        due: Instant::now(),
        waiting: Vec::new(),
        tries: std::collections::HashMap::new(),
    };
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
