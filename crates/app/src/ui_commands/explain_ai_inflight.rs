//! The requests to the AI provider that run now (ADR 0199).
//!
//! A request can take a minute or more. Someone who leaves the symbol and comes back, or a second
//! window, must not start the same request again while the first one runs: the provider would be
//! asked, and paid, twice. The list holds the key of the kept answer (so "the same text, provider,
//! model, level and language") and the time the request started, and nothing else.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::consts::{EXPLAIN_AI_MAX_PARALLEL, EXPLAIN_AI_PARTIAL_MAX_BYTES};

/// The requests that run, by the key of their answer.
#[derive(Debug, Default)]
pub struct AiInflight {
    running: Mutex<BTreeMap<String, Running>>,
}

/// One request that runs.
#[derive(Debug)]
struct Running {
    since: i64,
    text: String,
}

/// Why a request is not started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// The same request runs already, since this time (milliseconds since the Unix epoch).
    Running(i64),
    /// As many requests run as are allowed at once.
    Full,
}

/// Holds one running request; dropping it, however the request ends, takes it off the list.
#[derive(Debug)]
pub struct InflightGuard {
    list: Arc<AiInflight>,
    key: String,
}

impl AiInflight {
    /// When the request for `key` started, in milliseconds since the Unix epoch, if it runs.
    #[must_use]
    pub fn since(&self, key: &str) -> Option<i64> {
        self.lock().get(key).map(|running| running.since)
    }

    /// The text of the request for `key` that the provider has written so far, if it runs and
    /// has written any.
    #[must_use]
    pub fn partial(&self, key: &str) -> Option<String> {
        let text = self.lock().get(key)?.text.clone();
        (!text.is_empty()).then_some(text)
    }

    /// Takes over the text so far of the request for `key`, cut at a character boundary below
    /// `EXPLAIN_AI_PARTIAL_MAX_BYTES`.
    pub fn set_partial(&self, key: &str, text: &str) {
        if let Some(running) = self.lock().get_mut(key) {
            let end = text
                .char_indices()
                .map(|(start, letter)| start + letter.len_utf8())
                .take_while(|end| *end <= EXPLAIN_AI_PARTIAL_MAX_BYTES)
                .last()
                .unwrap_or_default();
            text.get(..end)
                .unwrap_or_default()
                .clone_into(&mut running.text);
        }
    }

    /// Takes the place of the request for `key` that starts at `now_ms`.
    ///
    /// # Errors
    /// The same request runs already ([`Refused::Running`], with its start time), or as many
    /// requests run as are allowed at once ([`Refused::Full`]): a request holds a worker of the
    /// server for as long as it waits, so a row of different symbols must not take them all.
    pub fn begin(self: &Arc<Self>, key: &str, now_ms: i64) -> Result<InflightGuard, Refused> {
        let mut running = self.lock();
        if let Some(running) = running.get(key) {
            return Err(Refused::Running(running.since));
        }
        if running.len() >= EXPLAIN_AI_MAX_PARALLEL {
            return Err(Refused::Full);
        }
        running.insert(
            key.to_owned(),
            Running {
                since: now_ms,
                text: String::new(),
            },
        );
        Ok(InflightGuard {
            list: Arc::clone(self),
            key: key.to_owned(),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Running>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for InflightGuard {
    fn drop(&mut self) {
        self.list.lock().remove(&self.key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_request_for_the_same_key_is_refused_until_the_first_ends() {
        let list = Arc::new(AiInflight::default());
        let first = list.begin("k", 10).unwrap();
        assert_eq!(list.since("k"), Some(10));
        assert_eq!(list.begin("k", 20).unwrap_err(), Refused::Running(10));
        assert!(list.begin("other", 20).is_ok());
        drop(first);
        assert_eq!(list.since("k"), None);
        assert!(list.begin("k", 30).is_ok());
    }

    #[test]
    fn the_text_so_far_is_kept_for_a_request_that_runs_and_is_cut_at_a_character() {
        let list = Arc::new(AiInflight::default());
        assert_eq!(list.partial("k"), None);
        let _first = list.begin("k", 1).unwrap();
        assert_eq!(list.partial("k"), None);
        list.set_partial("k", "It adds");
        assert_eq!(list.partial("k").as_deref(), Some("It adds"));
        list.set_partial("k", &"é".repeat(EXPLAIN_AI_PARTIAL_MAX_BYTES));
        assert!(list.partial("k").unwrap().len() <= EXPLAIN_AI_PARTIAL_MAX_BYTES);
        list.set_partial("gone", "ignored");
        assert_eq!(list.partial("gone"), None);
    }

    #[test]
    fn no_more_requests_than_allowed_run_at_once_and_a_finished_one_makes_room() {
        let list = Arc::new(AiInflight::default());
        let held: Vec<_> = (0..EXPLAIN_AI_MAX_PARALLEL)
            .map(|number| list.begin(&format!("k{number}"), 1).unwrap())
            .collect();
        assert_eq!(list.begin("more", 2).unwrap_err(), Refused::Full);
        drop(held);
        assert!(list.begin("more", 3).is_ok());
    }
}
