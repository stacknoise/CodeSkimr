//! The kept answers of the AI explanation, one set per project (ADR 0190, ADR 0212; adapter:
//! `codeskimr_storage`).
//!
//! An answer is found by one key hash (ADR 0190 point 1). The store also holds where the answer
//! belongs (qualified name and path of the symbol), what it is (output, level, language) and the
//! digest of the symbol text it was asked for, so that a later search can show a hit and tell a
//! current answer from an outdated one. It never holds the source text that was sent, a key or an
//! address. Only the use case of the AI explanation writes it, after the confirmed preview.

use codeskimr_domain::{ProjectId, Timestamp};

use crate::error::CodedError;
use crate::ports::{AiAnswer, AiOutput, AnswerLanguage, DetailLevel};

pub use crate::consts::{
    EXPLAIN_ANSWER_MAX_CHARS, EXPLAIN_ANSWERS_MAX_PER_PROJECT, EXPLAIN_SEARCH_MAX_CHARS,
    EXPLAIN_SEARCH_MAX_HITS, EXPLAIN_SEARCH_MAX_WORDS, EXPLAIN_SEARCH_SNIPPET_WORDS,
    EXPLAIN_SNIPPET_CLOSE, EXPLAIN_SNIPPET_OPEN,
};

/// One search over the answers kept for a project.
#[derive(Debug, Clone, Copy)]
pub struct AnswerQuery<'a> {
    /// The project whose answers are searched.
    pub project: ProjectId,
    /// What the user typed. The store turns every word into a quoted phrase, so no operator of the
    /// index can be written, and it keeps only the first words and characters (see
    /// `EXPLAIN_SEARCH_MAX_WORDS`).
    pub text: &'a str,
    /// Only answers written in this language.
    pub language: AnswerLanguage,
}

/// One hit of a search over the kept answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerHit {
    /// Qualified name of the symbol the answer explains.
    pub qualified_name: String,
    /// Path of the file that declares the symbol.
    pub path: String,
    /// What the model wrote.
    pub output: AiOutput,
    /// How much the answer says.
    pub level: DetailLevel,
    /// The language of the answer.
    pub language: AnswerLanguage,
    /// The place of the answer where the words are, plain text; the hit words sit between
    /// `EXPLAIN_SNIPPET_OPEN` and `EXPLAIN_SNIPPET_CLOSE`. Never rendered as markup.
    pub snippet: String,
    /// Digest of the text that was sent when the answer was asked for; a later digest of the same
    /// symbol that differs says the answer is outdated.
    pub text_digest: String,
    /// The time the answer was kept.
    pub kept_at: Timestamp,
}

/// One kept explanation text with where it belongs, what an export of the project carries (ADR 0090,
/// ADR 0212). Only the output `Explanation` is read this way, never the pseudocode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptExplanation {
    /// Qualified name of the symbol the answer explains.
    pub qualified_name: String,
    /// Path of the file that declares the symbol.
    pub path: String,
    /// How much the answer says.
    pub level: DetailLevel,
    /// The language of the answer.
    pub language: AnswerLanguage,
    /// Digest of the text that was sent when the answer was asked for.
    pub text_digest: String,
    /// What the model wrote, plain text.
    pub text: String,
}

/// An answer to keep, with what the store needs to know about it.
#[derive(Debug, Clone, Copy)]
pub struct AnswerToKeep<'a> {
    /// The project the symbol belongs to.
    pub project: ProjectId,
    /// Hash over everything that decides the answer (ADR 0190 point 1).
    pub key: &'a str,
    /// Qualified name of the symbol the answer explains.
    pub qualified_name: &'a str,
    /// Path of the file that declares the symbol.
    pub path: &'a str,
    /// Digest of the text that was sent, to tell later whether the symbol changed.
    pub text_digest: &'a str,
    /// What the model wrote.
    pub output: AiOutput,
    /// How much the answer says.
    pub level: DetailLevel,
    /// The language of the answer.
    pub language: AnswerLanguage,
    /// The answer.
    pub answer: &'a AiAnswer,
    /// The time the answer was kept.
    pub now: Timestamp,
}

/// How many answers are kept over all projects, and how many project files could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeptAnswers {
    /// Answers kept in the files that could be read.
    pub answers: u32,
    /// Project files that could not be opened and are left out of the count.
    pub unreachable: u32,
}

/// Keeps the answers of the AI explanation.
pub trait ExplainAnswerStore: Send + Sync {
    /// The answer kept for `key` in `project`, if there is one.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn kept_answer(&self, project: ProjectId, key: &str) -> Result<Option<AiAnswer>, CodedError>;

    /// Keeps the answer, replacing the one with the same key. An answer that is cut off or longer
    /// than [`EXPLAIN_ANSWER_MAX_CHARS`] is not kept and that is no failure. After the write no
    /// more than [`EXPLAIN_ANSWERS_MAX_PER_PROJECT`] answers are kept for the project: the limits
    /// hold inside the write transaction.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn keep_answer(&self, keep: &AnswerToKeep<'_>) -> Result<(), CodedError>;

    /// The answers of one project that hold the words of the query, the best first. At most
    /// `EXPLAIN_SEARCH_MAX_HITS`. A query without a word has no hits.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn search_answers(&self, query: &AnswerQuery<'_>) -> Result<Vec<AnswerHit>, CodedError>;

    /// Every explanation text kept for `project` (the output `Explanation`, not the pseudocode),
    /// newest first. At most `EXPLAIN_ANSWERS_MAX_PER_PROJECT` are kept, so the list is bounded.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn kept_explanations(&self, project: ProjectId) -> Result<Vec<KeptExplanation>, CodedError>;

    /// Number of answers kept for `project`.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn count_answers(&self, project: ProjectId) -> Result<u32, CodedError>;

    /// Forgets every answer kept for `project`.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn forget_answers(&self, project: ProjectId) -> Result<(), CodedError>;

    /// Number of answers kept for all projects. A project whose file cannot be opened is left out
    /// and counted in `unreachable`, so the number is never taken for complete.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn count_all_answers(&self) -> Result<KeptAnswers, CodedError>;

    /// Forgets every answer of every project, also the index over them once there is one, and
    /// erases their text from the file (ADR 0212). A project whose file cannot be opened is
    /// skipped, so one broken file does not keep the rest; the number of those is returned.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn forget_all_answers(&self) -> Result<u32, CodedError>;
}
