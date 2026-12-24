//! The vocabulary of the job register (ADR 0120): what a scan of another process is called.

use std::fmt;
use std::str::FromStr;

use crate::consts::{
    JOB_CANCELLED, JOB_FAILED, JOB_FINISHED, JOB_KIND_AI_EXPLAIN, JOB_KIND_AI_REVIEW,
    JOB_KIND_COMPACT, JOB_KIND_EXPORT, JOB_KIND_GIT_IMPORT, JOB_KIND_GIT_KNOWLEDGE,
    JOB_KIND_LEVEL2, JOB_KIND_RULES, JOB_KIND_SCAN, JOB_KIND_STATS, JOB_KIND_SWEEP, JOB_LOST,
    JOB_REF_REGISTER, JOB_REF_SERVER, JOB_REF_ZERO, JOB_REF_ZERO_DIGIT, JOB_RUNNING, JOB_SKIPPED,
    JOB_WAITING,
};
use crate::error::ModelError;
use crate::vocabulary::{id_type, labeled_enum};

id_type!(
    /// Identifies a row of the job register.
    JobId
);

labeled_enum!(
    /// Where a job of the register stands.
    JobStatus {
        /// It is queued and has not started. Nothing sets it yet (ADR 0123).
        Waiting => JOB_WAITING,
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
        /// It did not start, for a reason (stage 2 that was refused, ADR 0123).
        Skipped => JOB_SKIPPED,
    }
);

impl JobStatus {
    /// Whether the job is still at work.
    #[must_use]
    pub const fn is_running(self) -> bool {
        matches!(self, Self::Running)
    }

    /// Whether the job has not ended: it waits or it runs.
    #[must_use]
    pub const fn is_open(self) -> bool {
        matches!(self, Self::Waiting | Self::Running)
    }
}

labeled_enum!(
    /// What a job does (ADR 0123).
    JobKind {
        /// A scan of a project.
        Scan => JOB_KIND_SCAN,
        /// A run of stage 2 for a project.
        Level2 => JOB_KIND_LEVEL2,
        /// A query of the statistics.
        Stats => JOB_KIND_STATS,
        /// An export of a project as one HTML page.
        Export => JOB_KIND_EXPORT,
        /// A judgement of the architecture rules of a project against its newest scan.
        Rules => JOB_KIND_RULES,
        /// A shrinking of the file of a project in the console, which frees the space of removed scans.
        Compact => JOB_KIND_COMPACT,
        /// The deletion of the snapshots that a scan hid, after its commit (ADR 0179).
        Sweep => JOB_KIND_SWEEP,
        /// A request to the AI provider that explains one symbol (ADR 0199).
        AiExplain => JOB_KIND_AI_EXPLAIN,
        /// A request to the AI provider that reviews the code of a symbol or a module (ADR 0257).
        AiReview => JOB_KIND_AI_REVIEW,
        /// The reading of the Git history of a project into its database (ADR 0263).
        GitImport => JOB_KIND_GIT_IMPORT,
        /// The reading of the knowledge distribution per module by blame (ADR 0263, package 5).
        GitKnowledge => JOB_KIND_GIT_KNOWLEDGE,
    }
);

/// Where the row of a job lives: in the job register of the catalog (a scan of another process,
/// ADR 0120) or in the memory of the server (ADR 0123).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum JobRef {
    /// A row of the job register.
    Register(JobId),
    /// A row of the list of the server process.
    Server(u64),
}

impl fmt::Display for JobRef {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Register(id) => write!(formatter, "{JOB_REF_REGISTER}{}", id.get()),
            Self::Server(number) => write!(formatter, "{JOB_REF_SERVER}{number}"),
        }
    }
}

impl FromStr for JobRef {
    type Err = ModelError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut chars = text.chars();
        let prefix = chars.next().ok_or(ModelError::UnknownLabel)?;
        let digits = chars.as_str();
        // Only the form that `Display` writes: no sign and no leading zero.
        let plain = digits.bytes().all(|byte| byte.is_ascii_digit())
            && (digits == JOB_REF_ZERO || !digits.starts_with(JOB_REF_ZERO_DIGIT));
        let number: u64 = digits
            .parse()
            .ok()
            .filter(|_| plain)
            .ok_or(ModelError::UnknownLabel)?;
        match prefix {
            JOB_REF_REGISTER => Ok(Self::Register(JobId::new(number))),
            JOB_REF_SERVER => Ok(Self::Server(number)),
            _ => Err(ModelError::UnknownLabel),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_job_ref_is_read_only_in_the_form_it_is_written() {
        for text in ["+5", "r+5", "r007", "r-1", "r", "", "x1", "r1 "] {
            assert!(text.parse::<JobRef>().is_err(), "{text}");
        }
        assert_eq!("r0".parse::<JobRef>().unwrap().to_string(), "r0");
        assert_eq!("s12".parse::<JobRef>().unwrap().to_string(), "s12");
    }

    #[test]
    fn only_running_is_running_and_labels_round_trip() {
        for status in JobStatus::ALL {
            assert_eq!(status.is_running(), *status == JobStatus::Running);
            assert_eq!(
                status.is_open(),
                matches!(status, JobStatus::Waiting | JobStatus::Running)
            );
            assert_eq!(status.label().parse::<JobStatus>().unwrap(), *status);
        }
    }

    #[test]
    fn an_unknown_label_is_refused() {
        assert!("paused".parse::<JobStatus>().is_err());
    }

    #[test]
    fn the_id_of_a_job_names_its_source_and_round_trips() {
        for reference in [JobRef::Register(JobId::new(7)), JobRef::Server(12)] {
            assert_eq!(reference.to_string().parse::<JobRef>().unwrap(), reference);
        }
        assert_eq!(JobRef::Register(JobId::new(7)).to_string(), "r7");
        assert_eq!(JobRef::Server(12).to_string(), "s12");
        for bad in ["", "7", "x7", "r", "rr", "s-1", "r7 "] {
            assert!(bad.parse::<JobRef>().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_kinds_have_labels_that_round_trip() {
        for kind in JobKind::ALL {
            assert_eq!(kind.label().parse::<JobKind>().unwrap(), *kind);
        }
    }
}
