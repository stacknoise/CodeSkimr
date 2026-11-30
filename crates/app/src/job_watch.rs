//! The jobs of other processes (ADR 0120): the server reads the register now and then and tells
//! the events that follow from what it finds, so that every screen sees a scan of the console as
//! it sees one of its own.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use codeskimr_application::events::EventBus;
use codeskimr_application::jobs::changes;
use codeskimr_application::ports::{JobLimits, JobRegister, JobRow};
use codeskimr_codes::Coded;

use crate::consts::{
    JOB_POLL, JOB_POLL_IDLE_FACTOR, JOB_WATCH_THREAD_NAME, LOG_JOB_REGISTER_FAILED,
};
use crate::job_mirror::{now_ms, process_owner};
use crate::running::RunningScans;

/// The thread that watches the register. It ends when this value is dropped.
#[derive(Debug)]
pub(crate) struct JobWatch {
    _stop: Sender<()>,
}

impl JobWatch {
    /// Reads the register every `every` until the value is dropped. A thread that cannot start is
    /// logged and leaves the UI without the scans of other processes.
    pub(crate) fn start(
        register: Arc<dyn JobRegister>,
        events: EventBus,
        running: RunningScans,
        every: Duration,
    ) -> Self {
        let (stop, stopped) = mpsc::channel::<()>();
        let started = std::thread::Builder::new()
            .name(JOB_WATCH_THREAD_NAME.to_owned())
            .spawn(move || {
                let mut seen = BTreeMap::new();
                loop {
                    seen = look(&*register, (&events, &running), seen);
                    // Without a scan of another process the register is read less often; a
                    // start is then seen later, and a start or removal asks the register itself.
                    let wait = if seen.values().any(|row| row.status.is_running()) {
                        every
                    } else {
                        every * JOB_POLL_IDLE_FACTOR
                    };
                    if !matches!(stopped.recv_timeout(wait), Err(RecvTimeoutError::Timeout)) {
                        break;
                    }
                }
            });
        if started.is_err() {
            tracing::warn!(thread = JOB_WATCH_THREAD_NAME, started = false);
        }
        Self { _stop: stop }
    }

    /// The watch of the running server: the interval of [`JOB_POLL`].
    pub(crate) fn polling(
        register: Arc<dyn JobRegister>,
        events: EventBus,
        running: RunningScans,
    ) -> Self {
        Self::start(register, events, running, JOB_POLL)
    }
}

/// One look: publishes what changed since `seen` and tells `running` which projects another
/// process scans. Returns what it saw. A register that cannot be read leaves everything as it was.
fn look(
    register: &dyn JobRegister,
    (events, running): (&EventBus, &RunningScans),
    seen: BTreeMap<codeskimr_domain::JobId, JobRow>,
) -> BTreeMap<codeskimr_domain::JobId, JobRow> {
    let rows = match register.list(now_ms(), &JobLimits::STANDARD) {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(event = LOG_JOB_REGISTER_FAILED, code = error.code().id());
            return seen;
        }
    };
    let others: Vec<JobRow> = rows
        .into_iter()
        .filter(|row| row.owner != process_owner())
        .collect();
    for event in changes(&seen, &others) {
        events.publish(&event);
    }
    running.set_external(
        others
            .iter()
            .filter(|row| row.status.is_running())
            .map(|row| (row.project, row.origin)),
    );
    others.into_iter().map(|row| (row.id, row)).collect()
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use codeskimr_application::events::Event;
    use codeskimr_application::ports::JobStart;
    use codeskimr_domain::{JobKind, JobStatus, ProjectId, ScanMode, ScanOrigin, SnapshotId};
    use codeskimr_storage::SqliteStore;

    use super::*;

    fn other_process() -> JobStart {
        JobStart {
            kind: JobKind::Scan,
            project: ProjectId::new(2),
            origin: ScanOrigin::Terminal,
            mode: ScanMode::Full,
            owner: String::from("somebody else"),
        }
    }

    /// A register in memory, a bus with one screen listening and no scan known yet.
    fn watched() -> (
        Arc<SqliteStore>,
        EventBus,
        std::sync::mpsc::Receiver<Event>,
        RunningScans,
    ) {
        let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
        let events = EventBus::new();
        let screens = events.subscribe();
        (store, events, screens, RunningScans::default())
    }

    #[test]
    fn a_scan_of_another_process_is_seen_running_and_then_finished() {
        let (store, events, seen_by_screens, running) = watched();
        let id = store
            .begin(&other_process(), now_ms(), &JobLimits::STANDARD)
            .unwrap();
        let seen = look(&*store, (&events, &running), BTreeMap::new());
        assert_eq!(
            running.external(ProjectId::new(2)),
            Some(ScanOrigin::Terminal)
        );
        let first = seen_by_screens.try_iter().next();
        assert!(matches!(first, Some(Event::JobChanged(changed)) if changed.status.is_running()));

        let end = codeskimr_application::jobs::end_of(Ok(SnapshotId::new(6)));
        store.end(id, &end, now_ms()).unwrap();
        look(&*store, (&events, &running), seen);
        assert_eq!(running.external(ProjectId::new(2)), None);
        let last = seen_by_screens.try_iter().last();
        assert!(
            matches!(last, Some(Event::JobChanged(changed)) if changed.status == JobStatus::Finished)
        );
    }

    #[test]
    fn the_rows_of_this_process_are_not_told_again() {
        let (store, events, seen_by_screens, running) = watched();
        let mut own = other_process();
        own.owner = process_owner().to_owned();
        store.begin(&own, now_ms(), &JobLimits::STANDARD).unwrap();
        look(&*store, (&events, &running), BTreeMap::new());
        assert!(seen_by_screens.try_iter().next().is_none());
        assert_eq!(running.external(ProjectId::new(2)), None);
    }

    #[test]
    fn a_row_without_a_heartbeat_stops_counting_as_a_running_scan() {
        let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
        let events = EventBus::new();
        let running = RunningScans::default();
        let long_ago = now_ms() - 60_000;
        store
            .begin(&other_process(), long_ago, &JobLimits::STANDARD)
            .unwrap();
        look(&*store, (&events, &running), BTreeMap::new());
        assert_eq!(running.external(ProjectId::new(2)), None);
    }
}
