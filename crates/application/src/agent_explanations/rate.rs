//! The limit of calls that write explanations per minute and project (ADR 0292). The count is in
//! memory, like the one of the instructions; a refused call is not counted, so a flood does not
//! keep the window full.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, Timestamp};

use crate::consts::{AGENT_EXPLANATION_RATE_WINDOW_SECONDS, AGENT_EXPLANATION_WRITES_PER_MINUTE};
use crate::error::CodedError;

/// The write calls of the last minute in this process, per project.
#[derive(Debug, Default)]
pub struct WriteRate {
    calls: Mutex<HashMap<ProjectId, VecDeque<Timestamp>>>,
}

impl WriteRate {
    /// Counts a write call of `project` at `now` if the limit allows it.
    ///
    /// # Errors
    /// `XPL-505` if the project had too many write calls in the last minute.
    pub fn admit(&self, project: ProjectId, now: Timestamp) -> Result<(), CodedError> {
        let mut all = self.calls.lock().unwrap_or_else(PoisonError::into_inner);
        let calls = all.entry(project).or_default();
        while calls
            .front()
            .is_some_and(|at| now.0 - at.0 >= AGENT_EXPLANATION_RATE_WINDOW_SECONDS)
        {
            calls.pop_front();
        }
        if calls.len() >= AGENT_EXPLANATION_WRITES_PER_MINUTE {
            return Err(CodedError::new(ErrorCode::TooManyAgentExplanationWrites));
        }
        calls.push_back(now);
        Ok(())
    }
}
