//! Tests of the wait for a listing (ADR 0315; tests only).

use std::sync::mpsc;
use std::time::Duration;

use codeskimr_application::cancel::CancelToken;
use codeskimr_codes::{Coded, ErrorCode};

use super::wait_for;
use crate::error::SourceError;

const SHORT: Duration = Duration::from_millis(50);

#[test]
fn a_read_that_never_answers_ends_at_the_time_limit() {
    let (_sender, receiver) = mpsc::channel::<Result<u8, SourceError>>();
    let error = wait_for(&receiver, &CancelToken::new(), SHORT).unwrap_err();
    assert_eq!(error.code(), ErrorCode::WorkFetchOverLimit);
}

#[test]
fn a_raised_cancel_ends_the_wait() {
    let (_sender, receiver) = mpsc::channel::<Result<u8, SourceError>>();
    let cancel = CancelToken::new();
    cancel.cancel();
    let error = wait_for(&receiver, &cancel, Duration::from_secs(60)).unwrap_err();
    assert_eq!(error.code(), ErrorCode::GitFetchFailed);
}

#[test]
fn an_answer_is_handed_on() {
    let (sender, receiver) = mpsc::channel::<Result<u8, SourceError>>();
    sender.send(Ok(7)).unwrap();
    assert_eq!(wait_for(&receiver, &CancelToken::new(), SHORT).unwrap(), 7);
}
