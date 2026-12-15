//! The kept explanation texts that an export carries (ADR 0090, ADR 0212).
//!
//! Only the output `Explanation` goes into the page, never the pseudocode: the pseudocode follows
//! the code line by line, an explanation text does not. Only an answer that is still current goes
//! in: the digest of what would be sent for the symbol now must be the one the answer was asked
//! for. An answer of a symbol that is gone, that changed or that cannot be read is left out. A
//! caller without the right `explain_ai` gets an export without explanations, no failure.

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

    /// The current explanation texts by the id of the symbol in the page; `by_name` gives the id
    /// of a symbol by its qualified name.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn collect(
        &self,
        principal: Principal,
        project: ProjectId,
        by_name: &BTreeMap<&str, u64>,
    ) -> Result<BTreeMap<u64, Vec<ExportedExplanation>>, CodedError> {
        let mut found: BTreeMap<u64, Vec<ExportedExplanation>> = BTreeMap::new();
        if !principal.holds(Permission::ExplainAi) {
            return Ok(found);
        }
        for kept in self.answers.kept_explanations(project)? {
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
mod tests {
    use crate::explain_search::{AnswerTarget, SymbolNow};
    use codeskimr_application::ports::{AnswerHit, AnswerQuery, AnswerToKeep, KeptAnswers};
    use codeskimr_domain::{PermissionSet, Principal};

    use super::*;

    struct Kept(Vec<KeptExplanation>);

    impl ExplainAnswerStore for Kept {
        fn kept_answer(
            &self,
            _: ProjectId,
            _: &str,
        ) -> Result<Option<codeskimr_application::ports::AiAnswer>, CodedError> {
            Ok(None)
        }
        fn keep_answer(&self, _: &AnswerToKeep<'_>) -> Result<(), CodedError> {
            Ok(())
        }
        fn search_answers(&self, _: &AnswerQuery<'_>) -> Result<Vec<AnswerHit>, CodedError> {
            Ok(Vec::new())
        }
        fn kept_explanations(&self, _: ProjectId) -> Result<Vec<KeptExplanation>, CodedError> {
            Ok(self.0.clone())
        }
        fn count_answers(&self, _: ProjectId) -> Result<u32, CodedError> {
            Ok(0)
        }
        fn forget_answers(&self, _: ProjectId) -> Result<(), CodedError> {
            Ok(())
        }
        fn count_all_answers(&self) -> Result<KeptAnswers, CodedError> {
            Ok(KeptAnswers::default())
        }
        fn forget_all_answers(&self) -> Result<u32, CodedError> {
            Ok(0)
        }
    }

    /// Every symbol is now the one with id 7 and the text digest "now".
    struct Now;

    impl SymbolFreshness for Now {
        fn now(&self, _: Principal, _: ProjectId, name: &str, _: AiOutput) -> Option<SymbolNow> {
            (name != "gone").then(|| SymbolNow {
                digest: Some("now".to_owned()),
                target: AnswerTarget {
                    id: 7,
                    parent: None,
                    kind: "method",
                },
            })
        }
    }

    fn kept(name: &str, digest: &str, level: DetailLevel) -> KeptExplanation {
        KeptExplanation {
            qualified_name: name.to_owned(),
            path: "a.cs".to_owned(),
            level,
            language: AnswerLanguage::De,
            text_digest: digest.to_owned(),
            text: format!("text of {name}"),
        }
    }

    fn parts(list: Vec<KeptExplanation>) -> ExplanationParts {
        ExplanationParts {
            answers: Arc::new(Kept(list)),
            fresh: Arc::new(Now),
        }
    }

    fn names() -> BTreeMap<&'static str, u64> {
        BTreeMap::from([("a.B", 7), ("gone", 8), ("other", 9)])
    }

    fn principal(permissions: &[Permission]) -> Principal {
        Principal::limited(
            permissions
                .iter()
                .fold(PermissionSet::none(), |set, permission| {
                    set.with(*permission)
                }),
        )
    }

    #[test]
    fn only_a_current_answer_of_a_symbol_in_the_page_is_carried() {
        let list = vec![
            kept("a.B", "now", DetailLevel::Simple),
            kept("a.B", "now", DetailLevel::Precise),
            kept("a.B", "before", DetailLevel::Simple),
            kept("gone", "now", DetailLevel::Simple),
            kept("other", "now", DetailLevel::Simple),
            kept("missing", "now", DetailLevel::Simple),
        ];
        let found = parts(list)
            .collect(
                principal(&[Permission::ExplainAi]),
                ProjectId::new(1),
                &names(),
            )
            .unwrap();
        assert_eq!(found.keys().copied().collect::<Vec<_>>(), vec![7]);
        let levels: Vec<_> = found[&7].iter().map(|e| e.level).collect();
        assert_eq!(levels, vec!["simple", "precise"]);
        assert_eq!(found[&7][0].language, "de");
    }

    #[test]
    fn without_the_right_to_read_explanations_the_export_has_none() {
        let list = vec![kept("a.B", "now", DetailLevel::Simple)];
        let found = parts(list)
            .collect(
                principal(&[Permission::ReadSource]),
                ProjectId::new(1),
                &names(),
            )
            .unwrap();
        assert!(found.is_empty());
    }
}
