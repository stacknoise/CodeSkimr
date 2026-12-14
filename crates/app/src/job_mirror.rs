//! The job of a scan of this process in the register (ADR 0120): a row that says what the scan
//! does, so that the UI of another process can show it.
//!
//! The register never fails or slows a scan: a row that cannot be written is logged and the scan
//! goes on without it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::jobs::{end_of, progress_of};
use codeskimr_application::ports::{
    JobEnd, JobLimits, JobProgress, JobRegister, JobStart, ProjectScanner, Rescanned,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    JobId, JobKind, JobStatus, Principal, ProjectId, ScanMode, ScanOrigin, SnapshotId,
};

use crate::consts::{
    JOB_HEARTBEAT, JOB_MIRROR_THREAD_NAME, JOB_OWNER_SEPARATOR, JOB_WRITE_INTERVAL,
    LOG_JOB_REGISTER_FAILED,
};

static OWNER: OnceLock<String> = OnceLock::new();

/// The token that tells the rows of this process from those of others: drawn once, from the time
/// and the process, never a secret.
pub fn process_owner() -> &'static str {
    OWNER.get_or_init(|| {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        format!("{nanos:x}{JOB_OWNER_SEPARATOR}{:x}", std::process::id())
    })
}

/// The wall clock in milliseconds since the Unix epoch.
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

/// A running row and the thread that keeps it alive. Dropping it without [`JobMirror::end`] stops
/// the beat: the row then goes stale and is read as lost, which is what a scan that died is.
pub struct JobMirror {
    register: Arc<dyn JobRegister>,
    id: JobId,
    stop: Arc<AtomicBool>,
}

impl JobMirror {
    /// Writes the row of a scan that starts now and follows the progress that `events` carries
    /// for it. If the scan has a `cancel` token, a request to stop it that another program wrote
    /// into the register cancels it (ADR 0120). `None` if the row cannot be written.
    ///
    /// The row is `waiting` until the scan reports its first progress: a scan that has to wait
    /// for the scan lock of its project reports nothing before it holds the lock (ADR 0223).
    pub fn begin(
        register: &Arc<dyn JobRegister>,
        events: &EventBus,
        job: (ProjectId, ScanOrigin, ScanMode),
        cancel: Option<CancelToken>,
    ) -> Option<Self> {
        Self::open(register, events, (JobKind::Scan, true), job, cancel)
    }

    /// Like `begin`, for a job of another `kind` than a scan, such as shrinking the file of a
    /// project.
    pub fn begin_as(
        register: &Arc<dyn JobRegister>,
        events: &EventBus,
        kind: JobKind,
        job: (ProjectId, ScanOrigin, ScanMode),
        cancel: Option<CancelToken>,
    ) -> Option<Self> {
        Self::open(register, events, (kind, false), job, cancel)
    }

    /// Writes the row, waiting or running, and starts its thread.
    fn open(
        register: &Arc<dyn JobRegister>,
        events: &EventBus,
        (kind, waiting): (JobKind, bool),
        (project, origin, mode): (ProjectId, ScanOrigin, ScanMode),
        cancel: Option<CancelToken>,
    ) -> Option<Self> {
        let start = JobStart {
            kind,
            project,
            origin,
            mode,
            owner: process_owner().to_owned(),
        };
        let written = if waiting {
            register.begin_waiting(&start, now_ms(), &JobLimits::STANDARD)
        } else {
            register.begin(&start, now_ms(), &JobLimits::STANDARD)
        };
        let id = match written {
            Ok(id) => id,
            Err(error) => {
                log_failure(&error);
                return None;
            }
        };
        let stop = Arc::new(AtomicBool::new(false));
        let beat = Beat {
            register: Arc::clone(register),
            id,
            project,
            events: events.subscribe(),
            stop: Arc::clone(&stop),
            cancel,
            waiting,
        };
        let spawned = std::thread::Builder::new()
            .name(JOB_MIRROR_THREAD_NAME.to_owned())
            .spawn(move || beat.run());
        if spawned.is_err() {
            tracing::warn!(thread = JOB_MIRROR_THREAD_NAME, started = false);
        }
        Some(Self {
            register: Arc::clone(register),
            id,
            stop,
        })
    }

    /// Closes the row with the outcome of the scan: the snapshot it wrote, or the code it failed
    /// with (`PRJ-303` is a cancellation).
    pub fn end(self, outcome: Result<SnapshotId, ErrorCode>) {
        self.finish(&end_of(outcome));
    }

    /// Closes the row of work that writes no snapshot, such as shrinking the file of a project:
    /// finished, or failed with the code.
    pub fn end_work(self, outcome: Result<(), ErrorCode>) {
        self.finish(&match outcome {
            Ok(()) => JobEnd {
                status: JobStatus::Finished,
                code: None,
                snapshot: None,
            },
            Err(code) => JobEnd {
                status: JobStatus::Failed,
                code: Some(code),
                snapshot: None,
            },
        });
    }

    fn finish(self, end: &JobEnd) {
        self.stop.store(true, Ordering::Release);
        if let Err(error) = self.register.end(self.id, end, now_ms()) {
            log_failure(&error);
        }
    }
}

impl Drop for JobMirror {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

/// A scanner that writes every rescan it runs into the job register as a scan of the channel MCP,
/// for the process of `codeskimr mcp`: the UI of another process then shows what an agent scans.
pub struct RegisteredScans {
    inner: Arc<dyn ProjectScanner>,
    register: Arc<dyn JobRegister>,
    events: EventBus,
}

impl RegisteredScans {
    /// Wraps `inner`, whose scans publish on `events`.
    pub fn new(
        inner: Arc<dyn ProjectScanner>,
        register: Arc<dyn JobRegister>,
        events: EventBus,
    ) -> Self {
        Self {
            inner,
            register,
            events,
        }
    }
}

impl ProjectScanner for RegisteredScans {
    fn rescan_paths(
        &self,
        principal: &Principal,
        project: ProjectId,
        paths: &[String],
    ) -> Result<Rescanned, CodedError> {
        let mirror = JobMirror::begin(
            &self.register,
            &self.events,
            (project, ScanOrigin::Mcp, ScanMode::Incremental),
            None,
        );
        let rescanned = self.inner.rescan_paths(principal, project, paths);
        if let Some(mirror) = mirror {
            mirror.end(match &rescanned {
                Ok(done) => Ok(done.snapshot.id),
                Err(error) => Err(error.code()),
            });
        }
        rescanned
    }
}

/// What the thread of a row needs.
struct Beat {
    register: Arc<dyn JobRegister>,
    id: JobId,
    project: ProjectId,
    events: codeskimr_application::events::Subscription,
    stop: Arc<AtomicBool>,
    /// What ends the scan when another program asks for it; none for a scan that cannot be
    /// stopped from outside.
    cancel: Option<CancelToken>,
    /// Whether the row still waits for its turn: until the first progress arrives.
    waiting: bool,
}

impl Beat {
    /// Writes the newest progress every `JOB_WRITE_INTERVAL` while there is one, and a heartbeat
    /// every `JOB_HEARTBEAT` otherwise, and looks every `JOB_WRITE_INTERVAL` whether another
    /// program asked to stop the scan, until the scan ends or the bus is gone.
    fn run(mut self) {
        let mut latest = JobProgress::default();
        let mut dirty = false;
        let mut written = Instant::now();
        while !self.stop.load(Ordering::Acquire) {
            match self.events.recv_timeout(JOB_WRITE_INTERVAL) {
                Ok(event) => {
                    if let Some(progress) = progress_of(&event, self.project) {
                        latest = progress;
                        dirty = true;
                        self.waiting = false;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            let waited = written.elapsed();
            if (dirty && waited >= JOB_WRITE_INTERVAL) || waited >= JOB_HEARTBEAT {
                self.write(&latest);
                dirty = false;
                written = Instant::now();
            }
            // Asked on every turn, not only on a write: the wait for an event is at most
            // `JOB_WRITE_INTERVAL`, so a stop is seen that fast although the heartbeat is slower.
            self.stop_if_asked();
        }
    }

    /// Cancels the scan when another program has asked for it in the register. A register that
    /// cannot be read leaves the scan as it is.
    fn stop_if_asked(&self) {
        let Some(cancel) = &self.cancel else {
            return;
        };
        match self.register.cancel_requested(self.id) {
            Ok(true) => cancel.cancel(),
            Ok(false) => {}
            Err(error) => log_failure(&error),
        }
    }

    /// Writes the progress; a row that still waits only gets its heartbeat, so that it is not
    /// read as running before its scan holds the lock.
    fn write(&self, progress: &JobProgress) {
        let written = if self.waiting {
            self.register.wait_beat(self.id, now_ms())
        } else {
            self.register.beat(self.id, progress, now_ms())
        };
        if let Err(error) = written {
            log_failure(&error);
        }
    }
}

fn log_failure(error: &CodedError) {
    tracing::warn!(event = LOG_JOB_REGISTER_FAILED, code = error.code().id());
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::time::Duration;

    use codeskimr_application::events::{Event, ScanProgressed};
    use codeskimr_application::stage::StageKind;
    use codeskimr_domain::{JobStatus, ProjectId};
    use codeskimr_storage::SqliteStore;

    use super::*;

    fn register() -> Arc<SqliteStore> {
        Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap())
    }

    fn rows(store: &SqliteStore) -> Vec<codeskimr_application::ports::JobRow> {
        store.list(now_ms(), &JobLimits::STANDARD).unwrap()
    }

    #[test]
    fn a_scan_is_a_running_row_with_its_progress_and_then_a_closed_one() {
        let store = register();
        let bus = EventBus::new();
        let as_register: Arc<dyn JobRegister> = store.clone();
        let mirror = JobMirror::begin(
            &as_register,
            &bus,
            (ProjectId::new(4), ScanOrigin::Terminal, ScanMode::Full),
            None,
        )
        .unwrap();
        bus.publish(&Event::ScanProgressed(ScanProgressed {
            project: ProjectId::new(4),
            stage: StageKind::Analyze,
            done: 3,
            total: 9,
            elapsed_ms: 11,
            step: None,
        }));
        let deadline = Instant::now() + Duration::from_secs(5);
        while rows(&store)[0].progress.done != 3 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        let row = &rows(&store)[0];
        assert_eq!(row.status, JobStatus::Running);
        assert_eq!(row.progress.done, 3);
        assert_eq!(row.owner, process_owner());
        mirror.end(Ok(SnapshotId::new(8)));
        let row = &rows(&store)[0];
        assert_eq!(row.status, JobStatus::Finished);
        assert_eq!(row.snapshot, Some(SnapshotId::new(8)));
    }

    #[test]
    fn a_scan_waits_in_the_register_until_its_first_progress() {
        let store = register();
        let bus = EventBus::new();
        let as_register: Arc<dyn JobRegister> = store.clone();
        let mirror = JobMirror::begin(
            &as_register,
            &bus,
            (ProjectId::new(4), ScanOrigin::Terminal, ScanMode::Full),
            None,
        )
        .unwrap();
        assert_eq!(rows(&store)[0].status, JobStatus::Waiting);
        bus.publish(&Event::ScanProgressed(ScanProgressed {
            project: ProjectId::new(4),
            stage: StageKind::Analyze,
            done: 1,
            total: 9,
            elapsed_ms: 1,
            step: None,
        }));
        let deadline = Instant::now() + Duration::from_secs(5);
        while rows(&store)[0].status != JobStatus::Running && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(rows(&store)[0].status, JobStatus::Running);
        mirror.end(Ok(SnapshotId::new(8)));
    }

    #[test]
    fn a_cancelled_scan_is_closed_as_cancelled() {
        let store = register();
        let as_register: Arc<dyn JobRegister> = store.clone();
        let mirror = JobMirror::begin(
            &as_register,
            &EventBus::new(),
            (ProjectId::new(4), ScanOrigin::Mcp, ScanMode::Incremental),
            None,
        )
        .unwrap();
        mirror.end(Err(ErrorCode::ScanCancelled));
        assert_eq!(rows(&store)[0].status, JobStatus::Cancelled);
    }

    #[test]
    fn a_request_in_the_register_cancels_the_token_and_the_row_ends_as_cancelled() {
        let store = register();
        let bus = EventBus::new();
        let as_register: Arc<dyn JobRegister> = store.clone();
        let token = CancelToken::new();
        let mirror = JobMirror::begin(
            &as_register,
            &bus,
            (ProjectId::new(4), ScanOrigin::Terminal, ScanMode::Full),
            Some(token.clone()),
        )
        .unwrap();
        let id = rows(&store)[0].id;
        assert!(store.request_cancel(id).unwrap());
        bus.publish(&Event::ScanProgressed(ScanProgressed {
            project: ProjectId::new(4),
            stage: StageKind::Analyze,
            done: 1,
            total: 9,
            elapsed_ms: 1,
            step: None,
        }));
        let deadline = Instant::now() + Duration::from_secs(5);
        while !token.is_cancelled() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(token.is_cancelled());
        mirror.end(Err(ErrorCode::ScanCancelled));
        assert_eq!(rows(&store)[0].status, JobStatus::Cancelled);
    }

    #[test]
    fn the_owner_of_a_process_is_the_same_every_time() {
        assert_eq!(process_owner(), process_owner());
    }

    #[test]
    fn a_stop_is_seen_without_any_progress_and_never_reaches_the_next_scan() {
        let store = register();
        let bus = EventBus::new();
        let as_register: Arc<dyn JobRegister> = store.clone();
        let begin = |token: &CancelToken| {
            JobMirror::begin(
                &as_register,
                &bus,
                (ProjectId::new(4), ScanOrigin::Watch, ScanMode::Incremental),
                Some(token.clone()),
            )
            .unwrap()
        };
        let first = CancelToken::new();
        let mirror = begin(&first);
        let id = rows(&store)[0].id;
        assert!(store.request_cancel(id).unwrap());
        let deadline = Instant::now() + Duration::from_secs(5);
        while !first.is_cancelled() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(first.is_cancelled());
        mirror.end(Err(ErrorCode::ScanCancelled));

        // The next run of the watch mode is a new row with its own flag.
        let second = CancelToken::new();
        let next = begin(&second);
        std::thread::sleep(Duration::from_millis(1200));
        assert!(!second.is_cancelled());
        next.end(Ok(SnapshotId::new(1)));
    }
}
