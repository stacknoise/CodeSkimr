//! Which projects are being scanned right now.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use codeskimr_application::activity::{Activity, JobHandle};
use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{JobLimits, JobRegister, ProjectScanner, Rescanned};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{JobKind, Principal, ProjectId, ScanOrigin};

use crate::consts::{IDLE_POLL, MAX_PARALLEL_SCANS, REGISTER_HANDLE_NAME};
use crate::job_mirror::{now_ms, process_owner};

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

    /// Like [`RunningScans::start`], and the scan shows in the list of jobs (ADR 0123).
    ///
    /// # Errors
    /// The same as `start`.
    pub fn start_scan(&self, project: ProjectId) -> Result<ScanGuard, CodedError> {
        let mut guard = self.start(project)?;
        guard.job = self
            .activity_list()
            .map(|activity| activity.begin(JobKind::Scan, project, None));
        Ok(guard)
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

/// A scanner that lets one scan per project run at a time, sharing the lock with the UI: a
/// second `rescan` of a project that is being scanned is `PRJ-302`.
pub struct ExclusiveScans {
    inner: Box<dyn ProjectScanner>,
    running: RunningScans,
}

impl ExclusiveScans {
    /// Wraps `inner`; `running` is the lock the UI commands use too.
    pub fn new(inner: impl ProjectScanner + 'static, running: RunningScans) -> Self {
        Self {
            inner: Box::new(inner),
            running,
        }
    }
}

impl ProjectScanner for ExclusiveScans {
    fn rescan_paths(
        &self,
        principal: &Principal,
        project: ProjectId,
        paths: &[String],
    ) -> Result<Rescanned, CodedError> {
        let _scanning = self.running.start(project)?;
        self.inner.rescan_paths(principal, project, paths)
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
    fn a_rescan_is_refused_while_the_project_is_scanned_elsewhere() {
        let running = RunningScans::default();
        let exclusive = ExclusiveScans::new(Scanner, running.clone());
        let id = ProjectId::new(7);
        let principal = crate::principal::remote_client();
        let scanning = running.start(id).unwrap();
        assert_eq!(
            exclusive.rescan(&principal, id).unwrap_err().code(),
            ErrorCode::SnapshotInProgress
        );
        drop(scanning);
        // The scan itself runs (here: ends cancelled) and releases the project afterwards.
        assert_eq!(
            exclusive.rescan(&principal, id).unwrap_err().code(),
            ErrorCode::ScanCancelled
        );
        assert!(!running.is_running(id));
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
}
