//! The limit of writes per minute (ADR 0153). One author name has a limit, and all agents together
//! have one, because a name is free text: whoever invents a new name for every call still
//! meets the limit of all.

use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::Timestamp;

use super::InstructionLimits;
use crate::consts::INSTRUCTION_RATE_WINDOW_SECONDS;
use crate::error::CodedError;

/// The writes of the last minute in this process.
#[derive(Debug, Default)]
pub struct WriteRate {
    writes: Mutex<VecDeque<(Timestamp, String)>>,
}

impl WriteRate {
    /// Counts a write of `author` at `now` if the limits allow it.
    ///
    /// # Errors
    /// `INS-502` if the author or all agents together wrote too much in the last minute; the
    /// write is not counted then, so a flood does not keep the window full.
    pub fn admit(
        &self,
        (now, author): (Timestamp, &str),
        limits: &InstructionLimits,
    ) -> Result<(), CodedError> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        while writes
            .front()
            .is_some_and(|(at, _)| now.0 - at.0 >= INSTRUCTION_RATE_WINDOW_SECONDS)
        {
            writes.pop_front();
        }
        let own = writes.iter().filter(|(_, name)| name == author).count();
        if own >= limits.writes_per_minute as usize
            || writes.len() >= limits.writes_per_minute_all as usize
        {
            return Err(CodedError::new(ErrorCode::InstructionTooManyWrites));
        }
        writes.push_back((now, author.to_owned()));
        Ok(())
    }
}
