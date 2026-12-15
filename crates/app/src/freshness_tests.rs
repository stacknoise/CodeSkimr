//! Which paths differ from the snapshot (ADR 0232).

use codeskimr_application::ports::{DiscoveredFile, PreviousState, SkippedFile};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    ContentHash, FileId, LanguageId, Loc, RelativePath, SnapshotId, SourceFile,
};

use crate::freshness::changed_paths;

fn path(text: &str) -> RelativePath {
    RelativePath::new(text).unwrap()
}

fn hash(text: &str) -> ContentHash {
    ContentHash::new(text).unwrap()
}

fn language() -> LanguageId {
    LanguageId::new("csharp").unwrap()
}

fn stored(name: &str, content: &str) -> SourceFile {
    SourceFile {
        id: FileId::new(1),
        snapshot: SnapshotId::new(1),
        path: path(name),
        language: language(),
        content_hash: hash(content),
        loc: Loc(1),
        syntax_problems: Vec::new(),
        legacy_text: false,
    }
}

fn found(name: &str, content: &str, changed: bool) -> DiscoveredFile {
    DiscoveredFile {
        path: path(name),
        language: language(),
        content_hash: hash(content),
        changed,
    }
}

fn left_out(name: &str, content: &str) -> SkippedFile {
    SkippedFile {
        path: path(name),
        language: language(),
        content_hash: hash(content),
        code: ErrorCode::UnexpectedInternalError,
    }
}

#[test]
fn a_folder_as_the_scan_saw_it_differs_in_no_path() {
    let state = PreviousState {
        files: vec![stored("a.cs", "1"), stored("b.cs", "2")],
        ..PreviousState::default()
    };
    let now = [found("a.cs", "1", false), found("b.cs", "2", false)];
    assert_eq!(changed_paths(&now, &state), Vec::<String>::new());
}

#[test]
fn changed_new_and_removed_files_are_named_in_order() {
    let state = PreviousState {
        files: vec![
            stored("a.cs", "1"),
            stored("b.cs", "2"),
            stored("gone.cs", "3"),
        ],
        ..PreviousState::default()
    };
    let now = [
        found("b.cs", "22", true),
        found("a.cs", "1", false),
        found("new.cs", "4", true),
    ];
    assert_eq!(changed_paths(&now, &state), ["b.cs", "gone.cs", "new.cs"]);
}

#[test]
fn a_file_left_out_for_good_is_no_change_unless_it_changed() {
    let state = PreviousState {
        skipped: vec![left_out("big.cs", "5"), left_out("bigger.cs", "6")],
        ..PreviousState::default()
    };
    // The adapter takes both for new; one is as the scan stored it.
    let now = [found("big.cs", "5", true), found("bigger.cs", "66", true)];
    assert_eq!(changed_paths(&now, &state), ["bigger.cs"]);
}

#[test]
fn a_left_out_file_that_went_away_is_a_change() {
    let state = PreviousState {
        skipped: vec![left_out("big.cs", "5")],
        ..PreviousState::default()
    };
    assert_eq!(changed_paths(&[], &state), ["big.cs"]);
}
