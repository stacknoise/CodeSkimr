//! Shows the deletion of hidden snapshots after a scan (ADR 0179) in the list of background
//! processes (ADR 0123): without it the file of the project is written while the panel says
//! that nothing runs.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_application::activity::{Activity, JobHandle};
use codeskimr_domain::{JobKind, ProjectId};
use codeskimr_storage::{SqliteStore, SweepEvent, SweepObserver};

/// The observer that opens a row when a sweep starts and closes it when it ends.
fn observer(activity: Activity) -> SweepObserver {
    let open: Mutex<HashMap<ProjectId, JobHandle>> = Mutex::new(HashMap::new());
    Arc::new(move |project, event| {
        let mut open = open.lock().unwrap_or_else(PoisonError::into_inner);
        match event {
            SweepEvent::Started => {
                open.entry(project)
                    .or_insert_with(|| activity.begin(JobKind::Sweep, project, None));
            }
            SweepEvent::Ended(failure) => {
                if let Some(handle) = open.remove(&project) {
                    handle.finish(failure.map_or(Ok(()), Err));
                }
            }
        }
    })
}

/// Lets `store` report its sweeps to `activity`.
pub fn show_sweeps(store: &SqliteStore, activity: Activity) {
    store.observe_sweeps(observer(activity));
}

#[cfg(test)]
mod tests {
    use codeskimr_application::events::EventBus;
    use codeskimr_domain::JobStatus;

    use super::*;

    #[test]
    fn a_sweep_is_a_running_row_until_it_ends() {
        let activity = Activity::new(EventBus::new(), || 0);
        let seen = observer(activity.clone());
        let project = ProjectId::new(4);
        seen(project, SweepEvent::Started);
        seen(project, SweepEvent::Started);
        let rows = activity.list();
        assert_eq!(rows.len(), 1, "a second start opens no second row");
        assert_eq!(rows[0].kind, JobKind::Sweep);
        assert_eq!(rows[0].status, JobStatus::Running);
        assert!(!rows[0].cancelable);
        seen(project, SweepEvent::Ended(None));
        assert!(activity.list().iter().all(|row| !row.status.is_open()));
    }

    #[test]
    fn a_failed_sweep_ends_as_a_failed_row_with_its_code() {
        let activity = Activity::new(EventBus::new(), || 5);
        let seen = observer(activity.clone());
        let project = ProjectId::new(4);
        seen(project, SweepEvent::Started);
        seen(
            project,
            SweepEvent::Ended(Some(codeskimr_codes::ErrorCode::UnexpectedInternalError)),
        );
        let rows = activity.list();
        assert_eq!(rows.len(), 1, "a failure is never hidden as quick");
        assert_eq!(rows[0].status, JobStatus::Failed);
        assert_eq!(
            rows[0].code,
            Some(codeskimr_codes::ErrorCode::UnexpectedInternalError)
        );
    }
}
