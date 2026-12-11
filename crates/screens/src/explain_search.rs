//! The search over the kept answers of the AI explanation, the part of `search.query` behind the
//! filter "Explanations" (ADR 0212).
//!
//! It needs the right `explain_ai`. Without it the answer is the one of a search that did not ask
//! for explanations: no hit, no count, no error, and the store is not asked.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiOutput, AnswerHit, AnswerLanguage, AnswerQuery, ExplainAnswerStore,
};
use codeskimr_domain::{Permission, Principal, ProjectId};
use serde::Serialize;

use crate::consts::{
    ANSWER_LANGUAGE_DE, ANSWER_LANGUAGE_EN, OUTPUT_EXPLANATION, OUTPUT_PSEUDOCODE,
};

/// One hit of the search over the kept answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnswerHitOut {
    /// Id of the project the answer belongs to.
    pub project: u64,
    /// Name of that project.
    pub project_name: String,
    /// Qualified name of the symbol the answer explains.
    pub qualified_name: String,
    /// Path of the file that declares the symbol.
    pub path: String,
    /// `explanation` or `pseudocode`.
    pub output: &'static str,
    /// The language of the answer, `de` or `en`.
    pub language: &'static str,
    /// The place of the answer where the words are, plain text. The words that were found sit
    /// between the characters U+0001 and U+0002; it is never markup.
    pub snippet: String,
    /// Whether the symbol has changed since the answer was asked for: `Some(true)` if its text
    /// differs, `Some(false)` if it is the same, `None` if it could not be read now.
    pub outdated: Option<bool>,
    /// Where the explorer opens the symbol; `None` if the symbol is not in the snapshot now.
    pub target: Option<AnswerTarget>,
}

/// The symbol of an answer as the snapshot holds it now, what the explorer needs to open it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AnswerTarget {
    /// Id of the symbol.
    pub id: u64,
    /// Id of its parent, the type that holds a member.
    pub parent: Option<u64>,
    /// Kind label of the symbol.
    pub kind: &'static str,
}

/// What the symbol of an answer is now, as the snapshot holds it.
pub struct SymbolNow {
    /// The digest of what would be sent for the symbol now; `None` if it cannot be formed.
    pub digest: Option<String>,
    /// Where the explorer opens the symbol.
    pub target: AnswerTarget,
}

/// Reads the symbol of an answer as it is now. The composition root implements it over the use
/// case that reads symbol code, so this crate needs no reader of its own.
pub trait SymbolFreshness: Send + Sync {
    /// The symbol `qualified_name` of `project` now, with the digest of the text that `output`
    /// sends; `None` if the symbol cannot be read (it is gone, or the caller may not read it).
    fn now(
        &self,
        principal: Principal,
        project: ProjectId,
        qualified_name: &str,
        output: AiOutput,
    ) -> Option<SymbolNow>;
}

/// What the search over the kept answers reads.
pub struct ExplanationSearch {
    /// The kept answers.
    pub answers: Arc<dyn ExplainAnswerStore>,
    /// The symbols as they are now.
    pub fresh: Arc<dyn SymbolFreshness>,
}

impl ExplanationSearch {
    /// The answers of one project that hold the words, or none for a caller without the right.
    ///
    /// # Errors
    ///
    /// The failure of the store.
    pub fn find(
        &self,
        principal: Principal,
        owner: (ProjectId, &str),
        (text, language): (&str, AnswerLanguage),
    ) -> Result<Vec<AnswerHitOut>, CodedError> {
        if !principal.holds(Permission::ExplainAi) {
            return Ok(Vec::new());
        }
        let (project, name) = owner;
        let hits = self.answers.search_answers(&AnswerQuery {
            project,
            text,
            language,
        })?;
        Ok(hits
            .iter()
            .map(|hit| self.out(principal, (project, name), hit))
            .collect())
    }

    fn out(&self, principal: Principal, owner: (ProjectId, &str), hit: &AnswerHit) -> AnswerHitOut {
        let now = self
            .fresh
            .now(principal, owner.0, &hit.qualified_name, hit.output);
        AnswerHitOut {
            project: owner.0.get(),
            project_name: owner.1.to_owned(),
            qualified_name: hit.qualified_name.clone(),
            path: hit.path.clone(),
            output: output_label(hit.output),
            language: language_label(hit.language),
            snippet: hit.snippet.clone(),
            outdated: now
                .as_ref()
                .and_then(|now| now.digest.as_ref())
                .map(|digest| *digest != hit.text_digest),
            target: now.map(|now| now.target),
        }
    }
}

/// The word that names the output of an answer.
const fn output_label(output: AiOutput) -> &'static str {
    match output {
        AiOutput::Explanation => OUTPUT_EXPLANATION,
        AiOutput::Pseudocode => OUTPUT_PSEUDOCODE,
    }
}

/// The word that names the answer language.
const fn language_label(language: AnswerLanguage) -> &'static str {
    match language {
        AnswerLanguage::De => ANSWER_LANGUAGE_DE,
        AnswerLanguage::En => ANSWER_LANGUAGE_EN,
    }
}
