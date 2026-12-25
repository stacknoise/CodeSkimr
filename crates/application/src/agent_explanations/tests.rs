//! The rules of the explanations that agents write (ADR 0292), over a store in memory.

use std::sync::Mutex;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{ProjectId, SnapshotId, SymbolKind, Timestamp};

use super::{
    AGENT_EXPLANATION_MAX_CHARS, AGENT_EXPLANATIONS_PER_CALL, AgentExplainer, Item, ListAsk,
    Verdict, WriteAsk,
};
use crate::error::CodedError;
use crate::ports::{
    AgentExplanation, AgentExplanationStore, AgentExplanationToKeep, CandidatePage, CandidateQuery,
    Clock, ExplanationState, KeepOutcome, StateCounts, SymbolTarget,
};

const PROJECT: ProjectId = ProjectId::new(1);
const SNAPSHOT: SnapshotId = SnapshotId::new(7);
const HASH: &str = "hash-now";

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp(42)
    }
}

/// A store with one symbol (id 1, hash `HASH`) that remembers what it was asked.
#[derive(Default)]
struct Fake {
    asked: Mutex<Vec<(usize, String)>>,
    refuse_new: bool,
}

impl AgentExplanationStore for Fake {
    fn candidates(&self, query: &CandidateQuery<'_>) -> Result<CandidatePage, CodedError> {
        self.asked
            .lock()
            .unwrap()
            .push((query.states.len(), format!("{}", query.limit)));
        Ok(CandidatePage {
            items: Vec::new(),
            counts: StateCounts::default(),
        })
    }

    fn target(&self, _: SnapshotId, symbol: u64) -> Result<Option<SymbolTarget>, CodedError> {
        Ok((symbol == 1).then(|| SymbolTarget {
            qualified_name: "demo.Shop.total".to_owned(),
            path: "src/shop.rs".to_owned(),
            signature: String::new(),
            kind: SymbolKind::Method,
            content_hash: HASH.to_owned(),
        }))
    }

    fn keep(&self, keep: &AgentExplanationToKeep<'_>) -> Result<KeepOutcome, CodedError> {
        if self.refuse_new {
            return Err(CodedError::new(ErrorCode::TooManyAgentExplanations));
        }
        self.asked
            .lock()
            .unwrap()
            .push((0, format!("{}|{}", keep.client_name, keep.text)));
        Ok(KeepOutcome::Written)
    }

    fn kept(&self, _: ProjectId, _: &SymbolTarget) -> Result<Option<AgentExplanation>, CodedError> {
        Ok(None)
    }

    fn forget(&self, _: ProjectId, _: &SymbolTarget) -> Result<bool, CodedError> {
        Ok(false)
    }

    fn count(&self, _: ProjectId) -> Result<u32, CodedError> {
        Ok(0)
    }
}

fn item<'a>(symbol: u64, hash: &'a str, text: &'a str) -> Item<'a> {
    Item {
        symbol,
        content_hash: hash,
        text,
        change_note: None,
        revision: None,
    }
}

fn write(store: &Fake, client: &str, items: &[Item<'_>]) -> Result<Vec<Verdict>, CodedError> {
    let clock = FixedClock;
    let explainer = AgentExplainer::new(store, &clock);
    explainer
        .write(&WriteAsk {
            project: PROJECT,
            snapshot: SNAPSHOT,
            client_name: client,
            items,
        })
        .map(|results| results.into_iter().map(|result| result.verdict).collect())
}

#[test]
fn a_text_for_the_scanned_state_is_written_under_the_client_name() {
    let store = Fake::default();
    let verdicts = write(
        &store,
        "  Helper  ",
        &[item(1, HASH, " Adds up the prices. ")],
    )
    .unwrap();
    assert_eq!(verdicts, vec![Verdict::Written]);
    let asked = store.asked.lock().unwrap();
    assert_eq!(asked[0].1, "Helper|Adds up the prices.");
}

#[test]
fn a_text_for_another_hash_is_stale_and_stores_nothing() {
    let store = Fake::default();
    let verdicts = write(&store, "a", &[item(1, "hash-before", "Text.")]).unwrap();
    assert_eq!(
        verdicts,
        vec![Verdict::Refused(ErrorCode::AgentExplanationStale)]
    );
    assert!(store.asked.lock().unwrap().is_empty());
}

#[test]
fn an_unknown_symbol_is_refused_and_the_other_items_go_on() {
    let store = Fake::default();
    let items = [item(9, HASH, "Text."), item(1, HASH, "Text.")];
    let verdicts = write(&store, "a", &items).unwrap();
    assert_eq!(
        verdicts,
        vec![
            Verdict::Refused(ErrorCode::SymbolCannotBeExplained),
            Verdict::Written
        ]
    );
}

#[test]
fn text_that_is_empty_long_or_hides_something_is_not_allowed() {
    let store = Fake::default();
    let long = "x".repeat(AGENT_EXPLANATION_MAX_CHARS + 1);
    let hidden = "safe\u{202e}evil";
    let escape = "red \u{1b}[31m";
    for text in ["   ", long.as_str(), hidden, escape] {
        let verdicts = write(&store, "a", &[item(1, HASH, text)]).unwrap();
        assert_eq!(
            verdicts,
            vec![Verdict::Refused(ErrorCode::AgentExplanationTextNotAllowed)],
            "{text:?}"
        );
    }
    assert!(store.asked.lock().unwrap().is_empty());
}

#[test]
fn line_breaks_are_text_but_a_hidden_note_or_revision_is_not() {
    let store = Fake::default();
    let two_lines = item(1, HASH, "First.\nSecond.");
    assert_eq!(
        write(&store, "a", &[two_lines]).unwrap(),
        vec![Verdict::Written]
    );
    let note = Item {
        change_note: Some("why\u{200b}"),
        ..item(1, HASH, "Text.")
    };
    let long_revision = "r".repeat(41);
    let revision = Item {
        revision: Some(&long_revision),
        ..item(1, HASH, "Text.")
    };
    for bad in [note, revision] {
        let verdicts = write(&store, "a", &[bad]).unwrap();
        assert_eq!(
            verdicts,
            vec![Verdict::Refused(ErrorCode::AgentExplanationTextNotAllowed)]
        );
    }
}

#[test]
fn a_call_with_too_many_items_is_refused_as_a_whole() {
    let store = Fake::default();
    let items: Vec<Item<'_>> = (0..=AGENT_EXPLANATIONS_PER_CALL)
        .map(|_| item(1, HASH, "Text."))
        .collect();
    let error = write(&store, "a", &items).unwrap_err();
    assert_eq!(error.code(), ErrorCode::AgentExplanationTextNotAllowed);
    assert!(store.asked.lock().unwrap().is_empty());
}

#[test]
fn the_limit_of_the_store_refuses_one_item_not_the_call() {
    let store = Fake {
        refuse_new: true,
        ..Fake::default()
    };
    let verdicts = write(&store, "a", &[item(1, HASH, "Text.")]).unwrap();
    assert_eq!(
        verdicts,
        vec![Verdict::Refused(ErrorCode::TooManyAgentExplanations)]
    );
}

#[test]
fn a_blank_or_disguised_client_name_becomes_the_fixed_word() {
    let store = Fake::default();
    write(&store, "", &[item(1, HASH, "A.")]).unwrap();
    write(&store, "bad\u{202e}name", &[item(1, HASH, "B.")]).unwrap();
    let asked = store.asked.lock().unwrap();
    assert_eq!(asked[0].1, "agent|A.");
    assert_eq!(asked[1].1, "agent|B.");
}

#[test]
fn the_list_asks_for_what_an_agent_has_to_do_and_cuts_the_limit() {
    let store = Fake::default();
    let clock = FixedClock;
    let explainer = AgentExplainer::new(&store, &clock);
    let ask = |states: &'static [ExplanationState], limit| ListAsk {
        project: PROJECT,
        snapshot: SNAPSHOT,
        states,
        path_prefix: None,
        kinds: &[],
        include_tests: false,
        limit,
        offset: 0,
        changed_since: None,
        hot_paths: &[],
    };
    explainer.list(&ask(&[], None)).unwrap();
    explainer
        .list(&ask(&[ExplanationState::Current], Some(10_000)))
        .unwrap();
    let asked = store.asked.lock().unwrap();
    assert_eq!(asked[0], (2, "20".to_owned()));
    assert_eq!(asked[1], (1, "100".to_owned()));
}
