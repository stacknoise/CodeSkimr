//! The requests to the AI provider that run now (ADR 0199).
//!
//! A request can take a minute or more. Someone who leaves the symbol and comes back, or a second
//! window, must not start the same request again while the first one runs: the provider would be
//! asked, and paid, twice. The list holds the key of the kept answer (so "the same text, provider,
//! model, level and language") and the time the request started, and nothing else.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::consts::EXPLAIN_AI_MAX_PARALLEL;

/// The requests that run, by the key of their answer.
#[derive(Debug, Default)]
pub struct AiInflight {
    running: Mutex<BTreeMap<String, i64>>,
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
        self.lock().get(key).copied()
    }

    /// Takes the place of the request for `key` that starts at `now_ms`.
    ///
    /// # Errors
    /// The same request runs already ([`Refused::Running`], with its start time), or as many
    /// requests run as are allowed at once ([`Refused::Full`]): a request holds a worker of the
    /// server for as long as it waits, so a row of different symbols must not take them all.
    pub fn begin(self: &Arc<Self>, key: &str, now_ms: i64) -> Result<InflightGuard, Refused> {
        let mut running = self.lock();
        if let Some(started) = running.get(key) {
            return Err(Refused::Running(*started));
        }
        if running.len() >= EXPLAIN_AI_MAX_PARALLEL {
            return Err(Refused::Full);
        }
        running.insert(key.to_owned(), now_ms);
        Ok(InflightGuard {
            list: Arc::clone(self),
            key: key.to_owned(),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, i64>> {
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
