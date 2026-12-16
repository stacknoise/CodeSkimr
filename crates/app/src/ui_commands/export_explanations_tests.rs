//! The explanation texts of the export when several symbols share one name (#1811).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiAnswer, AiOutput, AnswerHit, AnswerLanguage, AnswerQuery, AnswerToKeep, DetailLevel,
    ExplainAnswerStore, KeptAnswers, KeptExplanation,
};
use codeskimr_domain::{Principal, ProjectId};
use codeskimr_screens::explain_search::{AnswerTarget, SymbolFreshness, SymbolNow};
use codeskimr_screens::export_explanations::ExplanationParts;

use crate::principal;

const NAME: &str = "Shop.Calculator.Add";
const DIGEST: &str = "digest-of-the-text";

struct Kept(Vec<KeptExplanation>);

impl ExplainAnswerStore for Kept {
    fn kept_answer(&self, _: ProjectId, _: &str) -> Result<Option<AiAnswer>, CodedError> {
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

/// The name resolves to the one symbol `id`, whatever overload the answer was asked for.
struct Resolves {
    id: u64,
}

impl SymbolFreshness for Resolves {
    fn now(&self, _: Principal, _: ProjectId, _: &str, _: AiOutput) -> Option<SymbolNow> {
        Some(SymbolNow {
            digest: Some(DIGEST.to_owned()),
            target: AnswerTarget {
                id: self.id,
                parent: None,
                kind: "method",
            },
        })
    }
}

fn kept(text: &str) -> KeptExplanation {
    KeptExplanation {
        qualified_name: NAME.to_owned(),
        path: "src/calculator.cs".to_owned(),
        level: DetailLevel::Simple,
        language: AnswerLanguage::En,
        text_digest: DIGEST.to_owned(),
        text: text.to_owned(),
    }
}

/// What the export collects when the name of the page belongs to symbol 7 and the name resolves
/// to `resolved`; also the progress that was reported.
fn collected(resolved: u64) -> (usize, Vec<(usize, usize)>) {
    let parts = ExplanationParts {
        answers: Arc::new(Kept(vec![kept("first"), kept("second")])),
        fresh: Arc::new(Resolves { id: resolved }),
    };
    let by_name = BTreeMap::from([(NAME, 7_u64)]);
    let steps = RefCell::new(Vec::new());
    let found = parts
        .collect(
            (principal::resolve(), ProjectId::new(1)),
            &by_name,
            &|done, total| {
                steps.borrow_mut().push((done, total));
                Ok(())
            },
        )
        .unwrap();
    (found.get(&7).map_or(0, Vec::len), steps.into_inner())
}

#[test]
fn an_answer_goes_to_the_symbol_that_the_name_resolves_to() {
    assert_eq!(collected(7).0, 2);
}

#[test]
fn an_answer_of_another_overload_is_left_out_not_given_to_the_wrong_symbol() {
    assert_eq!(collected(8).0, 0);
}

#[test]
fn every_checked_answer_is_reported_as_progress() {
    assert_eq!(collected(7).1, [(0, 2), (1, 2)]);
}

#[test]
fn a_stop_from_the_progress_ends_the_collection() {
    let parts = ExplanationParts {
        answers: Arc::new(Kept(vec![kept("first")])),
        fresh: Arc::new(Resolves { id: 7 }),
    };
    let by_name = BTreeMap::from([(NAME, 7_u64)]);
    let result = parts.collect(
        (principal::resolve(), ProjectId::new(1)),
        &by_name,
        &|_, _| Err(CodedError::new(codeskimr_codes::ErrorCode::JobCancelled)),
    );
    assert!(result.is_err());
}
