//! The vocabulary of the job register (ADR 0120): what a scan of another process is called.

use crate::consts::{JOB_CANCELLED, JOB_FAILED, JOB_FINISHED, JOB_LOST, JOB_RUNNING};
use crate::vocabulary::{id_type, labeled_enum};

id_type!(
    /// Identifies a row of the job register.
    JobId
);

labeled_enum!(
    /// Where a job of the register stands.
    JobStatus {
        /// The process works on it and reported lately.
        Running => JOB_RUNNING,
        /// It ended with a snapshot, a new one or the newest one confirmed.
        Finished => JOB_FINISHED,
        /// A stage failed.
        Failed => JOB_FAILED,
        /// The user cancelled it; nothing was written.
        Cancelled => JOB_CANCELLED,
        /// Its process ended without closing it (a crash, a closed window, a power cut).
        Lost => JOB_LOST,
    }
);

impl JobStatus {
    /// Whether the job is still at work.
    #[must_use]
    pub const fn is_running(self) -> bool {
        matches!(self, Self::Running)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_running_is_running_and_labels_round_trip() {
        for status in JobStatus::ALL {
            assert_eq!(status.is_running(), *status == JobStatus::Running);
            assert_eq!(status.label().parse::<JobStatus>().unwrap(), *status);
        }
    }

    #[test]
    fn an_unknown_label_is_refused() {
        assert!("paused".parse::<JobStatus>().is_err());
    }
}
