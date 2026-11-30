//! The places of syntax errors (`PRS-103`): stored with the file, carried over by an incremental
//! scan and replaced when a file is read again.

#[cfg(test)]
mod common;

use std::num::NonZeroU32;

use codeskimr_application::ports::{
    ProjectCatalog, ProjectRepository, SnapshotData, SnapshotStore,
};
use codeskimr_domain::{ScanMode, SyntaxProblem, SyntaxProblemKind};
use codeskimr_storage::ProjectDb;
use common::{PROJECT, TempDb, data, file, header, project, store};
use rusqlite::Connection;

#[cfg(test)]
fn problem(line: u32, kind: SyntaxProblemKind, detail: &str) -> SyntaxProblem {
    SyntaxProblem {
        kind,
        line,
        column: 4,
        detail: detail.to_owned(),
        snippet: format!("line {line}"),
    }
}

#[cfg(test)]
/// A full scan: `alpha.cs` (71) has two problems, `beta.cs` (72) none, `gamma.cs` (73) one.
fn full_scan() -> SnapshotData {
    let mut scan = data(header(10, ScanMode::Full));
    let mut alpha = file(10, 71, "alpha.cs", "h-alpha");
    alpha.syntax_problems = vec![
        problem(2, SyntaxProblemKind::Missing, ";"),
        problem(9, SyntaxProblemKind::Unexpected, "}}"),
    ];
    let mut gamma = file(10, 73, "gamma.cs", "h-gamma");
    gamma.syntax_problems = vec![problem(1, SyntaxProblemKind::Unexpected, "def (")];
    scan.files = vec![alpha, file(10, 72, "beta.cs", "h-beta"), gamma];
    scan
}

#[cfg(test)]
fn problems_of(store: &ProjectDb) -> Vec<(String, Vec<SyntaxProblem>)> {
    store
        .syntax_error_files(PROJECT)
        .unwrap()
        .into_iter()
        .map(|found| (found.path.as_str().to_owned(), found.problems))
        .collect()
}

#[test]
fn the_places_are_stored_with_their_file_and_read_back_in_order() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store.persist(full_scan()).unwrap();
    let found = problems_of(&store);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0].0, "alpha.cs");
    assert_eq!(
        found[0].1,
        vec![
            problem(2, SyntaxProblemKind::Missing, ";"),
            problem(9, SyntaxProblemKind::Unexpected, "}}"),
        ]
    );
    assert_eq!(found[1].0, "gamma.cs");
}

#[test]
fn an_incremental_scan_carries_the_places_of_unchanged_files_and_replaces_those_it_read_again() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store.persist(full_scan()).unwrap();
    // `gamma.cs` is read again (new id) and is clean now; `beta.cs` is read again and broke.
    let mut next = data(header(20, ScanMode::Incremental));
    let mut beta = file(20, 82, "beta.cs", "h-beta-2");
    beta.syntax_problems = vec![problem(5, SyntaxProblemKind::Missing, ")")];
    next.files = vec![beta, file(20, 83, "gamma.cs", "h-gamma-2")];
    store.persist(next).unwrap();
    let found = problems_of(&store);
    let paths: Vec<_> = found.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(paths, ["alpha.cs", "beta.cs"], "{found:?}");
    assert_eq!(found[0].1.len(), 2, "carried with the file");
    assert_eq!(
        found[1].1,
        vec![problem(5, SyntaxProblemKind::Missing, ")")]
    );
}

/// A file of a scan from before the places were stored has the mark and no rows: the state of the
/// next scan carries one placeless problem so that the warning still counts it, and no later scan
/// writes that stand-in down, so the screen keeps saying that the place is not stored.
#[test]
fn a_file_without_stored_places_is_counted_but_the_stand_in_is_never_stored() {
    let db = TempDb::new();
    let keep = NonZeroU32::new(3).unwrap();
    {
        let store = ProjectDb::open(&db.0, keep).unwrap();
        store.save_project(&project(1, "/work/app", &[])).unwrap();
        store.persist(full_scan()).unwrap();
    }
    Connection::open(&db.0)
        .unwrap()
        .execute_batch("DELETE FROM file_syntax_problems")
        .unwrap();
    let store = ProjectDb::open(&db.0, keep).unwrap();
    let state = store.latest_state(PROJECT).unwrap();
    let flagged: Vec<_> = state
        .files
        .iter()
        .filter(|file| file.has_syntax_errors())
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(flagged, ["alpha.cs", "gamma.cs"]);
    // The next scan takes over the unchanged files in the database, not from this state.
    let mut next = data(header(20, ScanMode::Incremental));
    next.files = vec![file(20, 84, "delta.cs", "h-delta")];
    store.persist(next).unwrap();
    let found = problems_of(&store);
    assert!(
        found.iter().all(|(_, places)| places.is_empty()),
        "{found:?}"
    );
    assert_eq!(found.len(), 2, "both files keep their mark");
}
