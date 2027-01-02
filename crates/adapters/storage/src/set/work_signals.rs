//! The signals between the timer of the work of agents and its commands (ADR 0315), kept in
//! `instruction_state` of the catalog so that every process sees the same ones.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{WorkNotable, WorkSignals};
use codeskimr_domain::{CommitHash, ProjectId, WorkId};

use super::SqliteStore;
use super::consts::{
    WORK_KEY_FOLLOW, WORK_KEY_FORK_APPROX, WORK_KEY_NOTABLE, WORK_KEY_RESUME, WORK_KEY_SEEN,
    WORK_KEY_STOPPED, WORK_NOTABLE_SEPARATOR, WORK_SIGNAL_OFF, WORK_SIGNAL_ON,
};

/// The stored text of a flag.
const fn label(on: bool) -> &'static str {
    if on { WORK_SIGNAL_ON } else { WORK_SIGNAL_OFF }
}

impl SqliteStore {
    fn signal(&self, project: ProjectId, key: &str) -> Result<bool, CodedError> {
        let stored = self.registry.state_label(project, key)?;
        Ok(stored.as_deref() == Some(WORK_SIGNAL_ON))
    }

    fn set_signal(&self, project: ProjectId, key: &str, on: bool) -> Result<(), CodedError> {
        self.registry
            .set_state_label(project, key, label(on))
            .map_err(CodedError::from)
    }
}

impl WorkSignals for SqliteStore {
    fn request_resume(&self, project: ProjectId) -> Result<(), CodedError> {
        self.set_signal(project, WORK_KEY_RESUME, true)
    }

    fn take_resume(&self, project: ProjectId) -> Result<bool, CodedError> {
        let asked = self.signal(project, WORK_KEY_RESUME)?;
        if asked {
            self.set_signal(project, WORK_KEY_RESUME, false)?;
        }
        Ok(asked)
    }

    fn is_followed(&self, project: ProjectId) -> Result<bool, CodedError> {
        self.signal(project, WORK_KEY_FOLLOW)
    }

    fn set_followed(&self, project: ProjectId, on: bool) -> Result<(), CodedError> {
        self.set_signal(project, WORK_KEY_FOLLOW, on)
    }

    fn seen_commit(
        &self,
        project: ProjectId,
        work: WorkId,
    ) -> Result<Option<CommitHash>, CodedError> {
        let key = format!("{WORK_KEY_SEEN}{work}");
        let stored = self.registry.state_label(project, &key)?;
        Ok(stored.and_then(|text| CommitHash::new(text).ok()))
    }

    fn set_seen_commit(
        &self,
        project: ProjectId,
        work: WorkId,
        commit: &CommitHash,
    ) -> Result<(), CodedError> {
        let key = format!("{WORK_KEY_SEEN}{work}");
        self.registry
            .set_state_label(project, &key, commit.as_str())
            .map_err(CodedError::from)
    }

    fn fork_approximate(&self, project: ProjectId, work: WorkId) -> Result<bool, CodedError> {
        self.signal(project, &format!("{WORK_KEY_FORK_APPROX}{work}"))
    }

    fn set_fork_approximate(
        &self,
        project: ProjectId,
        work: WorkId,
        approximate: bool,
    ) -> Result<(), CodedError> {
        self.set_signal(
            project,
            &format!("{WORK_KEY_FORK_APPROX}{work}"),
            approximate,
        )
    }

    fn forget_marks(&self, project: ProjectId, work: WorkId) -> Result<(), CodedError> {
        for start in [WORK_KEY_SEEN, WORK_KEY_NOTABLE, WORK_KEY_FORK_APPROX] {
            self.registry
                .delete_state(project, &format!("{start}{work}"))
                .map_err(CodedError::from)?;
        }
        Ok(())
    }

    fn set_stopped(&self, project: ProjectId, stopped: bool) -> Result<(), CodedError> {
        self.set_signal(project, WORK_KEY_STOPPED, stopped)
    }

    fn is_stopped(&self, project: ProjectId) -> Result<bool, CodedError> {
        self.signal(project, WORK_KEY_STOPPED)
    }

    fn notable(&self, project: ProjectId, work: WorkId) -> Result<Option<WorkNotable>, CodedError> {
        let key = format!("{WORK_KEY_NOTABLE}{work}");
        let stored = self.registry.state_label(project, &key)?;
        Ok(stored.and_then(|text| parse_notable(&text)))
    }

    fn set_notable(
        &self,
        project: ProjectId,
        work: WorkId,
        notable: &WorkNotable,
    ) -> Result<(), CodedError> {
        let key = format!("{WORK_KEY_NOTABLE}{work}");
        let text = [
            notable.commit.as_str(),
            &notable.high.to_string(),
            &notable.layer_breaks.to_string(),
            &notable.changed_again.to_string(),
        ]
        .join(WORK_NOTABLE_SEPARATOR);
        self.registry
            .set_state_label(project, &key, &text)
            .map_err(CodedError::from)
    }
}

/// Reads what `set_notable` wrote: the commit, the high ones, the layer breaks and the items changed again, apart by
/// `WORK_NOTABLE_SEPARATOR`; text that does not fit is no value.
fn parse_notable(text: &str) -> Option<WorkNotable> {
    let mut parts = text.split(WORK_NOTABLE_SEPARATOR);
    let commit = CommitHash::new(parts.next()?).ok()?;
    let high = parts.next()?.parse().ok()?;
    let layer_breaks = parts.next()?.parse().ok()?;
    let changed_again = parts.next()?.parse().ok()?;
    parts.next().is_none().then_some(WorkNotable {
        commit,
        high,
        layer_breaks,
        changed_again,
    })
}
