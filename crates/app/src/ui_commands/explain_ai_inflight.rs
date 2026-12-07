//! The requests to the AI provider that run now (ADR 0199).
//!
//! A request can take a minute or more. Someone who leaves the symbol and comes back, or a second
//! window, must not start the same request again while the first one runs: the provider would be
//! asked, and paid, twice. The list holds the key of the kept answer (so "the same text, provider,
//! model, level and language") and the time the request started, and nothing else.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

/// The requests that run, by the key of their answer.
#[derive(Debug, Default)]
pub struct AiInflight {
    running: Mutex<BTreeMap<String, i64>>,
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
    /// The start time of the request for `key` that already runs.
    pub fn begin(self: &Arc<Self>, key: &str, now_ms: i64) -> Result<InflightGuard, i64> {
        let mut running = self.lock();
        if let Some(started) = running.get(key) {
            return Err(*started);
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
        assert_eq!(list.begin("k", 20).unwrap_err(), 10);
        assert!(list.begin("other", 20).is_ok());
        drop(first);
        assert_eq!(list.since("k"), None);
        assert!(list.begin("k", 30).is_ok());
    }
}
