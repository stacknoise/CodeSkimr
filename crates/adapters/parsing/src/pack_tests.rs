use std::thread;

use super::{compiling, joined};
use crate::error::ParsingError;

#[test]
fn a_query_compiled_on_a_thread_is_joined() {
    let value = thread::scope(|scope| joined(compiling(scope, || Ok(7)), "pack"));
    assert_eq!(value.ok(), Some(7));
}

#[test]
fn a_query_that_found_no_thread_is_taken_as_it_was_compiled_here() {
    // The result of the fallback on the current thread reaches the caller unchanged, a value
    // as well as an error.
    assert_eq!(joined(Err(Ok(3)), "pack").ok(), Some(3));
    let failed: Result<u32, ParsingError> = Err(ParsingError::invalid("pack", "broken".to_owned()));
    assert!(joined::<u32>(Err(failed), "pack").is_err());
}

#[test]
fn a_panicking_compile_is_an_invalid_pack() {
    let result: Result<u32, ParsingError> =
        thread::scope(|scope| joined(compiling(scope, || panic!("boom")), "pack"));
    assert!(result.is_err());
}
