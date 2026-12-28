//! The task of level 2 from the browser keeps the hold on the source until it has ended
//! (issue #1993): a shared clone must not be replaced while the indexers read it.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::events::{Event, Subscription};
use codeskimr_application::pipeline::Job;
use codeskimr_application::ports::SourceHold;
use codeskimr_domain::{ProjectId, ScanMode, ScanOrigin};

use super::{Level2Handoff, Place, Session};
use crate::alert_tests::session;
use crate::level2_runs::{Level2Runs, RunLimits};
use crate::mcp_http_tests::locations;
use crate::running::RunningScans;

const WAIT: Duration = Duration::from_secs(30);
const SETTLE: Duration = Duration::from_millis(300);
const OTHER_PROJECT: ProjectId = ProjectId::new(99);

/// What the hold saw when it was released.
#[derive(Default)]
struct Released {
    drops: AtomicU32,
    level2_ended_before: Mutex<Option<bool>>,
}

/// The token of the hold: when it is dropped, it notes whether level 2 had ended by then.
struct Token {
    released: Arc<Released>,
    events: Mutex<Subscription>,
}

impl Drop for Token {
    fn drop(&mut self) {
        let ended = self
            .events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .try_iter()
            .any(|event| matches!(event, Event::Level2Finished(_)));
        *self
            .released
            .level2_ended_before
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(ended);
        self.released.drops.fetch_add(1, Ordering::SeqCst);
    }
}

fn wait_until(condition: impl Fn() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(start.elapsed() < WAIT, "the task of level 2 did not end");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn limits() -> RunLimits {
    RunLimits {
        max_parallel: 1,
        cooldown: Duration::ZERO,
    }
}

/// A scanned project and a handoff whose hold is `released`.
fn handoff_of(session: &Session, released: &Arc<Released>) -> Level2Handoff {
    let job = Job::new(session.project().id, ScanMode::Full).started_from(ScanOrigin::Browser);
    let cancel = job.cancel_token();
    let ran = session.run_ran(job).unwrap();
    let token = Token {
        released: Arc::clone(released),
        events: Mutex::new(session.events().subscribe()),
    };
    Level2Handoff {
        snapshot: ran.snapshot,
        root: ran.root,
        _hold: SourceHold::new(token),
        cancel,
        only: None,
    }
}

#[test]
fn the_hold_stays_while_the_run_waits_and_is_released_only_after_level_2_has_ended() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("project");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("lib.rs"), "pub fn one() {}\n").unwrap();
    let session = session(&folder, &locations(&root.path().join("data")));
    let released = Arc::new(Released::default());
    let handoff = handoff_of(&session, &released);
    let runs = Level2Runs::default();
    let busy = runs
        .begin(OTHER_PROJECT, limits(), Instant::now())
        .expect("the one place is free");
    let guard = RunningScans::default()
        .start_scan(session.project().id)
        .unwrap();

    session.spawn_level2(handoff, (guard, Place::Queued(runs, limits())));

    std::thread::sleep(SETTLE);
    assert_eq!(
        released.drops.load(Ordering::SeqCst),
        0,
        "held while queued"
    );
    drop(busy);
    wait_until(|| released.drops.load(Ordering::SeqCst) == 1);
    assert_eq!(
        *released.level2_ended_before.lock().unwrap(),
        Some(true),
        "the hold went before level 2 had ended"
    );
}

#[test]
fn a_cancelled_wait_releases_the_hold_too() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("project");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("lib.rs"), "pub fn one() {}\n").unwrap();
    let session = session(&folder, &locations(&root.path().join("data")));
    let released = Arc::new(Released::default());
    let handoff = handoff_of(&session, &released);
    let cancel: CancelToken = handoff.cancel.clone();
    let runs = Level2Runs::default();
    let _busy = runs
        .begin(OTHER_PROJECT, limits(), Instant::now())
        .expect("the one place is free");
    let guard = RunningScans::default()
        .start_scan(session.project().id)
        .unwrap();

    session.spawn_level2(handoff, (guard, Place::Queued(runs, limits())));

    std::thread::sleep(SETTLE);
    assert_eq!(released.drops.load(Ordering::SeqCst), 0);
    cancel.cancel();
    wait_until(|| released.drops.load(Ordering::SeqCst) == 1);
}
