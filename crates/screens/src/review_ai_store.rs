//! What the program remembers of the AI code reviews, in memory only (ADR 0257 point 7).
//!
//! A review is shown and never stored: the result lives in a bounded map of the process and ends
//! with it. Nothing here touches the database, the answer cache, the search or a file. The digests
//! of the previews are kept too, each valid for one start only.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ReviewFocus;
use codeskimr_codes::ErrorCode;

use crate::consts::{
    REVIEW_STATE_CANCELLED, REVIEW_STATE_DONE, REVIEW_STATE_FAILED, REVIEW_STATE_RUNNING,
    REVIEW_STORE_MAX, REVIEW_TICKETS_MAX,
};
use crate::explain_review::Finding;

/// Where a review stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReviewState {
    /// The request runs.
    Running,
    /// The answer is read.
    Done,
    /// The review ended with an error.
    Failed,
    /// The review was stopped.
    Cancelled,
}

/// The words of the states, in the order of the variants of `ReviewState`.
const STATE_LABELS: &[&str] = &[
    REVIEW_STATE_RUNNING,
    REVIEW_STATE_DONE,
    REVIEW_STATE_FAILED,
    REVIEW_STATE_CANCELLED,
];

impl ReviewState {
    /// The word the answer names the state by.
    pub(crate) fn label(self) -> &'static str {
        STATE_LABELS
            .get(self as usize)
            .copied()
            .unwrap_or(REVIEW_STATE_FAILED)
    }

    /// Whether the review has ended.
    const fn is_finished(self) -> bool {
        !matches!(self, Self::Running)
    }
}

/// A piece of the text that was sent, kept to show it next to the findings: one file, or the one
/// symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SentFile {
    /// The number of the file in the set of the unit (zero for a symbol).
    pub(crate) id: u32,
    /// The path of the file as the header named it; none for a symbol.
    pub(crate) path: Option<String>,
    /// The number in the file of the first line kept, counted from 1.
    pub(crate) first_line: u32,
    /// The lines.
    pub(crate) lines: Vec<String>,
}

/// One review.
#[derive(Debug, Clone)]
pub(crate) struct ReviewEntry {
    /// The project of the review.
    pub(crate) project: u64,
    /// The symbol (or the module or namespace) that is reviewed.
    pub(crate) symbol: u64,
    /// Its qualified name.
    pub(crate) name: String,
    /// Where it stands.
    pub(crate) state: ReviewState,
    /// When it started, in milliseconds since the Unix epoch.
    pub(crate) started_ms: i64,
    /// When it ended.
    pub(crate) finished_ms: Option<i64>,
    /// The provider that is asked.
    pub(crate) provider: &'static str,
    /// The model that wrote the answer.
    pub(crate) model: Option<String>,
    /// What the review looks at most.
    pub(crate) focus: ReviewFocus,
    /// The text that was sent, for the display.
    pub(crate) sent: Arc<Vec<SentFile>>,
    /// The findings of a review that is done.
    pub(crate) findings: Vec<Finding>,
    /// The code of the failure of a review that failed.
    pub(crate) failure: Option<ErrorCode>,
    /// Raised to stop the review.
    pub(crate) token: CancelToken,
}

#[derive(Debug, Default)]
struct Inner {
    next: u64,
    entries: BTreeMap<u64, ReviewEntry>,
    /// The digests that were handed out by a preview, with the number that makes each one valid
    /// once, and the order they came in.
    tickets: BTreeMap<String, (u64, String)>,
    tickets_issued: u64,
}

/// The reviews of this process.
#[derive(Debug, Default)]
pub struct ReviewStore {
    inner: Mutex<Inner>,
}

impl ReviewStore {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes a review that has just started and gives its number. The oldest ended review goes
    /// if there are more than `REVIEW_STORE_MAX`.
    pub(crate) fn begin(&self, entry: ReviewEntry) -> u64 {
        let mut inner = self.lock();
        inner.next += 1;
        let id = inner.next;
        inner.entries.insert(id, entry);
        while inner.entries.len() > REVIEW_STORE_MAX {
            let oldest = inner
                .entries
                .iter()
                .find(|(_, entry)| entry.state.is_finished())
                .map(|(id, _)| *id);
            let Some(oldest) = oldest else { break };
            inner.entries.remove(&oldest);
        }
        id
    }

    /// The review `id` of `project`.
    ///
    /// # Errors
    /// `XPL-204` if there is none: it never was, it belongs to another project, or it was dropped.
    pub(crate) fn get(&self, project: u64, id: u64) -> Result<ReviewEntry, CodedError> {
        self.lock()
            .entries
            .get(&id)
            .filter(|entry| entry.project == project)
            .cloned()
            .ok_or_else(|| CodedError::new(ErrorCode::ReviewNotInMemory))
    }

    /// The number of the review of this symbol that runs, if one does.
    pub(crate) fn running_of(&self, project: u64, symbol: u64) -> Option<u64> {
        self.lock()
            .entries
            .iter()
            .find(|(_, entry)| {
                entry.project == project && entry.symbol == symbol && !entry.state.is_finished()
            })
            .map(|(id, _)| *id)
    }

    /// Ends a running review with its findings. The finished reviews of the same symbol that
    /// were kept before are dropped now: the new result replaces them (ADR 0257 point 8).
    pub(crate) fn done(&self, id: u64, (model, findings): (String, Vec<Finding>), now: i64) {
        let mut inner = self.lock();
        let Some(entry) = inner
            .entries
            .get_mut(&id)
            .filter(|e| !e.state.is_finished())
        else {
            return;
        };
        entry.state = ReviewState::Done;
        entry.model = Some(model);
        entry.findings = findings;
        entry.finished_ms = Some(now);
        let (project, symbol) = (entry.project, entry.symbol);
        inner.entries.retain(|other, entry| {
            *other == id
                || entry.project != project
                || entry.symbol != symbol
                || !entry.state.is_finished()
        });
    }

    /// Ends a running review with an error.
    pub(crate) fn failed(&self, id: u64, code: ErrorCode, now: i64) {
        let mut inner = self.lock();
        if let Some(entry) = inner
            .entries
            .get_mut(&id)
            .filter(|e| !e.state.is_finished())
        {
            entry.state = ReviewState::Failed;
            entry.failure = Some(code);
            entry.finished_ms = Some(now);
        }
    }

    /// Stops a running review of `project`. `false` if it does not run (any more).
    ///
    /// # Errors
    /// `XPL-204` if there is no such review.
    pub(crate) fn cancel(&self, project: u64, id: u64, now: i64) -> Result<bool, CodedError> {
        let mut inner = self.lock();
        let entry = inner
            .entries
            .get_mut(&id)
            .filter(|entry| entry.project == project)
            .ok_or_else(|| CodedError::new(ErrorCode::ReviewNotInMemory))?;
        if entry.state.is_finished() {
            return Ok(false);
        }
        entry.token.cancel();
        entry.state = ReviewState::Cancelled;
        entry.finished_ms = Some(now);
        Ok(true)
    }

    /// Notes the digest that a preview hands out, with the number that belongs to it. The oldest
    /// ones are forgotten above `REVIEW_TICKETS_MAX`.
    pub(crate) fn issue(&self, digest: &str, number: &str) {
        let mut inner = self.lock();
        inner.tickets_issued += 1;
        let order = inner.tickets_issued;
        inner
            .tickets
            .insert(digest.to_owned(), (order, number.to_owned()));
        while inner.tickets.len() > REVIEW_TICKETS_MAX {
            let oldest = inner
                .tickets
                .iter()
                .min_by_key(|(_, (order, _))| *order)
                .map(|(digest, _)| digest.clone());
            let Some(oldest) = oldest else { break };
            inner.tickets.remove(&oldest);
        }
    }

    /// The number that belongs to a digest that a preview handed out, if it is still valid. The
    /// digest is used up by this call: a second start with it finds nothing.
    pub(crate) fn redeem(&self, digest: &str) -> Option<String> {
        self.lock().tickets.remove(digest).map(|(_, number)| number)
    }

    /// The number of the next preview: it is part of the digest, so that two previews of the
    /// same text have different digests.
    pub(crate) fn next_number(&self) -> String {
        let mut inner = self.lock();
        inner.tickets_issued += 1;
        inner.tickets_issued.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeskimr_codes::Coded;

    #[test]
    fn every_state_has_its_own_word() {
        let all = [
            ReviewState::Running,
            ReviewState::Done,
            ReviewState::Failed,
            ReviewState::Cancelled,
        ];
        assert_eq!(
            all.map(ReviewState::label),
            [
                REVIEW_STATE_RUNNING,
                REVIEW_STATE_DONE,
                REVIEW_STATE_FAILED,
                REVIEW_STATE_CANCELLED
            ]
        );
    }

    fn entry(project: u64, symbol: u64) -> ReviewEntry {
        ReviewEntry {
            project,
            symbol,
            name: "A.B".to_owned(),
            state: ReviewState::Running,
            started_ms: 1,
            finished_ms: None,
            provider: "local",
            model: None,
            focus: ReviewFocus::General,
            sent: Arc::new(Vec::new()),
            findings: Vec::new(),
            failure: None,
            token: CancelToken::new(),
        }
    }

    #[test]
    fn at_most_the_limit_of_results_is_kept_and_the_oldest_ended_one_goes_first() {
        let store = ReviewStore::default();
        let ids: Vec<u64> = (0..REVIEW_STORE_MAX as u64)
            .map(|symbol| store.begin(entry(1, symbol)))
            .collect();
        store.done(ids[1], (String::new(), Vec::new()), 5);
        store.done(ids[2], (String::new(), Vec::new()), 6);
        let next = store.begin(entry(1, 99));
        assert!(
            store.get(1, ids[1]).is_err(),
            "the oldest ended one is dropped"
        );
        assert!(store.get(1, ids[2]).is_ok());
        assert!(
            store.get(1, ids[0]).is_ok(),
            "a running one is never dropped"
        );
        assert!(store.get(1, next).is_ok());
        assert_eq!(store.lock().entries.len(), REVIEW_STORE_MAX);
    }

    #[test]
    fn a_review_of_another_project_or_a_missing_one_is_not_in_memory() {
        let store = ReviewStore::default();
        let id = store.begin(entry(1, 7));
        for (project, id) in [(2, id), (1, id + 1)] {
            let error = store.get(project, id).unwrap_err();
            assert_eq!(error.code(), ErrorCode::ReviewNotInMemory);
        }
    }

    #[test]
    fn a_new_result_replaces_the_ended_ones_of_the_same_symbol_only_when_it_is_done() {
        let store = ReviewStore::default();
        let first = store.begin(entry(1, 7));
        store.done(first, ("m".to_owned(), Vec::new()), 2);
        let second = store.begin(entry(1, 7));
        assert!(
            store.get(1, first).is_ok(),
            "the old result stays while the new one runs"
        );
        assert_eq!(store.running_of(1, 7), Some(second));
        store.done(second, ("m".to_owned(), Vec::new()), 3);
        assert!(store.get(1, first).is_err());
        assert_eq!(store.get(1, second).unwrap().state, ReviewState::Done);
        assert_eq!(store.running_of(1, 7), None);
    }

    #[test]
    fn a_stopped_review_stays_stopped_when_the_answer_comes_late() {
        let store = ReviewStore::default();
        let id = store.begin(entry(1, 7));
        assert!(store.cancel(1, id, 4).unwrap());
        store.done(id, ("m".to_owned(), Vec::new()), 5);
        store.failed(id, ErrorCode::AiProviderRefused, 5);
        let kept = store.get(1, id).unwrap();
        assert_eq!(kept.state, ReviewState::Cancelled);
        assert!(kept.findings.is_empty() && kept.failure.is_none());
        assert!(!store.cancel(1, id, 6).unwrap());
        assert!(store.cancel(2, id, 6).is_err());
    }

    #[test]
    fn a_digest_is_valid_for_one_start_and_the_oldest_ones_are_forgotten() {
        let store = ReviewStore::default();
        store.issue("d1", "n1");
        assert_eq!(store.redeem("d1").as_deref(), Some("n1"));
        assert_eq!(store.redeem("d1"), None);
        assert_eq!(store.redeem("unknown"), None);
        for number in 0..=REVIEW_TICKETS_MAX {
            store.issue(&format!("k{number}"), "n");
        }
        assert_eq!(store.redeem("k0"), None);
        assert!(store.redeem(&format!("k{REVIEW_TICKETS_MAX}")).is_some());
        assert_ne!(store.next_number(), store.next_number());
    }
}
