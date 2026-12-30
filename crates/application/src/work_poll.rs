//! When a source of work is polled (ADR 0315): the interval, the wait after failures and the
//! stop after a refused login.

use std::time::Duration;

use codeskimr_codes::ErrorCode;

use crate::consts::{WORK_POLL_BACKOFF_FACTOR, WORK_POLL_BACKOFF_MAX_SECONDS};

/// The plan of the polls of one source: after each failure the wait doubles up to one hour, a
/// success brings it back to the interval of the setting, and a refused login stops the polling
/// until the person acts, so a remote with a credential is not asked every minute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PollPlan {
    interval: Duration,
    failures: u32,
    stopped: bool,
}

impl PollPlan {
    /// A plan with `work.poll_seconds` as the interval.
    #[must_use]
    pub const fn new(poll_seconds: u32) -> Self {
        Self {
            interval: Duration::from_secs(poll_seconds as u64),
            failures: 0,
            stopped: false,
        }
    }

    /// How long to wait before the next poll.
    #[must_use]
    pub fn delay(&self) -> Duration {
        let ceiling = Duration::from_secs(WORK_POLL_BACKOFF_MAX_SECONDS);
        let mut wait = self.interval;
        for _ in 0..self.failures {
            wait = wait.saturating_mul(WORK_POLL_BACKOFF_FACTOR);
            if wait >= ceiling {
                return ceiling;
            }
        }
        wait.min(ceiling)
    }

    /// Whether the polling waits for the person (a refused login).
    #[must_use]
    pub const fn is_stopped(&self) -> bool {
        self.stopped
    }

    /// Records a poll that worked.
    pub const fn succeeded(&mut self) {
        self.failures = 0;
    }

    /// Records a failed poll with the code of its failure.
    pub fn failed(&mut self, code: ErrorCode) {
        self.failures = self.failures.saturating_add(1);
        if refuses_login(code) {
            self.stopped = true;
        }
    }

    /// The person acted (a new credential, a new try): the polling goes on.
    pub const fn resume(&mut self) {
        self.stopped = false;
        self.failures = 0;
    }
}

/// Whether a failure says that the login was refused or is missing.
const fn refuses_login(code: ErrorCode) -> bool {
    matches!(
        code,
        ErrorCode::GitAuthRequired | ErrorCode::CredentialRejected
    )
}

/// Whether a source may be polled now: the area is switched on and the plan is not stopped.
/// With the area off, nothing is asked and nothing is written.
#[must_use]
pub const fn may_poll(enabled: bool, plan: &PollPlan) -> bool {
    enabled && !plan.is_stopped()
}

#[cfg(test)]
#[path = "work_poll_tests.rs"]
mod tests;
