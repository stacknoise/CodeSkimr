//! The stored knowledge distribution per module (ADR 0263, package 5): what is stored for whom.

#[cfg(test)]
mod common;

use std::fs;
use std::num::NonZeroU32;

use codeskimr_application::ports::GitHistoryStore;
use codeskimr_domain::{
    AuthorDisplay, CommitHash, GitBlameAuthor, GitHistorySettings, KnowledgeHolderRead,
    KnowledgeModuleRead, KnowledgeRead, StoredKnowledge,
};
use codeskimr_storage::ProjectDb;
use common::{PROJECT, TempDb, project};
use rusqlite::Connection;

const ADA: (&str, &str) = ("ada.canary@lab.example", "Ada Canary-Lovelace");
const GRACE: (&str, &str) = ("grace.canary@navy.example", "Grace Canary-Hopper");
const BIG: &str = "Shop.Orders";
const OTHER: &str = "Shop.Pricing";
const SMALL: &str = "Shop.Tiny";
const NOW: i64 = 2_000_000;

#[cfg(test)]
fn open(db: &TempDb, display: AuthorDisplay) -> ProjectDb {
    let store = ProjectDb::open(&db.0, NonZeroU32::new(3).unwrap()).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    set_display(&store, display);
    store
}

#[cfg(test)]
fn set_display(store: &ProjectDb, display: AuthorDisplay) {
    let settings = GitHistorySettings {
        display,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(PROJECT, &settings).unwrap();
}

#[cfg(test)]
fn holder(who: (&str, &str), lines: u32) -> KnowledgeHolderRead {
    KnowledgeHolderRead {
        author: GitBlameAuthor {
            email: who.0.to_owned(),
            name: who.1.to_owned(),
        },
        lines,
    }
}

#[cfg(test)]
fn module(name: &str, lines: u32, holders: Vec<KnowledgeHolderRead>) -> KnowledgeModuleRead {
    KnowledgeModuleRead {
        name: name.to_owned(),
        lines,
        files: 2,
        files_left_out: 1,
        holders,
    }
}

/// Orders: 1000 lines, Ada 700, Grace 200, 100 of nobody. Pricing: 400 lines, Ada 100, Grace 100.
/// Tiny: 50 lines, all Ada.
#[cfg(test)]
fn read() -> KnowledgeRead {
    KnowledgeRead {
        head: CommitHash::new("a".repeat(40)).unwrap(),
        depth_months: Some(12),
        partial: true,
        files_left_out: 4,
        modules: vec![
            module(BIG, 1000, vec![holder(ADA, 700), holder(GRACE, 200)]),
            module(OTHER, 400, vec![holder(ADA, 100), holder(GRACE, 100)]),
            module(SMALL, 50, vec![holder(ADA, 50)]),
        ],
    }
}

#[cfg(test)]
fn stored(store: &ProjectDb) -> StoredKnowledge {
    store.git_knowledge(PROJECT).unwrap().unwrap()
}

#[cfg(test)]
fn found<'a>(
    knowledge: &'a StoredKnowledge,
    name: &str,
) -> &'a codeskimr_domain::StoredKnowledgeModule {
    knowledge
        .modules
        .iter()
        .find(|one| one.name == name)
        .unwrap()
}

#[cfg(test)]
fn file_and_log(db: &TempDb) -> String {
    let log = format!("{}-wal", db.0.display());
    [fs::read(&db.0), fs::read(log)]
        .into_iter()
        .flatten()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect()
}

#[cfg(test)]
fn count(db: &TempDb, table: &str) -> i64 {
    let conn = Connection::open(&db.0).unwrap();
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

#[test]
fn nothing_is_stored_before_the_first_reading() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    assert_eq!(store.git_knowledge(PROJECT).unwrap(), None);
}

#[test]
fn the_sums_the_bus_factor_and_the_lines_of_nobody_are_stored_for_each_module() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    store.store_git_knowledge(PROJECT, &read(), NOW).unwrap();
    let knowledge = stored(&store);
    assert_eq!(
        (
            knowledge.computed,
            knowledge.partial,
            knowledge.files_left_out
        ),
        (NOW, true, 4)
    );
    assert_eq!(knowledge.depth_months, Some(12));
    let big = found(&knowledge, BIG);
    assert_eq!((big.lines, big.files, big.files_left_out), (1000, 2, 1));
    assert_eq!((big.nobody_lines, big.bus_factor), (100, Some(1)));
    let other = found(&knowledge, OTHER);
    assert_eq!((other.nobody_lines, other.bus_factor), (200, None));
}

#[test]
fn a_person_has_another_key_in_every_module_and_none_that_matches_a_commit_pseudonym() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    store.store_git_knowledge(PROJECT, &read(), NOW).unwrap();
    let knowledge = stored(&store);
    let (big, other) = (found(&knowledge, BIG), found(&knowledge, OTHER));
    assert_eq!(big.persons.len(), 2);
    let in_big: Vec<&str> = big
        .persons
        .iter()
        .map(|one| one.author.pseudonym.as_str())
        .collect();
    let in_other: Vec<&str> = other
        .persons
        .iter()
        .map(|one| one.author.pseudonym.as_str())
        .collect();
    for key in &in_big {
        assert!(key.starts_with("M-") && !in_other.contains(key), "{key}");
    }
    let pseudonyms = column(&db, "SELECT pseudonym FROM git_authors");
    assert!(
        in_big
            .iter()
            .all(|key| !pseudonyms.iter().any(|one| one == key))
    );
    assert_eq!(big.persons[0].lines, 700, "most lines first");
}

#[cfg(test)]
fn column(db: &TempDb, query: &str) -> Vec<String> {
    let conn = Connection::open(&db.0).unwrap();
    let mut statement = conn.prepare(query).unwrap();
    let rows = statement.query_map([], |row| row.get(0)).unwrap();
    rows.map(Result::unwrap).collect()
}

#[test]
fn the_same_keys_come_back_on_every_reading() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    store.store_git_knowledge(PROJECT, &read(), NOW).unwrap();
    let first = stored(&store);
    store
        .store_git_knowledge(PROJECT, &read(), NOW + 1)
        .unwrap();
    let second = stored(&store);
    assert_eq!(first.modules, second.modules);
    assert_eq!(
        second.computed,
        NOW + 1,
        "a new reading replaces the old one"
    );
}

#[test]
fn a_module_below_the_minimum_names_no_person() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    store.store_git_knowledge(PROJECT, &read(), NOW).unwrap();
    let knowledge = stored(&store);
    let small = found(&knowledge, SMALL);
    assert_eq!((small.persons.len(), small.bus_factor), (0, Some(1)));
}

#[test]
fn with_the_display_off_no_person_and_no_author_is_stored_but_the_sums_are() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Off);
    store.store_git_knowledge(PROJECT, &read(), NOW).unwrap();
    let knowledge = stored(&store);
    assert!(knowledge.modules.iter().all(|one| one.persons.is_empty()));
    let big = found(&knowledge, BIG);
    assert_eq!((big.nobody_lines, big.bus_factor), (100, Some(1)));
    assert_eq!(count(&db, "git_knowledge_persons"), 0);
    assert_eq!(count(&db, "git_authors"), 0);
}

#[test]
fn switching_the_display_to_off_deletes_the_persons_and_back_brings_none() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    store.store_git_knowledge(PROJECT, &read(), NOW).unwrap();
    assert!(count(&db, "git_knowledge_persons") > 0);
    set_display(&store, AuthorDisplay::Off);
    assert_eq!(count(&db, "git_knowledge_persons"), 0);
    let knowledge = stored(&store);
    assert_eq!(found(&knowledge, BIG).bus_factor, Some(1), "the sums stay");
    set_display(&store, AuthorDisplay::Name);
    assert!(
        stored(&store)
            .modules
            .iter()
            .all(|one| one.persons.is_empty())
    );
}

#[test]
fn a_name_is_stored_only_while_names_are_kept_and_never_an_address() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    store.store_git_knowledge(PROJECT, &read(), NOW).unwrap();
    let seen = file_and_log(&db);
    assert!(seen.contains(ADA.1) && !seen.contains(ADA.0));
    let quiet = TempDb::new();
    let hidden = open(&quiet, AuthorDisplay::Pseudonym);
    hidden.store_git_knowledge(PROJECT, &read(), NOW).unwrap();
    let seen = file_and_log(&quiet);
    assert!(!seen.contains(ADA.1) && !seen.contains(ADA.0) && !seen.contains(GRACE.1));
    let persons = stored(&hidden).modules[0].persons.len();
    assert_eq!(
        persons, 2,
        "the persons are there, only their names are not"
    );
}

#[test]
fn deleting_the_history_deletes_the_knowledge() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    store.store_git_knowledge(PROJECT, &read(), NOW).unwrap();
    store.clear_git_history(PROJECT).unwrap();
    assert_eq!(store.git_knowledge(PROJECT).unwrap(), None);
    for table in [
        "git_knowledge_modules",
        "git_knowledge_persons",
        "git_authors",
    ] {
        assert_eq!(count(&db, table), 0, "{table}");
    }
}
