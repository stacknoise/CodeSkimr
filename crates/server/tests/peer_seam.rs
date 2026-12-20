//! The peer seam of `BoundServer` (the method that serves with a fixed peer) is for tests (issue
//! #531): it sets the peer address that the loopback check of the confirmation route and of the pairing
//! route (ADR 0261) look at.
//! Nothing else in the repository may call it (program code, build scripts, tools), or a caller
//! could claim to be somebody else.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

/// Where the seam is defined and where it is used, relative to the workspace root.
const ALLOWED: [&str; 3] = [
    "crates/server/src/server.rs",
    "crates/server/tests/common/editors.rs",
    "crates/server/tests/confirm_window.rs",
];
/// Folders that hold no source of the repository.
const SKIPPED: [&str; 4] = ["target", ".git", "node_modules", "web"];

/// The name of the seam, built so that this file does not contain it as one word.
fn seam() -> String {
    ["serve", "as", "peer"].join("_")
}

fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let skipped = path
            .file_name()
            .is_some_and(|name| SKIPPED.iter().any(|skip| name == *skip));
        if path.is_dir() && !skipped {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// The files of the repository that contain `name`, relative to the workspace root, sorted.
fn users_of(name: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let users = users_in(&root, name);
    assert!(users.len() >= 2, "the scan found no sources");
    users
}

/// The same for the folder `root`.
fn users_in(root: &Path, name: &str) -> Vec<String> {
    let mut files = Vec::new();
    rust_files(root, &mut files);
    let mut users: Vec<String> = files
        .iter()
        .filter(|path| fs::read_to_string(path).is_ok_and(|text| text.contains(name)))
        .filter_map(|path| path.strip_prefix(root).ok())
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .collect();
    users.sort();
    users
}

#[test]
fn only_the_definition_and_the_test_of_the_route_use_the_peer_seam() {
    let users = users_of(&seam());
    assert_eq!(users, ALLOWED, "{users:?}");
}

/// The proof of the UI (ADR 0153) is made by one function. Only the guard of the server may call
/// it, after it checked the headers, the token and the peer; a second caller would let a command
/// that requires the proof run without it.
const PROOF_ALLOWED: [&str; 2] = [
    "crates/application/src/registry/command.rs",
    "crates/server/src/guard.rs",
];

/// The name of the function that makes the proof, built so that this file does not contain it.
fn proof_maker() -> String {
    ["att", "ested"].concat()
}

#[test]
fn only_the_guard_of_the_server_makes_the_proof_of_the_ui() {
    let users = users_of(&proof_maker());
    assert_eq!(users, PROOF_ALLOWED, "{users:?}");
}

#[test]
fn the_scan_finds_a_caller_that_does_not_belong_there() {
    let root = std::env::temp_dir().join(format!("codeskimr-seam-{}", std::process::id()));
    fs::create_dir_all(root.join("crates/other")).unwrap();
    let name = proof_maker();
    fs::write(
        root.join("crates/other/lib.rs"),
        format!("fn f() {{ x::{name}(); }}"),
    )
    .unwrap();
    let users = users_in(&root, &name);
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(users, ["crates/other/lib.rs"]);
}
