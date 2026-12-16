//! The kept explanation texts that an export carries (ADR 0090, ADR 0212).
//!
//! Only the output `Explanation` goes into the page, never the pseudocode: the pseudocode follows
//! the code line by line, an explanation text does not. Only an answer that is still current goes
//! in: the digest of what would be sent for the symbol now must be the one the answer was asked
//! for. An answer of a symbol that is gone, that changed or that cannot be read is left out. A
//! caller without the right `explain_ai` gets an export without explanations, no failure.
//!
//! An answer hangs on the qualified name. When several symbols share one name (overloads), the
//! page knows only one id for the name and the digest check asks for the symbol the name resolves
//! to: an answer that does not meet that one symbol is left out. That is safe but may leave a gap
//! (#1811); the manual says so.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::explain_search::SymbolFreshness;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiOutput, AnswerLanguage, DetailLevel, ExplainAnswerStore, KeptExplanation,
};
use codeskimr_domain::{Permission, Principal, ProjectId};
use serde::Serialize;

use crate::consts::{
    EXPORT_LANGUAGE_DE, EXPORT_LANGUAGE_EN, EXPORT_LEVEL_PRECISE, EXPORT_LEVEL_SIMPLE,
};

/// One explanation text of a symbol in the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportedExplanation {
    /// `simple` or `precise`.
    pub level: &'static str,
    /// `de` or `en`, the language the text is written in.
    pub language: &'static str,
    /// The text, plain text.
    pub text: String,
}

/// What the export reads the explanations through.
pub struct ExplanationParts {
    /// The kept answers.
    pub answers: Arc<dyn ExplainAnswerStore>,
    /// The symbols as they are now, to tell a current answer from an outdated one.
    pub fresh: Arc<dyn SymbolFreshness>,
}

const fn level_label(level: DetailLevel) -> &'static str {
    match level {
        DetailLevel::Simple => EXPORT_LEVEL_SIMPLE,
        DetailLevel::Precise => EXPORT_LEVEL_PRECISE,
    }
}

const fn language_label(language: AnswerLanguage) -> &'static str {
    match language {
        AnswerLanguage::De => EXPORT_LANGUAGE_DE,
        AnswerLanguage::En => EXPORT_LANGUAGE_EN,
    }
}

impl ExplanationParts {
    /// Whether the answer is the current one of the symbol `id` (same text as when it was asked).
    fn is_current(
        &self,
        principal: Principal,
        project: ProjectId,
        (id, kept): (u64, &KeptExplanation),
    ) -> bool {
        self.fresh
            .now(
                principal,
                project,
                &kept.qualified_name,
                AiOutput::Explanation,
            )
            .is_some_and(|now| {
                now.target.id == id && now.digest.as_deref() == Some(kept.text_digest.as_str())
            })
    }

    /// The current explanation texts by the id of the symbol in the page; `names` gives the qualified
    /// name and the id of every symbol of the page. `progress` is told how many of the kept answers are
    /// checked (each check reads the source of the symbol) and may stop the export.
    ///
    /// # Errors
    /// A coded failure of the store, or the one `progress` returns.
    pub fn collect<'a>(
        &self,
        (principal, project): (Principal, ProjectId),
        names: impl IntoIterator<Item = (&'a str, u64)>,
        progress: &dyn Fn(usize, usize) -> Result<(), CodedError>,
    ) -> Result<BTreeMap<u64, Vec<ExportedExplanation>>, CodedError> {
        let by_name: BTreeMap<&str, u64> = names.into_iter().collect();
        let mut found: BTreeMap<u64, Vec<ExportedExplanation>> = BTreeMap::new();
        if !principal.holds(Permission::ExplainAi) {
            return Ok(found);
        }
        let kept_all = self.answers.kept_explanations(project)?;
        let total = kept_all.len();
        for (done, kept) in kept_all.into_iter().enumerate() {
            progress(done, total)?;
            let Some(id) = by_name.get(kept.qualified_name.as_str()).copied() else {
                continue;
            };
            if self.is_current(principal, project, (id, &kept)) {
                found.entry(id).or_default().push(ExportedExplanation {
                    level: level_label(kept.level),
                    language: language_label(kept.language),
                    text: kept.text,
                });
            }
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests;
