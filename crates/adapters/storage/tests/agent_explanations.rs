//! The explanations that agents write, in the project database (ADR 0292).
#![cfg(test)]

#[cfg(test)]
mod common;

use codeskimr_application::ports::{
    AgentExplanationStore, AgentExplanationToKeep, CandidateQuery, ExplanationState, KeepOutcome,
    SnapshotData, SnapshotStore, StateCounts, SymbolHash, SymbolTarget,
};
use codeskimr_codes::Coded;
use codeskimr_domain::{
    ContentHash, Position, ScanMode, SnapshotId, Span, Symbol, SymbolId, SymbolKind, Timestamp,
    Visibility,
};
use codeskimr_storage::ProjectDb;
use common::{PROJECT, bytes_of_file, data, file, header, registered_store, symbol};

const FIRST: u64 = 10;
const SECOND: u64 = 20;
const LOT: u32 = 100;

/// A method with the given lines and visibility.
fn method(id: u64, file: u64, name: &str, lines: u32, visibility: Visibility) -> Symbol {
    let mut method = symbol(id, file, SymbolKind::Method, name, None);
    method.visibility = Some(visibility);
    method.span = Span::new(
        Position { line: 1, column: 0 },
        Position {
            line: 1 + lines,
            column: 4,
        },
    )
    .unwrap();
    method
}

fn hash_of(symbol: u64, text: &str) -> SymbolHash {
    SymbolHash {
        symbol: SymbolId::new(symbol),
        hash: ContentHash::new(text).unwrap(),
    }
}

/// One full scan with one file `path` and the symbols; `(id, hash)` gives each its hash.
fn scan(
    store: &ProjectDb,
    snapshot: u64,
    path: &str,
    symbols: Vec<Symbol>,
    hashes: &[(u64, &str)],
) {
    let mut scan: SnapshotData = data(header(snapshot, ScanMode::Full));
    scan.files = vec![file(snapshot, snapshot + 1, path, "file")];
    scan.symbols = symbols;
    scan.hashes = hashes.iter().map(|(id, hash)| hash_of(*id, hash)).collect();
    store.persist(scan).unwrap();
}

/// The store with the first scan: a public long method, a public short one, a private one.
fn seeded() -> ProjectDb {
    seeded_in(registered_store())
}

fn seeded_in(store: ProjectDb) -> ProjectDb {
    scan(
        &store,
        FIRST,
        "src/shop.cs",
        vec![
            method(101, FIRST + 1, "demo.Shop.Total", 30, Visibility::Public),
            method(102, FIRST + 1, "demo.Shop.Tax", 5, Visibility::Public),
            method(103, FIRST + 1, "demo.Shop.Round", 50, Visibility::Private),
        ],
        &[(101, "t1"), (102, "x1"), (103, "r1")],
    );
    store
}

fn query(snapshot: u64, states: &[ExplanationState]) -> CandidateQuery<'_> {
    CandidateQuery {
        project: PROJECT,
        snapshot: SnapshotId::new(snapshot),
        states,
        path_prefix: None,
        kinds: &[],
        include_tests: false,
        limit: LOT,
        offset: 0,
        changed_since: None,
        hot_paths: &[],
    }
}

fn keep<'a>(
    snapshot: u64,
    target: &'a SymbolTarget,
    text: &'a str,
    client: &'a str,
) -> AgentExplanationToKeep<'a> {
    AgentExplanationToKeep {
        project: PROJECT,
        snapshot: SnapshotId::new(snapshot),
        target,
        text,
        change_note: None,
        client_name: client,
        revision: None,
        now: Timestamp(5),
        max_rows: LOT,
    }
}

fn target(store: &ProjectDb, snapshot: u64, symbol: u64) -> SymbolTarget {
    store
        .target(SnapshotId::new(snapshot), symbol)
        .unwrap()
        .expect("the symbol is in the snapshot")
}

#[test]
fn the_list_puts_public_symbols_first_and_the_longest_of_them_before_the_rest() {
    let store = seeded();
    let page = store.candidates(&query(FIRST, &[])).unwrap();
    assert!(page.items.is_empty(), "no state asked, nothing listed");
    let all = [
        ExplanationState::Missing,
        ExplanationState::Outdated,
        ExplanationState::Current,
    ];
    let page = store.candidates(&query(FIRST, &all)).unwrap();
    let names: Vec<_> = page
        .items
        .iter()
        .map(|c| c.qualified_name.as_str())
        .collect();
    assert_eq!(
        names,
        ["demo.Shop.Total", "demo.Shop.Tax", "demo.Shop.Round"]
    );
    assert_eq!(
        page.counts,
        StateCounts {
            missing: 3,
            outdated: 0,
            current: 0
        }
    );
    assert_eq!(page.items[0].content_hash, "t1");
    assert_eq!(page.items[0].path, "src/shop.cs");
}

/// The second scan: `Total` has another hash; `fresh` adds one more symbol (id, name) with the
/// hash `f1`.
fn second_scan(store: &ProjectDb, fresh: Option<(u64, &str)>) {
    let mut symbols = vec![
        method(201, SECOND + 1, "demo.Shop.Total", 30, Visibility::Public),
        method(202, SECOND + 1, "demo.Shop.Tax", 5, Visibility::Public),
        method(203, SECOND + 1, "demo.Shop.Round", 50, Visibility::Private),
    ];
    let mut hashes = vec![(201, "t2"), (202, "x1"), (203, "r1")];
    if let Some((id, name)) = fresh {
        symbols.push(method(id, SECOND + 1, name, 9, Visibility::Public));
        hashes.push((id, "f1"));
    }
    scan(store, SECOND, "src/shop.cs", symbols, &hashes);
}

#[test]
fn a_written_text_is_current_until_the_symbol_changes_then_outdated() {
    let store = seeded();
    let total = target(&store, FIRST, 101);
    let outcome = store
        .keep(&keep(FIRST, &total, "Adds up.", "alpha"))
        .unwrap();
    assert_eq!(outcome, KeepOutcome::Written);
    let current = store
        .candidates(&query(FIRST, &[ExplanationState::Current]))
        .unwrap();
    assert_eq!(current.items.len(), 1);
    let kept = current.items[0].kept.as_ref().unwrap();
    assert_eq!(
        (kept.text.as_str(), kept.client_name.as_str()),
        ("Adds up.", "alpha")
    );
    // The code changes: a full scan with another hash for the same name.
    second_scan(&store, None);
    let todo = store
        .candidates(&query(
            SECOND,
            &[ExplanationState::Missing, ExplanationState::Outdated],
        ))
        .unwrap();
    assert_eq!(todo.counts.outdated, 1);
    assert_eq!(todo.counts.missing, 2);
    assert_eq!(todo.items[0].state, ExplanationState::Outdated);
    assert_eq!(todo.items[0].kept.as_ref().unwrap().content_hash, "t1");
}

#[test]
fn the_same_client_replaces_its_text_and_another_only_an_outdated_one() {
    let store = seeded();
    let total = target(&store, FIRST, 101);
    let write = |text: &str, client: &str| store.keep(&keep(FIRST, &total, text, client)).unwrap();
    assert_eq!(write("One.", "alpha"), KeepOutcome::Written);
    assert_eq!(write("One.", "alpha"), KeepOutcome::Unchanged);
    assert_eq!(write("Two.", "alpha"), KeepOutcome::Written);
    assert_eq!(write("Other.", "beta"), KeepOutcome::HeldByOther);
    assert_eq!(store.kept(PROJECT, &total).unwrap().unwrap().text, "Two.");
    // After a change of the code the text is outdated and anyone may replace it.
    scan(
        &store,
        SECOND,
        "src/shop.cs",
        vec![method(
            201,
            SECOND + 1,
            "demo.Shop.Total",
            30,
            Visibility::Public,
        )],
        &[(201, "t2")],
    );
    let changed = target(&store, SECOND, 201);
    let outcome = store.keep(&keep(SECOND, &changed, "New.", "beta")).unwrap();
    assert_eq!(outcome, KeepOutcome::Written);
    assert_eq!(
        store.kept(PROJECT, &changed).unwrap().unwrap().client_name,
        "beta"
    );
    assert_eq!(store.count(PROJECT).unwrap(), 1);
}

#[test]
fn a_write_deletes_the_texts_of_symbols_the_snapshot_no_longer_has() {
    let store = seeded();
    for id in [101, 102] {
        let target = target(&store, FIRST, id);
        store.keep(&keep(FIRST, &target, "Text.", "alpha")).unwrap();
    }
    assert_eq!(store.count(PROJECT).unwrap(), 2);
    scan(
        &store,
        SECOND,
        "src/shop.cs",
        vec![
            method(201, SECOND + 1, "demo.Shop.Total", 30, Visibility::Public),
            method(203, SECOND + 1, "demo.Shop.Round", 50, Visibility::Private),
        ],
        &[(201, "t1"), (203, "r1")],
    );
    let round = target(&store, SECOND, 203);
    store
        .keep(&keep(SECOND, &round, "Rounds.", "alpha"))
        .unwrap();
    // `Tax` is gone and its text with it; `Total` and the new one stay.
    assert_eq!(store.count(PROJECT).unwrap(), 2);
}

#[test]
fn a_new_text_beyond_the_limit_is_refused_but_a_replacement_is_not() {
    let store = seeded();
    let total = target(&store, FIRST, 101);
    let tax = target(&store, FIRST, 102);
    let limited = |target: &SymbolTarget, text: &'static str| {
        let mut ask = keep(FIRST, target, text, "alpha");
        ask.max_rows = 1;
        store.keep(&ask)
    };
    assert_eq!(limited(&total, "One.").unwrap(), KeepOutcome::Written);
    let refused = limited(&tax, "Two.").unwrap_err();
    assert_eq!(refused.code().entry().id, "XPL-504");
    assert_eq!(limited(&total, "Again.").unwrap(), KeepOutcome::Written);
    assert_eq!(store.count(PROJECT).unwrap(), 1);
}

#[test]
fn a_symbol_without_a_hash_or_that_is_not_there_has_no_target() {
    let store = seeded();
    assert!(store.target(SnapshotId::new(FIRST), 999).unwrap().is_none());
    let other = registered_store();
    scan(
        &other,
        FIRST,
        "src/a.cs",
        vec![method(101, FIRST + 1, "demo.A.Run", 3, Visibility::Public)],
        &[],
    );
    assert!(other.target(SnapshotId::new(FIRST), 101).unwrap().is_none());
}

#[test]
fn the_list_can_be_cut_by_path_kind_and_page() {
    let store = seeded();
    let all = [ExplanationState::Missing];
    let mut ask = query(FIRST, &all);
    ask.path_prefix = Some("src/other");
    let page = store.candidates(&ask).unwrap();
    assert_eq!(page.items.len(), 0);
    assert_eq!(page.counts.missing, 0);
    let mut ask = query(FIRST, &all);
    ask.kinds = &[SymbolKind::Class];
    assert_eq!(store.candidates(&ask).unwrap().items.len(), 0);
    let mut ask = query(FIRST, &all);
    ask.limit = 1;
    ask.offset = 1;
    let page = store.candidates(&ask).unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].qualified_name, "demo.Shop.Tax");
    assert_eq!(
        page.counts.missing, 3,
        "the counts do not depend on the page"
    );
}

#[test]
fn a_forgotten_text_is_gone() {
    let store = seeded();
    let total = target(&store, FIRST, 101);
    store.keep(&keep(FIRST, &total, "Text.", "alpha")).unwrap();
    assert!(store.forget(PROJECT, &total).unwrap());
    assert!(!store.forget(PROJECT, &total).unwrap());
    assert!(store.kept(PROJECT, &total).unwrap().is_none());
}

/// The known limit (ADR 0292): the client name is free text, so a second agent that reports the
/// same name replaces the text. The rule is a convenience, no protection.
#[test]
fn a_second_agent_that_reports_the_same_name_replaces_the_text() {
    let store = seeded();
    let total = target(&store, FIRST, 101);
    store
        .keep(&keep(FIRST, &total, "First agent.", "helper"))
        .unwrap();
    let outcome = store
        .keep(&keep(FIRST, &total, "Other agent.", "helper"))
        .unwrap();
    assert_eq!(outcome, KeepOutcome::Written);
    assert_eq!(
        store.kept(PROJECT, &total).unwrap().unwrap().text,
        "Other agent."
    );
}

fn holds(bytes: &[u8], text: &str) -> bool {
    bytes
        .windows(text.len())
        .any(|part| part == text.as_bytes())
}

/// A database file with the project registered and the first scan, and the store over it.
fn file_store() -> (common::TempDb, ProjectDb) {
    let dir = common::TempDb::new();
    let store = ProjectDb::open(&dir.0, std::num::NonZeroU32::new(3).unwrap()).unwrap();
    store
        .save_project(&common::project(1, "/work/app", &[]))
        .unwrap();
    (dir, seeded_in(store))
}

#[test]
fn a_replaced_text_is_gone_from_the_file_and_its_log() {
    let (dir, store) = file_store();
    let total = target(&store, FIRST, 101);
    let canary = "CANARY-replaced-5b2e8a";
    let old = format!("{canary} {}", "x".repeat(1400));
    store.keep(&keep(FIRST, &total, &old, "alpha")).unwrap();
    assert!(
        holds(&bytes_of_file(&dir.0), canary),
        "the test sees the text"
    );
    store.keep(&keep(FIRST, &total, "New.", "alpha")).unwrap();
    assert!(
        !holds(&bytes_of_file(&dir.0), canary),
        "the old text is still in the file"
    );
}

#[test]
fn a_forgotten_text_is_gone_from_the_file_and_its_log() {
    let (dir, store) = file_store();
    let total = target(&store, FIRST, 101);
    let canary = "CANARY-forgotten-c7d41f";
    let text = format!("{canary} {}", "y".repeat(1400));
    store.keep(&keep(FIRST, &total, &text, "alpha")).unwrap();
    assert!(
        holds(&bytes_of_file(&dir.0), canary),
        "the test sees the text"
    );
    assert!(store.forget(PROJECT, &total).unwrap());
    assert!(
        !holds(&bytes_of_file(&dir.0), canary),
        "the text is still in the file"
    );
}

#[test]
fn a_snapshot_that_is_not_the_newest_deletes_nothing() {
    let store = seeded();
    let total = target(&store, FIRST, 101);
    scan(
        &store,
        SECOND,
        "src/shop.cs",
        vec![
            method(201, SECOND + 1, "demo.Shop.Total", 30, Visibility::Public),
            method(202, SECOND + 1, "demo.Shop.Fresh", 4, Visibility::Public),
        ],
        &[(201, "t1"), (202, "f1")],
    );
    let fresh = target(&store, SECOND, 202);
    store
        .keep(&keep(SECOND, &fresh, "Fresh.", "alpha"))
        .unwrap();
    // A write that names the older snapshot must not take the text of a symbol that only the
    // newer scan has for a leftover.
    store.keep(&keep(FIRST, &total, "Total.", "alpha")).unwrap();
    assert_eq!(store.count(PROJECT).unwrap(), 2);
}

#[test]
fn a_project_that_does_not_exist_is_refused_not_reported_as_written() {
    let store = seeded();
    let total = target(&store, FIRST, 101);
    let mut ask = keep(FIRST, &total, "Text.", "alpha");
    ask.project = codeskimr_domain::ProjectId::new(99);
    assert!(store.keep(&ask).is_err());
}

#[test]
fn changed_since_lists_new_and_changed_symbols_and_counts_only_them() {
    let store = seeded();
    second_scan(&store, Some((204, "demo.Shop.Fresh")));
    let all = [ExplanationState::Missing, ExplanationState::Outdated];
    let mut changed = query(SECOND, &all);
    changed.changed_since = Some(SnapshotId::new(FIRST));
    let page = store.candidates(&changed).unwrap();
    let names: Vec<_> = page
        .items
        .iter()
        .map(|item| item.qualified_name.as_str())
        .collect();
    assert_eq!(names, ["demo.Shop.Total", "demo.Shop.Fresh"]);
    let counts = (
        page.counts.missing,
        page.counts.outdated,
        page.counts.current,
    );
    assert_eq!(counts, (2, 0, 0));
    let everything = store.candidates(&query(SECOND, &all)).unwrap();
    assert_eq!(everything.items.len(), 4);
}

#[test]
fn symbols_of_hotspot_files_come_first_in_the_order_of_the_hotspots() {
    let store = registered_store();
    let mut scan: SnapshotData = data(header(FIRST, ScanMode::Full));
    scan.files = vec![
        file(FIRST, FIRST + 1, "src/shop.cs", "file"),
        file(FIRST, FIRST + 2, "src/cart.cs", "file"),
        file(FIRST, FIRST + 3, "src/mail.cs", "file"),
    ];
    scan.symbols = vec![
        method(101, FIRST + 1, "demo.Shop.Total", 30, Visibility::Public),
        method(102, FIRST + 2, "demo.Cart.Add", 5, Visibility::Public),
        method(103, FIRST + 3, "demo.Mail.Send", 50, Visibility::Public),
    ];
    scan.hashes = vec![hash_of(101, "a"), hash_of(102, "b"), hash_of(103, "c")];
    store.persist(scan).unwrap();
    let all = [ExplanationState::Missing];
    let plain = store.candidates(&query(FIRST, &all)).unwrap();
    let names = |page: &codeskimr_application::ports::CandidatePage| -> Vec<String> {
        page.items
            .iter()
            .map(|item| item.qualified_name.clone())
            .collect()
    };
    assert_eq!(names(&plain)[0], "demo.Mail.Send");
    let hot = ["src/cart.cs".to_owned(), "src/shop.cs".to_owned()];
    let mut ordered = query(FIRST, &all);
    ordered.hot_paths = &hot;
    let page = store.candidates(&ordered).unwrap();
    assert_eq!(
        names(&page),
        ["demo.Cart.Add", "demo.Shop.Total", "demo.Mail.Send"]
    );
    assert_eq!(page.counts.missing, 3);
}
