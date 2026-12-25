//! Benchmark of the quick search (blueprint 16.1: under 10 ms per keystroke). It runs the query
//! behind `search.query` on a snapshot with the symbols of a 100k-line project. The queries are
//! what a user types one character after the other, from one letter to a whole name.

use std::hint::black_box;
use std::process::ExitCode;

use codeskimr_application::ports::{
    AiAnswer, AiOutput, AnswerLanguage, AnswerQuery, AnswerToKeep, DetailLevel,
    EXPLAIN_ANSWERS_MAX_PER_PROJECT, ExplainAnswerStore,
};
use codeskimr_domain::{ProjectId, SnapshotId, Timestamp};
use codeskimr_storage::ProjectDb;
use criterion::Criterion;

mod common;

use common::{SNAPSHOT, SYMBOLS, symbol};

/// Number of hits the quick search shows.
const LIMIT: u32 = 20;
/// Number of name parts.
const PART_COUNT: usize = 8;
/// Name parts the symbol names are made of, so that short queries match many symbols.
const PARTS: [&str; PART_COUNT] = [
    "parse", "scan", "build", "index", "render", "load", "find", "check",
];
/// Characters of one kept answer in the benchmark of the search over the answers.
const ANSWER_CHARS: usize = 5_000;
/// The words of the query over the kept answers.
const ANSWER_QUERY: &str = "scan index";
/// The longest query the benchmark types: a part of a name that exists many times.
const TYPED: &str = "scanindex";

fn name(id: u64) -> String {
    let count = PART_COUNT as u64;
    let part = |digit: u64| {
        let at =
            usize::try_from((id / count.pow(u32::try_from(digit).unwrap_or_default())) % count)
                .unwrap_or_default();
        PARTS.get(at).copied().unwrap_or_default()
    };
    format!("{}{}_{id}", part(0), part(1))
}

fn store() -> Option<ProjectDb> {
    common::store(
        1,
        (1..=SYMBOLS)
            .filter_map(|id| symbol(id, &name(id)))
            .collect(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
}

/// One keystroke: the search for the first `typed` characters of the query.
fn keystroke(store: &ProjectDb, typed: usize) -> Option<()> {
    let query: String = TYPED.chars().take(typed).collect();
    black_box(
        store
            .search(SnapshotId::new(SNAPSHOT), &query, LIMIT)
            .ok()?,
    );
    Some(())
}

/// Every how many answers one holds the words of the query: a query of whole words matches a part
/// of the answers, not all of them.
const MATCH_EVERY: u64 = 4;
/// The word the filler of an answer is made of.
const FILLER: &str = "the ";

/// The text of the kept answer number `id`: filler, and the words of the query in every
/// `MATCH_EVERY`th answer.
fn answer_text(id: u64) -> String {
    let mut text = String::with_capacity(ANSWER_CHARS);
    if id.is_multiple_of(MATCH_EVERY) {
        text.push_str(ANSWER_QUERY);
        text.push(' ');
    }
    while text.len() < ANSWER_CHARS {
        text.push_str(FILLER);
    }
    text
}

/// A store with the most kept answers a project holds.
fn answers_store(store: &ProjectDb) -> Option<()> {
    for id in 0..u64::from(EXPLAIN_ANSWERS_MAX_PER_PROJECT) {
        let key = format!("key-{id}");
        let answer = AiAnswer {
            text: answer_text(id),
            model: "model".to_owned(),
            cut_off: false,
        };
        store
            .keep_answer(&AnswerToKeep {
                project: ProjectId::new(1),
                key: &key,
                qualified_name: "a.B.c",
                path: "src/b.rs",
                text_digest: "digest",
                output: AiOutput::Explanation,
                level: DetailLevel::Simple,
                language: AnswerLanguage::En,
                answer: &answer,
                now: Timestamp(i64::try_from(id).ok()?),
            })
            .ok()?;
    }
    Some(())
}

/// One search over the kept answers.
fn answers(store: &ProjectDb) -> Option<()> {
    black_box(
        store
            .search_answers(&AnswerQuery {
                project: ProjectId::new(1),
                text: ANSWER_QUERY,
                language: AnswerLanguage::En,
            })
            .ok()?,
    );
    Some(())
}

/// Symbols of the large project for the window of a filtered search (#2243).
const LARGE_SYMBOLS: u64 = 300_000;
/// The hits `search_symbols` fetches when a kind or path filter is set (`SEARCH_FILTER_FETCH`).
const FILTER_WINDOW: u32 = 1_000;
/// The query of the window benchmark: a part of the names that exists many times.
const WINDOW_QUERY: &str = "scanindex";

/// A store with `LARGE_SYMBOLS` symbols, to measure what the window of 1000 hits costs.
fn large_store() -> Option<ProjectDb> {
    common::store(
        1,
        (1..=LARGE_SYMBOLS)
            .filter_map(|id| symbol(id, &name(id)))
            .collect(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
}

/// The search for the query with `limit` hits: one page against the window of a filter.
fn windowed(store: &ProjectDb, limit: u32) -> Option<()> {
    black_box(
        store
            .search(SnapshotId::new(SNAPSHOT), WINDOW_QUERY, limit)
            .ok()?,
    );
    Some(())
}

fn filter_window(c: &mut Criterion) -> Option<()> {
    let store = large_store()?;
    windowed(&store, LIMIT)?;
    let mut group = c.benchmark_group("search_window_300k");
    group.bench_function("page_20", |b| b.iter(|| windowed(&store, LIMIT)));
    group.bench_function("filter_window_1000", |b| {
        b.iter(|| windowed(&store, FILTER_WINDOW));
    });
    group.finish();
    Some(())
}

fn searches(c: &mut Criterion) -> Option<()> {
    let store = store()?;
    keystroke(&store, 1)?;
    let mut group = c.benchmark_group("search");
    for (name, typed) in [("typed_1", 1), ("typed_3", 3), ("typed_9", TYPED.len())] {
        group.bench_function(name, |b| b.iter(|| keystroke(&store, typed)));
    }
    answers_store(&store)?;
    answers(&store)?;
    group.bench_function("explanations_500", |b| b.iter(|| answers(&store)));
    group.finish();
    Some(())
}

fn main() -> ExitCode {
    common::run(|c| searches(c).and(filter_window(c)))
}
