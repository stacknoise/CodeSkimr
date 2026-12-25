//! The command that reads the Git history of a project into its database, as a background job
//! (ADR 0263, package 2b).
//!
//! The reading runs on a thread of its own and shows as a row in the list of background
//! processes, which can be stopped. It reads the whole depth every time and stores only what is
//! new. A reading that stopped at a limit ends as `PRJ-116`, so the history is never taken for
//! complete. Nothing a commit holds (an address, a name, a subject) is logged or put in an answer.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use codeskimr_application::access;
use codeskimr_application::activity::{Activity, JobHandle};
use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    Clock, GitHistoryReader, GitHistoryStore, HistoryRead, ProjectRepository,
};
use codeskimr_application::registry::{Command, CommandDescriptor, Request, UiProof};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{GitHistorySettings, JobKind, Permission, ProjectId};
use serde::Serialize;

use crate::consts::{
    GIT_HISTORY_IMPORT, GIT_HISTORY_IMPORT_DESCRIPTION, GIT_HISTORY_IMPORT_TITLE,
    GIT_IMPORT_MONTH_SECONDS, GIT_IMPORT_THREAD_NAME, LOG_GIT_IMPORT_DONE, LOG_GIT_IMPORT_ENDED,
};
use crate::git_history::GitHistoryProject;

/// What the command reads and writes, and the projects whose history is being read.
pub struct GitImportPorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The settings and the stored history.
    pub store: Arc<dyn GitHistoryStore>,
    /// The reader of the repository of a project, which masks secrets.
    pub reader: Arc<dyn GitHistoryReader>,
    /// The list of background processes.
    pub activity: Activity,
    /// The time, to count the depth back from now.
    pub clock: Arc<dyn Clock>,
    /// The projects whose history is read just now: at most one reading each.
    pub running: Arc<Running>,
}

/// The projects whose history is read just now.
#[derive(Default)]
pub struct Running(Mutex<HashSet<ProjectId>>);

/// The place of a project in [`Running`]; it is given back when the value is dropped, so a reading
/// that panics or never starts does not lock the project until the next start of the program.
pub(crate) struct Slot {
    running: Arc<Running>,
    project: ProjectId,
}

impl Running {
    /// Takes the place of the project, or `None` if it is taken.
    pub(crate) fn take(self: &Arc<Self>, project: ProjectId) -> Option<Slot> {
        let first = self.places().insert(project);
        first.then(|| Slot {
            running: Arc::clone(self),
            project,
        })
    }

    fn places(&self) -> std::sync::MutexGuard<'_, HashSet<ProjectId>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.running.places().remove(&self.project);
    }
}

/// The answer of `git_history.import`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GitImportStarted {
    /// `false` if the history of the project was being read already.
    pub started: bool,
}

/// Starts the reading of the Git history of a project.
pub struct GitHistoryImport {
    /// What it works with.
    pub ports: Arc<GitImportPorts>,
}

/// The input is the project, like the other commands of the history.
type Input = GitHistoryProject;

impl Command for GitHistoryImport {
    type Input = Input;
    type Output = GitImportStarted;

    /// The reading stores personal data: only the screen starts it (ADR 0263, 12 d).
    const UI_PROOF: UiProof = UiProof::Required;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        read_only: false,
        permission: Permission::Manage,
        ..crate::diff_descriptor(
            GIT_HISTORY_IMPORT,
            GIT_HISTORY_IMPORT_TITLE,
            GIT_HISTORY_IMPORT_DESCRIPTION,
        )
    };

    /// # Errors
    /// `AUTH-401` without the right to manage, `PRJ-201` for an unknown project, `PRJ-115` if the
    /// history of the project is off.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitImportStarted, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let project = ProjectId::new(request.input.project);
        self.ports.projects.project(project)?;
        let settings = enabled(self.ports.store.git_settings(project)?)?;
        Ok(GitImportStarted {
            started: launch(&self.ports, project, &settings),
        })
    }
}

/// The settings if the history is on, else `PRJ-115`.
fn enabled(settings: GitHistorySettings) -> Result<GitHistorySettings, CodedError> {
    if settings.enabled {
        Ok(settings)
    } else {
        Err(CodedError::new(ErrorCode::GitHistoryOff))
    }
}

/// The oldest commit time that is read: the depth back from now, or the beginning of time.
pub(crate) fn cutoff(settings: &GitHistorySettings, now: i64) -> i64 {
    settings
        .depth_months
        .map_or(0, |months| {
            now - i64::from(months) * GIT_IMPORT_MONTH_SECONDS
        })
        .max(0)
}

/// Takes the place of the project and starts the thread; `false` if the project has its place
/// or the thread did not start.
fn launch(ports: &Arc<GitImportPorts>, project: ProjectId, settings: &GitHistorySettings) -> bool {
    let Some(slot) = ports.running.take(project) else {
        return false;
    };
    let since = cutoff(settings, ports.clock.now().0);
    let token = CancelToken::new();
    let handle = ports
        .activity
        .begin(JobKind::GitImport, project, Some(token.clone()));
    let worker = Arc::clone(ports);
    thread::Builder::new()
        .name(GIT_IMPORT_THREAD_NAME.to_owned())
        .spawn(move || {
            let _slot = slot;
            run(
                (worker.reader.as_ref(), worker.store.as_ref()),
                (project, since),
                &token,
                handle,
            );
        })
        .is_ok()
}

/// Reads the history and stores it batch by batch; closes the row of the job with the outcome.
pub(crate) fn run(
    (reader, store): (&dyn GitHistoryReader, &dyn GitHistoryStore),
    (project, since): (ProjectId, i64),
    token: &CancelToken,
    handle: JobHandle,
) {
    let mut stored: u64 = 0;
    let outcome = reader.read(project, since, &mut |batch| {
        if token.is_cancelled() {
            return Err(CodedError::new(ErrorCode::JobCancelled));
        }
        stored += store.import_git_commits(project, &batch)?;
        handle.step(u32::try_from(stored).unwrap_or(u32::MAX), 0);
        Ok(())
    });
    let result = match outcome {
        Ok(HistoryRead::Complete) => Ok(()),
        Ok(HistoryRead::Truncated) => Err(ErrorCode::GitHistoryIncomplete),
        Err(error) => Err(error.code()),
    };
    tracing::info!(
        event = LOG_GIT_IMPORT_ENDED,
        project = project.get(),
        stored,
        ended = result.err().map_or(LOG_GIT_IMPORT_DONE, ErrorCode::id)
    );
    handle.finish(result);
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

    use codeskimr_application::events::EventBus;
    use codeskimr_domain::{CommitHash, GitCommitRead, GitHistoryCounts, JobStatus};

    use super::*;

    const PROJECT: ProjectId = ProjectId::new(3);

    /// A reader that hands over two batches of two commits and ends as `end`.
    struct Reader(Result<HistoryRead, ErrorCode>);

    fn commit(number: u8) -> GitCommitRead {
        GitCommitRead {
            hash: CommitHash::new(format!("{number:040x}")).unwrap(),
            committed: 1,
            author_email: String::new(),
            author_name: String::new(),
            subject: String::new(),
            files: Vec::new(),
        }
    }

    impl GitHistoryReader for Reader {
        fn read(
            &self,
            _: ProjectId,
            _: i64,
            sink: &mut dyn FnMut(Vec<GitCommitRead>) -> Result<(), CodedError>,
        ) -> Result<HistoryRead, CodedError> {
            sink(vec![commit(1), commit(2)])?;
            sink(vec![commit(3), commit(4)])?;
            self.0.map_err(CodedError::new)
        }
    }

    /// The three queries of a store that holds nothing, for the fakes of this module.
    macro_rules! no_queries {
        () => {
            fn git_ticket_settings(
                &self,
                _: ProjectId,
            ) -> Result<codeskimr_domain::GitTicketSettings, CodedError> {
                Ok(codeskimr_domain::GitTicketSettings::default())
            }
            fn store_git_ticket_settings(
                &self,
                _: ProjectId,
                _: &codeskimr_domain::GitTicketSettings,
            ) -> Result<(), CodedError> {
                Ok(())
            }
            fn git_file_commits(
                &self,
                _: ProjectId,
                _: &str,
                _: u32,
            ) -> Result<Vec<codeskimr_domain::StoredFileCommit>, CodedError> {
                Ok(Vec::new())
            }
            fn git_tickets(
                &self,
                _: ProjectId,
                _: u32,
                _: Option<u32>,
            ) -> Result<Vec<codeskimr_domain::StoredTicket>, CodedError> {
                Ok(Vec::new())
            }
            fn git_commits_without_ticket(&self, _: ProjectId) -> Result<u64, CodedError> {
                Ok(u64::default())
            }
            fn git_ticket_commits(
                &self,
                _: ProjectId,
                _: &str,
                _: u32,
            ) -> Result<Vec<codeskimr_domain::StoredCommit>, CodedError> {
                Ok(Vec::new())
            }
            fn git_ticket_ranges(
                &self,
                _: ProjectId,
                _: &str,
                _: u32,
            ) -> Result<Vec<codeskimr_domain::StoredTicketRanges>, CodedError> {
                Ok(Vec::new())
            }
            fn git_hotspots(
                &self,
                _: ProjectId,
                _: i64,
                _: u32,
                _: Option<&codeskimr_domain::LanguageId>,
            ) -> Result<codeskimr_application::ports::Hotspots, CodedError> {
                Ok(codeskimr_application::ports::Hotspots::default())
            }
            fn git_commit_changes(
                &self,
                _: ProjectId,
                _: i64,
                _: Option<&codeskimr_domain::LanguageId>,
                _: u32,
            ) -> Result<codeskimr_application::ports::GitCommitChanges, CodedError> {
                Ok(codeskimr_application::ports::GitCommitChanges::default())
            }
            fn store_git_blame(
                &self,
                _: ProjectId,
                _: &str,
                _: &codeskimr_domain::GitBlameRead,
                _: i64,
            ) -> Result<(), CodedError> {
                Ok(())
            }
            fn git_blame(
                &self,
                _: ProjectId,
                _: &str,
            ) -> Result<Option<codeskimr_domain::StoredBlame>, CodedError> {
                Ok(None)
            }
            fn store_git_knowledge(
                &self,
                _: ProjectId,
                _: &codeskimr_domain::KnowledgeRead,
                _: i64,
            ) -> Result<(), CodedError> {
                Ok(())
            }
            fn git_knowledge(
                &self,
                _: ProjectId,
            ) -> Result<Option<codeskimr_domain::StoredKnowledge>, CodedError> {
                Ok(None)
            }
        };
    }

    /// A store that counts the commits it is given.
    #[derive(Default)]
    struct Counting(AtomicU64);

    impl GitHistoryStore for Counting {
        fn git_settings(&self, _: ProjectId) -> Result<GitHistorySettings, CodedError> {
            Ok(GitHistorySettings::default())
        }
        fn store_git_settings(
            &self,
            _: ProjectId,
            _: &GitHistorySettings,
        ) -> Result<(), CodedError> {
            Ok(())
        }
        fn git_counts(&self, _: ProjectId) -> Result<GitHistoryCounts, CodedError> {
            Ok(GitHistoryCounts::default())
        }
        fn clear_git_history(&self, _: ProjectId) -> Result<GitHistoryCounts, CodedError> {
            Ok(GitHistoryCounts::default())
        }
        fn import_git_commits(
            &self,
            _: ProjectId,
            commits: &[GitCommitRead],
        ) -> Result<u64, CodedError> {
            let added = u64::try_from(commits.len()).unwrap_or_default();
            self.0.fetch_add(added, Ordering::SeqCst);
            Ok(added)
        }
        no_queries!();
    }

    /// A clock that goes on by ten seconds at every look, so that no job is quick enough to be
    /// left out of the list.
    fn ticking() -> i64 {
        static NOW: AtomicI64 = AtomicI64::new(0);
        NOW.fetch_add(10_000, Ordering::SeqCst)
    }

    /// Runs one reading and gives the row it left and the number of commits that were stored.
    fn ran(
        reader: &Reader,
        token: &CancelToken,
    ) -> (codeskimr_application::activity::ActivityRow, u64) {
        let activity = Activity::new(EventBus::new(), ticking);
        let store = Counting::default();
        let handle = activity.begin(JobKind::GitImport, PROJECT, Some(token.clone()));
        run((reader, &store), (PROJECT, 0), token, handle);
        let rows = activity.list();
        assert_eq!(rows.len(), 1);
        (rows[0].clone(), store.0.load(Ordering::SeqCst))
    }

    #[test]
    fn a_complete_reading_stores_every_batch_and_ends_as_finished() {
        let (row, stored) = ran(&Reader(Ok(HistoryRead::Complete)), &CancelToken::new());
        assert_eq!(stored, 4);
        assert_eq!(row.status, JobStatus::Finished);
        assert_eq!(row.done, 4);
    }

    #[test]
    fn a_reading_that_stopped_at_a_limit_is_never_shown_as_complete() {
        let (row, stored) = ran(&Reader(Ok(HistoryRead::Truncated)), &CancelToken::new());
        assert_eq!(stored, 4, "what was read is kept");
        assert_eq!(row.status, JobStatus::Failed);
        assert_eq!(row.code, Some(ErrorCode::GitHistoryIncomplete));
    }

    #[test]
    fn a_stop_by_the_user_ends_the_reading_before_the_next_batch_is_stored() {
        let token = CancelToken::new();
        token.cancel();
        let (row, stored) = ran(&Reader(Ok(HistoryRead::Complete)), &token);
        assert_eq!(stored, 0);
        assert_eq!(row.status, JobStatus::Cancelled);
    }

    #[test]
    fn a_failure_of_the_reader_is_the_code_of_the_row() {
        let (row, _) = ran(
            &Reader(Err(ErrorCode::ProjectSourceInvalid)),
            &CancelToken::new(),
        );
        assert_eq!(row.status, JobStatus::Failed);
        assert_eq!(row.code, Some(ErrorCode::ProjectSourceInvalid));
    }

    #[test]
    fn a_project_has_one_place_and_gives_it_back_even_after_a_panic() {
        let running = Arc::new(Running::default());
        let slot = running.take(PROJECT).expect("free");
        assert!(running.take(PROJECT).is_none(), "taken");
        assert!(running.take(ProjectId::new(4)).is_some(), "another project");
        drop(slot);
        let again = Arc::clone(&running);
        let panicked = std::panic::catch_unwind(move || {
            let _slot = again.take(PROJECT).expect("free again");
            panic!("the reading failed");
        });
        assert!(panicked.is_err());
        assert!(running.take(PROJECT).is_some(), "given back by the unwind");
    }

    #[test]
    fn the_command_needs_the_proof_of_the_screen_and_the_right_to_manage() {
        assert!(matches!(GitHistoryImport::UI_PROOF, UiProof::Required));
        assert_eq!(GitHistoryImport::DESCRIPTOR.permission, Permission::Manage);
    }

    #[test]
    fn a_project_with_the_history_off_is_refused_with_prj_115() {
        let off = GitHistorySettings::default();
        assert!(!off.enabled);
        let refused = enabled(off).err().map(|error| error.code());
        assert_eq!(refused, Some(ErrorCode::GitHistoryOff));
        let on = GitHistorySettings {
            enabled: true,
            ..GitHistorySettings::default()
        };
        assert!(enabled(on).is_ok());
    }

    #[test]
    fn the_depth_counts_back_from_now_and_all_of_the_history_starts_at_the_beginning() {
        let months = |depth| GitHistorySettings {
            depth_months: depth,
            ..GitHistorySettings::default()
        };
        let now = 100 * GIT_IMPORT_MONTH_SECONDS;
        assert_eq!(
            cutoff(&months(Some(12)), now),
            88 * GIT_IMPORT_MONTH_SECONDS
        );
        assert_eq!(cutoff(&months(None), now), 0);
        assert_eq!(cutoff(&months(Some(600)), 1), 0, "never before the epoch");
    }
}
