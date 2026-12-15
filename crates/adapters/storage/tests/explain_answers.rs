//! The kept answers of the AI explanation in the project database (ADR 0212).
#![cfg(test)]

#[cfg(test)]
mod common;

use codeskimr_application::ports::{
    AiAnswer, AiOutput, AnswerLanguage, AnswerQuery, AnswerToKeep, DetailLevel,
    EXPLAIN_ANSWER_MAX_CHARS, EXPLAIN_ANSWERS_MAX_PER_PROJECT, ExplainAnswerStore,
};
use codeskimr_domain::Timestamp;
use common::{PROJECT, registered_store};

fn answer(text: &str) -> AiAnswer {
    AiAnswer {
        text: text.to_owned(),
        model: "model".to_owned(),
        cut_off: false,
    }
}

fn keep<'a>(key: &'a str, answer: &'a AiAnswer, now: i64) -> AnswerToKeep<'a> {
    AnswerToKeep {
        project: PROJECT,
        key,
        qualified_name: "a.B.c",
        path: "src/b.rs",
        text_digest: "digest",
        output: AiOutput::Explanation,
        level: DetailLevel::Simple,
        language: AnswerLanguage::En,
        answer,
        now: Timestamp(now),
    }
}

#[test]
fn a_kept_answer_is_found_by_its_key_and_replaced_by_the_same_key() {
    let store = registered_store();
    assert_eq!(store.kept_answer(PROJECT, "k").unwrap(), None);
    store.keep_answer(&keep("k", &answer("one"), 1)).unwrap();
    store.keep_answer(&keep("k", &answer("two"), 2)).unwrap();
    assert_eq!(
        store.kept_answer(PROJECT, "k").unwrap(),
        Some(answer("two"))
    );
    assert_eq!(store.kept_answer(PROJECT, "other").unwrap(), None);
    assert_eq!(store.count_answers(PROJECT).unwrap(), 1);
}

#[test]
fn a_cut_off_or_too_long_answer_is_not_kept() {
    let store = registered_store();
    let cut = AiAnswer {
        cut_off: true,
        ..answer("part")
    };
    store.keep_answer(&keep("cut", &cut, 1)).unwrap();
    let long = answer(&"x".repeat(EXPLAIN_ANSWER_MAX_CHARS + 1));
    store.keep_answer(&keep("long", &long, 2)).unwrap();
    assert_eq!(store.count_answers(PROJECT).unwrap(), 0);
}

#[test]
fn the_oldest_answers_make_room_inside_the_write() {
    let store = registered_store();
    let total = i64::from(EXPLAIN_ANSWERS_MAX_PER_PROJECT) + 2;
    for index in 0..total {
        let kept = answer("text");
        store
            .keep_answer(&keep(&format!("k{index}"), &kept, index))
            .unwrap();
    }
    assert_eq!(
        store.count_answers(PROJECT).unwrap(),
        EXPLAIN_ANSWERS_MAX_PER_PROJECT
    );
    assert_eq!(store.kept_answer(PROJECT, "k0").unwrap(), None);
    assert!(
        store
            .kept_answer(PROJECT, &format!("k{}", total - 1))
            .unwrap()
            .is_some()
    );
}

#[test]
fn forgetting_deletes_every_answer_of_the_project() {
    let store = registered_store();
    store.keep_answer(&keep("a", &answer("one"), 1)).unwrap();
    store.keep_answer(&keep("b", &answer("two"), 2)).unwrap();
    store.forget_answers(PROJECT).unwrap();
    assert_eq!(store.count_answers(PROJECT).unwrap(), 0);
    assert_eq!(store.kept_answer(PROJECT, "a").unwrap(), None);
}

/// Every byte of the database file and of its log.
fn bytes_of_file(path: &std::path::Path) -> Vec<u8> {
    let mut all = std::fs::read(path).unwrap_or_default();
    let mut log = path.as_os_str().to_owned();
    log.push("-wal");
    all.extend(std::fs::read(std::path::PathBuf::from(log)).unwrap_or_default());
    all
}

/// A database file with the project registered, and the store over it.
fn file_store() -> (common::TempDb, codeskimr_storage::ProjectDb) {
    let dir = common::TempDb::new();
    let store =
        codeskimr_storage::ProjectDb::open(&dir.0, std::num::NonZeroU32::new(3).unwrap()).unwrap();
    store
        .save_project(&common::project(1, "/work/app", &[]))
        .unwrap();
    (dir, store)
}

fn holds(bytes: &[u8], text: &str) -> bool {
    bytes
        .windows(text.len())
        .any(|part| part == text.as_bytes())
}

#[test]
fn the_text_of_a_forgotten_answer_is_gone_from_the_file_and_its_log() {
    let (dir, store) = file_store();
    let canary = "CANARY-answer-6c1f0e";
    store
        .keep_answer(&keep(
            "k",
            &answer(&format!("{canary} {}", "x".repeat(3000))),
            1,
        ))
        .unwrap();
    assert!(
        holds(&bytes_of_file(&dir.0), canary),
        "the test sees the text"
    );
    store.forget_answers(PROJECT).unwrap();
    assert!(
        !holds(&bytes_of_file(&dir.0), canary),
        "the text is still in the file"
    );
}

#[test]
fn the_text_of_a_replaced_answer_is_gone_from_the_file_and_its_log() {
    let (dir, store) = file_store();
    let canary = "CANARY-replaced-91d4b7";
    let old = answer(&format!("{canary} {}", "y".repeat(3000)));
    store.keep_answer(&keep("k", &old, 1)).unwrap();
    assert!(
        holds(&bytes_of_file(&dir.0), canary),
        "the test sees the text"
    );
    store.keep_answer(&keep("k", &answer("new"), 2)).unwrap();
    assert!(
        !holds(&bytes_of_file(&dir.0), canary),
        "the old text is still in the file"
    );
}

fn hits_for(
    store: &codeskimr_storage::ProjectDb,
    text: &str,
    language: AnswerLanguage,
) -> Vec<codeskimr_application::ports::AnswerHit> {
    store
        .search_answers(&AnswerQuery {
            project: PROJECT,
            text,
            language,
        })
        .unwrap()
}

#[test]
fn an_answer_is_found_by_its_words_in_its_language_only() {
    let store = registered_store();
    store
        .keep_answer(&keep(
            "a",
            &answer("Adds two numbers and returns the sum."),
            1,
        ))
        .unwrap();
    let text = answer("Addiert zwei Zahlen.");
    let german = AnswerToKeep {
        language: AnswerLanguage::De,
        ..keep("b", &text, 2)
    };
    store.keep_answer(&german).unwrap();
    let found = hits_for(&store, "numbers SUM", AnswerLanguage::En);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].qualified_name, "a.B.c");
    assert!(
        found[0].snippet.contains('\u{1}'),
        "the hit words are marked"
    );
    assert_eq!(hits_for(&store, "numbers", AnswerLanguage::De).len(), 0);
    assert_eq!(hits_for(&store, "zahlen", AnswerLanguage::De).len(), 1);
}

#[test]
fn what_the_user_types_is_never_an_operator_of_the_index() {
    let store = registered_store();
    store
        .keep_answer(&keep("a", &answer("Adds two numbers."), 1))
        .unwrap();
    for text in [
        "numbers OR",
        "NEAR(numbers adds)",
        "answer:numbers",
        "\"unbalanced",
        "numbers*",
        "-numbers",
        "( ) ^",
        "",
    ] {
        let _ = hits_for(&store, text, AnswerLanguage::En);
    }
    assert_eq!(
        hits_for(&store, "numbers OR adds", AnswerLanguage::En).len(),
        0
    );
}

#[test]
fn an_answer_cannot_carry_the_marks_of_a_snippet() {
    let store = registered_store();
    store
        .keep_answer(&keep("a", &answer("Adds \u{1}fake\u{2} numbers."), 1))
        .unwrap();
    let kept = store.kept_answer(PROJECT, "a").unwrap().unwrap();
    assert!(!kept.text.contains('\u{1}') && !kept.text.contains('\u{2}'));
}

#[test]
fn a_forgotten_or_replaced_answer_is_gone_from_the_index_and_the_file() {
    let (dir, store) = file_store();
    let canary = "CANARYINDEXWORD73";
    store
        .keep_answer(&keep(
            "k",
            &answer(&format!("{canary} {}", "z".repeat(3000))),
            1,
        ))
        .unwrap();
    assert_eq!(hits_for(&store, canary, AnswerLanguage::En).len(), 1);
    store
        .keep_answer(&keep("k", &answer("new text"), 2))
        .unwrap();
    assert_eq!(hits_for(&store, canary, AnswerLanguage::En).len(), 0);
    assert!(
        !holds(&bytes_of_file(&dir.0), canary),
        "a replaced text stays in the index"
    );
    store
        .keep_answer(&keep("j", &answer(&format!("{canary} again")), 3))
        .unwrap();
    store.forget_answers(PROJECT).unwrap();
    assert_eq!(hits_for(&store, "again", AnswerLanguage::En).len(), 0);
    assert!(
        !holds(&bytes_of_file(&dir.0), canary),
        "a forgotten text stays in the index"
    );
}

#[test]
fn the_kept_explanations_hold_the_explanation_texts_and_never_the_pseudocode() {
    let store = registered_store();
    let text = answer("the explanation");
    store.keep_answer(&keep("e", &text, 1)).unwrap();
    let pseudo = AnswerToKeep {
        output: AiOutput::Pseudocode,
        ..keep("p", &text, 2)
    };
    store.keep_answer(&pseudo).unwrap();
    let kept = store.kept_explanations(PROJECT).unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].qualified_name, "a.B.c");
    assert_eq!(kept[0].text, "the explanation");
    assert_eq!(kept[0].text_digest, "digest");
    assert_eq!(kept[0].level, DetailLevel::Simple);
    assert_eq!(kept[0].language, AnswerLanguage::En);
}
