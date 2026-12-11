//! The kept answers of the AI explanation (ADR 0187 point 11, ADR 0190, ADR 0212).
//!
//! An answer is kept per symbol, provider, model, level, language of the answer, output and the
//! hash of the text that was sent, so a symbol that did not change is never sent twice and a
//! changed one never gets the answer of its old text. Since ADR 0212 the answers live in the file
//! of their project (the table `explain_answers`), not in a file of the data folder. They hold
//! only what the provider answered, never the source text, a key or an address. Reading and
//! writing them never fails a request: a store that cannot be read counts as empty.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{AiAnswer, AnswerToKeep, ExplainAnswerStore, KeptAnswers};
use codeskimr_codes::Coded;
use codeskimr_domain::ProjectId;

use super::consts::EXPLAIN_AI_CACHE_FILE;

/// The kept answers of the AI explanation.
pub struct AiCache {
    answers: Arc<dyn ExplainAnswerStore>,
    /// The file of the data folder that held them before ADR 0212.
    old_file: PathBuf,
}

impl AiCache {
    /// The cache over `answers`. The file `explain-ai-cache.json` of the old storage is deleted
    /// here, at the first start after the update, and not imported: its answers hold no symbol
    /// and no project. A failed delete is a warning, not an error.
    #[must_use]
    pub fn new(answers: Arc<dyn ExplainAnswerStore>, data_dir: &std::path::Path) -> Self {
        let cache = Self {
            answers,
            old_file: data_dir.join(EXPLAIN_AI_CACHE_FILE),
        };
        if let Err(code) = cache.remove_old_file() {
            tracing::warn!(code = code.code().id());
        }
        cache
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
    pub(super) fn len(&self) -> KeptAnswers {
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

    /// Forgets every kept answer of every project, and the old file if it is still there.
    ///
    /// # Errors
    /// The failure of the store, or `APP-201` if the old file exists and cannot be removed.
    pub fn clear(&self) -> Result<(), CodedError> {
        let unreachable = self.answers.forget_all_answers()?;
        if unreachable > 0 {
            tracing::warn!(unreachable_projects = unreachable);
        }
        self.remove_old_file()
    }

    /// Removes the old file; one that does not exist is fine.
    fn remove_old_file(&self) -> Result<(), CodedError> {
        match fs::remove_file(&self.old_file) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(CodedError::new(
                codeskimr_codes::ErrorCode::DataDirUnavailable,
            )),
        }
    }
}
