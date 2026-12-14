//! The kept answers of the AI explanation (ADR 0187 point 11, ADR 0190, ADR 0212).
//!
//! An answer is kept per symbol, provider, model, level, language of the answer, output and the
//! hash of the text that was sent, so a symbol that did not change is never sent twice and a
//! changed one never gets the answer of its old text. Since ADR 0212 the answers live in the file
//! of their project (the table `explain_answers`). They hold only what the provider answered,
//! never the source text, a key or an address. Reading and writing them never fails a request: a
//! store that cannot be read counts as empty.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiAnswer, AnswerToKeep, ContentDigest, ExplainAnswerStore, KeptAnswers,
};
use codeskimr_codes::Coded;
use codeskimr_domain::ProjectId;

/// The digest that is kept with an answer: over the word of the output and the text that was sent.
/// The same call on the symbol as it is now tells whether the answer is outdated (ADR 0212).
///
/// # Errors
/// The failure of the digest.
pub fn answer_digest(
    digest: &dyn ContentDigest,
    output: &str,
    text: &str,
) -> Result<String, CodedError> {
    Ok(digest.digest(&[output, text])?.as_str().to_owned())
}

/// The kept answers of the AI explanation.
pub struct AiCache {
    answers: Arc<dyn ExplainAnswerStore>,
}

impl AiCache {
    /// The cache over `answers`.
    #[must_use]
    pub fn new(answers: Arc<dyn ExplainAnswerStore>) -> Self {
        Self { answers }
    }

    /// The kept answer for `key` in `project`, if there is one.
    #[must_use]
    pub fn get(&self, project: ProjectId, key: &str) -> Option<AiAnswer> {
        self.answers
            .kept_answer(project, key)
            .inspect_err(|error| tracing::warn!(code = error.code().id()))
            .ok()
            .flatten()
    }

    /// Number of kept answers of all projects, and of the project files that could not be read.
    #[must_use]
    pub fn len(&self) -> KeptAnswers {
        self.answers
            .count_all_answers()
            .inspect_err(|error| tracing::warn!(code = error.code().id()))
            .unwrap_or_default()
    }

    /// Keeps the answer; failing to write is not an error of the request that got the answer.
    pub fn put(&self, keep: &AnswerToKeep<'_>) {
        let _ = self
            .answers
            .keep_answer(keep)
            .inspect_err(|error| tracing::warn!(code = error.code().id()));
    }

    /// Forgets every kept answer of every project.
    ///
    /// # Errors
    /// The failure of the store.
    pub fn clear(&self) -> Result<(), CodedError> {
        let unreachable = self.answers.forget_all_answers()?;
        if unreachable > 0 {
            tracing::warn!(unreachable_projects = unreachable);
        }
        Ok(())
    }
}
