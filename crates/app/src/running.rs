//! Which projects are being scanned right now.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use codeskimr_application::activity::{Activity, JobHandle};
use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{JobLimits, JobRegister, ProjectScanner, Rescanned};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{JobKind, JobStatus, Principal, ProjectId, ScanOrigin};

use crate::consts::{
    IDLE_POLL, MAX_PARALLEL_SCANS, QUEUE_FIRST_TURN, QUEUE_POLL_MAX, QUEUE_SLEEP_UNIT,
    REGISTER_HANDLE_NAME,
};
use crate::job_mirror::{now_ms, process_owner};
use crate::merged_rescans::{MergedRescans, Role, Waiting, own_share};

/// The projects with a running scan; a second scan of the same project is refused (`PRJ-302`).
#[derive(Debug, Clone, Default)]
pub struct RunningScans {
    scans: Arc<Mutex<BTreeMap<u64, Option<CancelToken>>>>,
    /// The projects among them that are being removed, not scanned.
    removing: Arc<Mutex<BTreeSet<u64>>>,
    /// The projects that another process scans, as the job register says (ADR 0120).
    external: Arc<Mutex<BTreeMap<u64, ScanOrigin>>>,
    /// Where `start` asks for scans of other processes, when it is asked.
    register: Arc<Mutex<Option<RegisterHandle>>>,
    /// The list of the jobs of this process, when there is one (ADR 0123).
    activity: Arc<Mutex<Option<Activity>>>,
    /// The scans that wait for their turn, oldest first, as ticket and project (ADR 0223).
    queue: Arc<Mutex<VecDeque<(u64, u64)>>>,
    /// The number of the next ticket in the queue.
    tickets: Arc<AtomicU64>,
}

/// The job register that `start` reads before it lets a scan or a removal go on.
#[derive(Clone)]
struct RegisterHandle(Arc<dyn JobRegister>);

impl std::fmt::Debug for RegisterHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(REGISTER_HANDLE_NAME)
    }
}

/// Marks a project as being removed until it is dropped.
#[derive(Debug)]
pub struct RemovalMark {
    removing: Arc<Mutex<BTreeSet<u64>>>,
    project: ProjectId,
}

/// Marks a project as scanning until it is dropped.
#[derive(Debug)]
pub struct ScanGuard {
    scans: RunningScans,
    project: ProjectId,
    /// The row of the job list, for a scan; it closes with the guard at the latest.
    job: Option<JobHandle>,
}

/// How long a queued job sleeps before its next look: it starts at `IDLE_POLL` and doubles up
/// to `QUEUE_POLL_MAX`, so many waiting jobs wake rarely.
pub fn queue_sleep(turn: u32) -> Duration {
    IDLE_POLL
        .saturating_mul(QUEUE_SLEEP_UNIT.checked_shl(turn).unwrap_or(u32::MAX))
        .min(QUEUE_POLL_MAX)
}

impl ScanGuard {
    /// Shows a run of level 2 that waits for a place as a waiting row of the job list; `cancel`
    /// ends the wait. The events of the run take the row over when it starts.
    #[must_use]
    pub fn show_level2_waiting(&self, cancel: CancelToken) -> Option<JobHandle> {
        self.scans.activity_list().map(|activity| {
            activity.begin_with(
                JobKind::Level2,
                self.project,
                Some(cancel),
                JobStatus::Waiting,
            )
        })
    }
}

impl RunningScans {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<u64, Option<CancelToken>>> {
        self.scans.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Marks `project` as being removed, which the project list shows as such and not as a scan.
    /// The scan lock of `start` is still needed; this only names what holds it.
    #[must_use]
    pub fn mark_removing(&self, project: ProjectId) -> RemovalMark {
        self.removing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(project.get());
        RemovalMark {
            removing: Arc::clone(&self.removing),
            project,
        }
    }

    /// Whether `project` is being removed.
    #[must_use]
    pub fn is_removing(&self, project: ProjectId) -> bool {
        self.removing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(&project.get())
    }

    /// Marks `project` as scanning.
    ///
    /// # Errors
    /// `PRJ-302` if a scan of the project is already running, `PRJ-501` if `MAX_PARALLEL_SCANS`
    /// scans of other projects run already.
    pub fn start(&self, project: ProjectId) -> Result<ScanGuard, CodedError> {
        self.refresh_external();
        if self.external(project).is_some() {
            return Err(CodedError::new(ErrorCode::SnapshotInProgress));
        }
        let mut running = self.lock();
        if running.contains_key(&project.get()) {
            return Err(CodedError::new(ErrorCode::SnapshotInProgress));
        }
        if running.len() >= MAX_PARALLEL_SCANS {
            return Err(CodedError::new(ErrorCode::TooManyScans));
        }
        running.insert(project.get(), None);
        Ok(ScanGuard {
            scans: self.clone(),
            project,
            job: None,
        })
    }

    /// Like [`RunningScans::start`], and the scan shows in the list of jobs (ADR 0123). A scan
    /// that cannot start now, because its project is scanned or `MAX_PARALLEL_SCANS` run, waits
    /// in the queue of this process, oldest first, and shows as waiting until its turn (ADR 0223).
    /// Whoever cancels the waiting row ends the wait with `PRJ-303`.
    ///
    /// # Errors
    /// `PRJ-303` if the wait was cancelled.
    pub fn start_scan(&self, project: ProjectId) -> Result<ScanGuard, CodedError> {
        let ticket = self.tickets.fetch_add(1, Ordering::Relaxed);
        if !self.queued_before(project, u64::MAX)
            && let Ok(guard) = self.start(project)
        {
            return Ok(self.with_row(guard, None));
        }
        self.queue_lock().push_back((ticket, project.get()));
        let token = CancelToken::new();
        let row = self.activity_list().map(|activity| {
            activity.begin_with(
                JobKind::Scan,
                project,
                Some(token.clone()),
                JobStatus::Waiting,
            )
        });
        let mut turn = QUEUE_FIRST_TURN;
        let guard = loop {
            if token.is_cancelled() {
                self.leave_queue(ticket);
                return Err(CodedError::new(ErrorCode::ScanCancelled));
            }
            if !self.queued_before(project, ticket)
                && let Ok(guard) = self.start(project)
            {
                self.leave_queue(ticket);
                break guard;
            }
            std::thread::sleep(queue_sleep(turn));
            turn = turn.saturating_add(1);
        };
        Ok(self.with_row(guard, row))
    }

    /// Puts the row of the scan into the guard: a waiting row starts to run, any other scan gets
    /// a new one.
    fn with_row(&self, mut guard: ScanGuard, waiting: Option<JobHandle>) -> ScanGuard {
        guard.job = match waiting {
            Some(handle) => {
                handle.promote(false);
                Some(handle)
            }
            None => self
                .activity_list()
                .map(|activity| activity.begin(JobKind::Scan, guard.project, None)),
        };
        guard
    }

    /// Whether a scan of `project` waits with an older ticket than `ticket`: the scans of one
    /// project keep their order, a scan of a quiet project does not wait behind another one.
    fn queued_before(&self, project: ProjectId, ticket: u64) -> bool {
        self.queue_lock()
            .iter()
            .any(|(queued, of)| *of == project.get() && *queued < ticket)
    }

    fn queue_lock(&self) -> MutexGuard<'_, VecDeque<(u64, u64)>> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn leave_queue(&self, ticket: u64) {
        self.queue_lock().retain(|(queued, _)| *queued != ticket);
    }

    /// Lets scans started with `start_scan` and `attach` show in `activity`.
    pub fn show_in(&self, activity: Activity) {
        *self.activity.lock().unwrap_or_else(PoisonError::into_inner) = Some(activity);
    }

    fn activity_list(&self) -> Option<Activity> {
        self.activity
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Remembers the token that cancels the scan of `project`, once the scan has one.
    pub fn attach(&self, project: ProjectId, token: CancelToken) {
        if let Some(activity) = self.activity_list() {
            activity.attach(project, &token);
        }
        if let Some(slot) = self.lock().get_mut(&project.get()) {
            *slot = Some(token);
        }
    }

    /// Cancels the running scan of `project`; `false` if none is running.
    #[must_use]
    pub fn cancel(&self, project: ProjectId) -> bool {
        self.lock().get(&project.get()).is_some_and(|slot| {
            slot.as_ref().is_some_and(|token| {
                token.cancel();
                true
            })
        })
    }

    /// Cancels every running scan and level 2 run, for the end of the server (ADR 0072), and
    /// waits until they have ended or `grace` has passed, so that the process group of an
    /// indexer is killed before the program exits.
    pub fn cancel_all(&self, grace: Duration) {
        for slot in self.lock().values().flatten() {
            slot.cancel();
        }
        let until = Instant::now() + grace;
        while !self.lock().is_empty() && Instant::now() < until {
            std::thread::sleep(IDLE_POLL);
        }
    }

    /// Replaces what is known of the scans of other processes: the projects they scan now.
    pub fn set_external(&self, scans: impl IntoIterator<Item = (ProjectId, ScanOrigin)>) {
        *self.external_lock() = scans
            .into_iter()
            .map(|(project, origin)| (project.get(), origin))
            .collect();
    }

    /// Lets `start` read `register` on demand (ADR 0120, addendum), so that a scan or a removal
    /// is refused for a scan of another process even when nobody watches the register now.
    pub fn read_register_on_start(&self, register: Arc<dyn JobRegister>) {
        *self.register.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(RegisterHandle(register));
    }

    /// Reads the register, if one is set, and replaces what is known of other processes. A
    /// register that cannot be read leaves what was known.
    fn refresh_external(&self) {
        let handle = self
            .register
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(RegisterHandle(register)) = handle else {
            return;
        };
        if let Ok(rows) = register.list(now_ms(), &JobLimits::STANDARD) {
            self.set_external(
                rows.iter()
                    .filter(|row| row.status.is_running() && row.owner != process_owner())
                    .map(|row| (row.project, row.origin)),
            );
        }
    }

    /// The channel of the other process that scans `project` now, if one does.
    #[must_use]
    pub fn external(&self, project: ProjectId) -> Option<ScanOrigin> {
        self.external_lock().get(&project.get()).copied()
    }

    fn external_lock(&self) -> MutexGuard<'_, BTreeMap<u64, ScanOrigin>> {
        self.external.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether a scan of `project` is running.
    #[must_use]
    pub fn is_running(&self, project: ProjectId) -> bool {
        self.lock().contains_key(&project.get())
    }
}

/// A scanner that lets one scan per project run at a time, sharing the lock and the queue with
/// the UI: a `rescan` of a project that is being scanned waits for its turn and then scans, as a
/// scan of the UI does (ADR 0245). It shows as a waiting job until then.
pub struct ExclusiveScans {
    inner: Box<dyn ProjectScanner>,
    running: RunningScans,
    merged: MergedRescans,
}

impl ExclusiveScans {
    /// Wraps `inner`; `running` is the lock the UI commands use too.
    pub fn new(inner: impl ProjectScanner + 'static, running: RunningScans) -> Self {
        Self {
            inner: Box::new(inner),
            running,
            merged: MergedRescans::default(),
        }
    }

    /// Waits for the turn of `project`, scans what the whole group of calls asked for and hands the
    /// result to the calls that hang on it.
    fn lead(
        &self,
        group: &Arc<Waiting>,
        (principal, project): (Principal, ProjectId),
        own_paths: &[String],
    ) -> Result<Rescanned, CodedError> {
        let _open = OpenGroup {
            merged: &self.merged,
            project,
            group,
        };
        let result = self.running.start_scan(project).and_then(|scanning| {
            self.merged.close(project, group);
            let found = self.inner.rescan_paths(&principal, project, &group.paths());
            drop(scanning);
            found
        });
        self.merged.close(project, group);
        group.finish(&result);
        own_share(result, own_paths)
    }
}

impl ProjectScanner for ExclusiveScans {
    /// Calls that come while another call of the project waits for its turn are merged with it
    /// (issue #1834): they scan once for all and every call gets the result.
    fn rescan_paths(
        &self,
        principal: &Principal,
        project: ProjectId,
        paths: &[String],
    ) -> Result<Rescanned, CodedError> {
        match self.merged.join(project, paths) {
            Role::Leader(group) => self.lead(&group, (*principal, project), paths),
            Role::Follower(group) => group.result_for(paths),
        }
    }
}

/// Makes sure that the calls of a group get an end, also if the scan of the leader panics.
struct OpenGroup<'a> {
    merged: &'a MergedRescans,
    project: ProjectId,
    group: &'a Arc<Waiting>,
}

impl Drop for OpenGroup<'_> {
    fn drop(&mut self) {
        self.merged.close(self.project, self.group);
        self.group.finish_if_open();
    }
}

impl Drop for ScanGuard {
    fn drop(&mut self) {
        drop(self.job.take());
        self.scans.lock().remove(&self.project.get());
    }
}

impl Drop for RemovalMark {
    fn drop(&mut self) {
        self.removing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.project.get());
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_codes::Coded;

    use super::*;

    #[test]
    fn a_project_scans_once_at_a_time() {
        let scans = RunningScans::default();
        let id = ProjectId::new(7);
        let guard = scans.start(id).unwrap();
        assert!(scans.is_running(id));
        assert_eq!(
            scans.start(id).unwrap_err().code(),
            ErrorCode::SnapshotInProgress
        );
        drop(guard);
        assert!(!scans.is_running(id));
        assert!(scans.start(id).is_ok());
    }

    #[test]
    fn a_scan_of_another_process_refuses_a_scan_here_until_it_is_gone() {
        let scans = RunningScans::default();
        let id = ProjectId::new(7);
        scans.set_external([(id, ScanOrigin::Terminal)]);
        assert_eq!(scans.external(id), Some(ScanOrigin::Terminal));
        assert_eq!(
            scans.start(id).unwrap_err().code(),
            ErrorCode::SnapshotInProgress
        );
        assert!(scans.start(ProjectId::new(8)).is_ok());
        scans.set_external([]);
        assert!(scans.start(id).is_ok());
    }

    struct Scanner;

    impl ProjectScanner for Scanner {
        fn rescan_paths(
            &self,
            _: &Principal,
            _: ProjectId,
            _: &[String],
        ) -> Result<Rescanned, CodedError> {
            Err(CodedError::new(ErrorCode::ScanCancelled))
        }
    }

    #[test]
    fn a_rescan_waits_while_the_project_is_scanned_elsewhere_and_then_scans() {
        let running = RunningScans::default();
        let exclusive = Arc::new(ExclusiveScans::new(Scanner, running.clone()));
        let id = ProjectId::new(7);
        let scanning = running.start(id).unwrap();
        let waiting = Arc::clone(&exclusive);
        let rescan = std::thread::spawn(move || {
            waiting
                .rescan(&crate::principal::remote_client(), id)
                .unwrap_err()
                .code()
        });
        std::thread::sleep(Duration::from_millis(200));
        assert!(!rescan.is_finished(), "it waits instead of PRJ-302");
        drop(scanning);
        // The scan itself runs (here: ends cancelled) and releases the project afterwards.
        assert_eq!(rescan.join().unwrap(), ErrorCode::ScanCancelled);
        assert!(!running.is_running(id));
    }

    /// The paths of the scans a `Recording` was asked for, in order.
    type Seen = Arc<Mutex<Vec<Vec<String>>>>;

    /// Records the paths of every scan it is asked for and ends cancelled.
    struct Recording(Seen);

    impl ProjectScanner for Recording {
        fn rescan_paths(
            &self,
            _: &Principal,
            _: ProjectId,
            paths: &[String],
        ) -> Result<Rescanned, CodedError> {
            self.0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(paths.to_vec());
            Err(CodedError::new(ErrorCode::ScanCancelled))
        }
    }

    /// The paths it was asked for, the lock it shares and the scanner that waits on it.
    fn recording_scans() -> (Seen, RunningScans, Arc<ExclusiveScans>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let running = RunningScans::default();
        let exclusive = ExclusiveScans::new(Recording(seen.clone()), running.clone());
        (seen, running, Arc::new(exclusive))
    }

    #[test]
    fn rescans_that_wait_for_the_same_project_are_merged_into_one_scan() {
        let (seen, running, exclusive) = recording_scans();
        let id = ProjectId::new(7);
        let scanning = running.start(id).unwrap();
        let calls: Vec<_> = [vec!["a".to_owned()], vec!["b".to_owned()], Vec::new()]
            .into_iter()
            .map(|paths| {
                let waiting = Arc::clone(&exclusive);
                let call = std::thread::spawn(move || {
                    waiting
                        .rescan_paths(&crate::principal::remote_client(), id, &paths)
                        .unwrap_err()
                        .code()
                });
                std::thread::sleep(Duration::from_millis(100));
                call
            })
            .collect();
        assert!(calls.iter().all(|call| !call.is_finished()));
        drop(scanning);
        for call in calls {
            assert_eq!(call.join().unwrap(), ErrorCode::ScanCancelled);
        }
        // One scan for all three, over the whole project because one of them asked for it.
        let seen = seen.lock().unwrap_or_else(PoisonError::into_inner);
        assert_eq!(*seen, [Vec::<String>::new()]);
        assert!(!running.is_running(id));
    }

    #[test]
    fn the_paths_of_merged_rescans_are_put_together_and_a_later_call_scans_again() {
        let (seen, running, exclusive) = recording_scans();
        let id = ProjectId::new(7);
        let scanning = running.start(id).unwrap();
        let calls: Vec<_> = ["b", "a"]
            .into_iter()
            .map(|path| {
                let waiting = Arc::clone(&exclusive);
                let call = std::thread::spawn(move || {
                    let paths = [path.to_owned()];
                    waiting.rescan_paths(&crate::principal::remote_client(), id, &paths)
                });
                std::thread::sleep(Duration::from_millis(100));
                call
            })
            .collect();
        drop(scanning);
        for call in calls {
            assert!(call.join().unwrap().is_err());
        }
        // A call after the scan started is not part of it: it scans once more.
        let _ = exclusive.rescan_paths(&crate::principal::remote_client(), id, &["c".to_owned()]);
        let seen = seen.lock().unwrap_or_else(PoisonError::into_inner);
        assert_eq!(*seen, [vec!["a", "b"], vec!["c"]]);
    }

    #[test]
    fn only_so_many_scans_run_at_the_same_time() {
        let scans = RunningScans::default();
        let guards: Vec<_> = (0..MAX_PARALLEL_SCANS as u64)
            .map(|id| scans.start(ProjectId::new(id)).unwrap())
            .collect();
        let extra = ProjectId::new(MAX_PARALLEL_SCANS as u64);
        assert_eq!(
            scans.start(extra).unwrap_err().code(),
            ErrorCode::TooManyScans
        );
        drop(guards);
        assert!(scans.start(extra).is_ok());
    }

    #[test]
    fn a_second_scan_during_level_2_is_prj_302_until_the_task_has_ended() {
        let scans = RunningScans::default();
        let id = ProjectId::new(7);
        // The command returns after level 1; the guard moves into the task of level 2.
        let guard = scans.start(id).unwrap();
        let (end, ended) = std::sync::mpsc::channel::<()>();
        let task = std::thread::spawn(move || {
            let _guard = guard;
            ended.recv().unwrap();
        });
        assert_eq!(
            scans.start(id).unwrap_err().code(),
            ErrorCode::SnapshotInProgress
        );
        assert!(scans.is_running(id));
        end.send(()).unwrap();
        task.join().unwrap();
        assert!(scans.start(id).is_ok());
    }

    #[test]
    fn the_end_of_the_server_cancels_every_run_and_waits_for_it() {
        let scans = RunningScans::default();
        let id = ProjectId::new(7);
        let guard = scans.start(id).unwrap();
        let token = CancelToken::new();
        scans.attach(id, token.clone());
        let waiting = std::thread::spawn({
            let token = token.clone();
            move || {
                while !token.is_cancelled() {
                    std::thread::sleep(IDLE_POLL);
                }
                drop(guard);
            }
        });
        scans.cancel_all(Duration::from_secs(5));
        waiting.join().unwrap();
        assert!(token.is_cancelled());
        assert!(!scans.is_running(id));
    }

    #[test]
    fn a_running_scan_is_cancelled_through_its_token() {
        let scans = RunningScans::default();
        let id = ProjectId::new(7);
        assert!(!scans.cancel(id));
        let _guard = scans.start(id).unwrap();
        assert!(!scans.cancel(id), "no token yet: the scan has not started");
        let token = CancelToken::new();
        scans.attach(id, token.clone());
        assert!(scans.cancel(id));
        assert!(token.is_cancelled());
    }

    #[test]
    fn a_scan_of_a_scanned_project_waits_for_its_turn() {
        let scans = RunningScans::default();
        let id = ProjectId::new(7);
        let first = scans.start_scan(id).unwrap();
        let waiting = scans.clone();
        let second = std::thread::spawn(move || waiting.start_scan(id).map(drop));
        std::thread::sleep(Duration::from_millis(200));
        assert!(!second.is_finished(), "it waits instead of PRJ-302");
        drop(first);
        assert!(second.join().unwrap().is_ok());
        assert!(!scans.is_running(id));
    }

    #[test]
    fn scans_over_the_limit_wait_in_the_order_they_came() {
        let scans = RunningScans::default();
        let held: Vec<_> = (0..MAX_PARALLEL_SCANS as u64)
            .map(|id| scans.start_scan(ProjectId::new(id)).unwrap())
            .collect();
        let extra = ProjectId::new(MAX_PARALLEL_SCANS as u64);
        let (order, seen) = std::sync::mpsc::channel();
        let mut threads = Vec::new();
        for turn in 0..2_u64 {
            let (waiting, order) = (scans.clone(), order.clone());
            threads.push(std::thread::spawn(move || {
                let _guard = waiting.start_scan(extra).unwrap();
                order.send(turn).unwrap();
                std::thread::sleep(Duration::from_millis(100));
            }));
            std::thread::sleep(Duration::from_millis(150));
        }
        drop(held);
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(seen.try_iter().collect::<Vec<_>>(), [0, 1]);
    }

    #[test]
    fn a_scan_of_a_quiet_project_does_not_wait_behind_a_waiting_one() {
        let scans = RunningScans::default();
        let busy = ProjectId::new(1);
        let _first = scans.start_scan(busy).unwrap();
        let waiting = scans.clone();
        let _waiter = std::thread::spawn(move || waiting.start_scan(busy).map(drop));
        std::thread::sleep(Duration::from_millis(150));
        let quiet = scans.start_scan(ProjectId::new(2));
        assert!(
            quiet.is_ok(),
            "project 2 starts although a scan of project 1 waits"
        );
    }
}
