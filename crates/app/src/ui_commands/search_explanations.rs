//! The search over the kept answers of the AI explanation, the part of `search.query` behind the
//! filter "Explanations" (ADR 0212).
//!
//! It needs the right `explain_ai`. Without it the answer is the one of a search that did not ask
//! for explanations: no hit, no count, no error, and the store is not asked.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AnswerHit, AnswerLanguage, AnswerQuery, ContentDigest, ExplainAnswerStore,
};
use codeskimr_domain::{Permission, Principal, ProjectId};
use serde::Serialize;

use super::symbol_explain::{ExplainInput, ExplainMode, SymbolExplain, SymbolExplainPorts};
use super::symbol_explain_ai::{answer_digest, output_label, sent_text};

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

/// What the search over the kept answers reads.
pub struct ExplanationSearch {
    pub(super) answers: Arc<dyn ExplainAnswerStore>,
    pub(super) reader: Arc<SymbolExplainPorts>,
    pub(super) digest: Arc<dyn ContentDigest>,
}

impl ExplanationSearch {
    /// The answers of one project that hold the words, or none for a caller without the right.
    pub(super) fn find(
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
        let (outdated, target) = self.outdated(principal, owner.0, hit);
        AnswerHitOut {
            project: owner.0.get(),
            project_name: owner.1.to_owned(),
            qualified_name: hit.qualified_name.clone(),
            path: hit.path.clone(),
            output: output_label(hit.output),
            language: language_label(hit.language),
            snippet: hit.snippet.clone(),
            outdated,
            target,
        }
    }

    /// Whether the symbol of the hit has another text now than when the answer was asked for,
    /// and its id now.
    fn outdated(
        &self,
        principal: Principal,
        project: ProjectId,
        hit: &AnswerHit,
    ) -> (Option<bool>, Option<AnswerTarget>) {
        let reader = SymbolExplain {
            ports: Arc::clone(&self.reader),
        };
        let Ok(code) = reader
            .read_symbol(
                principal,
                &ExplainInput {
                    project: project.get(),
                    symbol: None,
                    name: Some(hit.qualified_name.clone()),
                    mode: ExplainMode::Code,
                },
            )
        else {
            return (None, None);
        };
        let text = sent_text(&code, hit.output);
        let now = answer_digest(self.digest.as_ref(), hit.output, &text).ok();
        let symbol = &code.detail.symbol;
        let target = AnswerTarget {
            id: symbol.id.get(),
            parent: symbol.parent.map(|parent| parent.get()),
            kind: symbol.kind.label(),
        };
        (now.map(|digest| digest != hit.text_digest), Some(target))
    }
}

/// The word that names the answer language.
const fn language_label(language: AnswerLanguage) -> &'static str {
    match language {
        AnswerLanguage::De => super::consts::ANSWER_LANGUAGE_DE,
        AnswerLanguage::En => super::consts::ANSWER_LANGUAGE_EN,
    }
}
