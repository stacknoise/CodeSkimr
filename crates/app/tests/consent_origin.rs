//! Level 2 may be confirmed or revoked only by the interactive command of the composition root
//! (ADR 0033, decision 10). This is the second layer: the port already refuses a write without a
//! `ConsentGrant`, which only `level2::confirm` and `level2::revoke` can make. Here no other
//! product file may name those functions, the grant or `store_consent`, in any spelling: a path,
//! a `use` (also in braces, over several lines, with an alias or a glob) or a re-export.

#[cfg(test)]
mod product;

use std::fs;
use std::path::PathBuf;

/// Names that only the allowed files may use, compared after all white space is removed.
const FORBIDDEN: [&str; 13] = [
    "level2::confirm",
    "level2::revoke",
    "level2::*",
    "level2as",
    "store_consent",
    "ConsentGrant",
    "ConsentWriter",
    "level2::choose_container",
    "level2::release_root_daemon",
    "level2::clear_container",
    "store_container",
    "ContainerGrant",
    "ContainerWriter",
];
/// The words a `use level2::{...}` may not import.
const IMPORTS: [&str; 5] = [
    "confirm",
    "revoke",
    "choose_container",
    "release_root_daemon",
    "clear_container",
];
/// The definitions, the re-exports, the storage adapter, the one interactive command and its
/// tests (compiled only for tests), and the command `level2.revoke`.
const ALLOWED: [&str; 8] = [
    "app/src/level2_consent.rs",
    // The command `level2.revoke` (ADR 0071): the one more caller, and only of `revoke`.
    "app/src/ui_commands/level2_revoke.rs",
    "app/src/level2_consent_tests.rs",
    "application/src/level2/mod.rs",
    "application/src/ports/consent.rs",
    "application/src/ports/mod.rs",
    "storage/src/consent.rs",
    // The router over the project files: it may only forward the port call `store_consent` with
    // the finished grant to the right file; it never builds a grant (ADR 0095).
    "storage/src/set/ports.rs",
];

/// The code of a file without its comment lines and without white space.
fn squeezed(text: &str) -> String {
    let mut code = String::new();
    let mut in_block = false;
    for line in text.lines() {
        let line = line.trim();
        if in_block || line.starts_with("/*") {
            in_block = !line.contains("*/");
        } else if !line.starts_with("//") {
            code.extend(line.chars().filter(|c| !c.is_whitespace()));
        }
    }
    code
}

/// The text of every `level2::{ ... }` import in `code`.
fn braces(code: &str) -> Vec<&str> {
    code.match_indices("level2::{")
        .filter_map(|(at, open)| {
            let rest = &code[at + open.len()..];
            rest.find('}').map(|end| &rest[..end])
        })
        .collect()
}

/// Whether `text` names the way to a consent write.
fn reaches_consent(text: &str) -> bool {
    let code = squeezed(text);
    FORBIDDEN.iter().any(|name| code.contains(name))
        || braces(&code).iter().any(|list| {
            list.split(',').any(|item| {
                item.starts_with("self")
                    || IMPORTS
                        .iter()
                        .any(|word| item.split("as").next() == Some(word))
            })
        })
}

#[test]
fn the_check_sees_every_spelling_of_the_way_in() {
    let spellings = [
        "level2::confirm(&p, s, id)",
        "use codeskimr_application::level2::revoke;",
        "use codeskimr_application::level2::{\n    authorize_run,\n    confirm as c,\n};",
        "use codeskimr_application::level2 as l;",
        "use codeskimr_application::level2::*;",
        "use codeskimr_application::level2::{self as l, RunPermit};",
        "pub use crate::level2::{ConsentGrant, RunPermit};",
        "level2 :: \n  confirm(",
        "store.store_consent(&grant)",
    ];
    for spelling in spellings {
        assert!(reaches_consent(spelling), "not seen: {spelling}");
    }
    let harmless = [
        "// level2::confirm(&p, s, id)",
        "/* store_consent\n*/ let a = 1;",
        "use codeskimr_application::level2::{authorize_run, RunPermit};",
        "let confirmation = 1;",
    ];
    for text in harmless {
        assert!(!reaches_consent(text), "wrongly seen: {text}");
    }
}

#[test]
fn only_the_interactive_command_confirms_level_two() {
    let files = product::product_sources();
    assert!(files.len() > 50, "found too few files: {}", files.len());
    let offenders: Vec<_> = files
        .iter()
        .filter(|file| !ALLOWED.iter().any(|allowed| file.ends_with(allowed)))
        .filter(|file| reaches_consent(&fs::read_to_string(file).unwrap()))
        .collect();
    assert_eq!(offenders, Vec::<&PathBuf>::new());
}

/// The command `level2.revoke` may take a confirmation back and nothing else: it never names the
/// way to a confirmation or to the store of a consent (ADR 0071, decision 4).
#[test]
fn the_revoke_command_never_reaches_the_way_to_confirm() {
    let file = product::product_sources()
        .into_iter()
        .find(|file| file.ends_with("app/src/ui_commands/level2_revoke.rs"))
        .unwrap();
    let code = squeezed(&fs::read_to_string(file).unwrap());
    assert!(code.contains("level2::revoke("));
    for name in [
        "level2::confirm",
        "store_consent",
        "ConsentGrant",
        "ConsentWriter",
    ] {
        assert!(!code.contains(name), "{name}");
    }
}

/// The route and the command of the window never name the functions of the consent; they only
/// ask the server to open the window.
#[test]
fn opening_the_window_is_no_way_to_a_consent() {
    let files = product::product_sources();
    let window: Vec<_> = files
        .iter()
        .filter(|file| {
            file.ends_with("server/src/confirm_window.rs")
                || file.ends_with("app/src/confirmation_window.rs")
        })
        .collect();
    assert_eq!(window.len(), 2);
    for file in window {
        assert!(
            !reaches_consent(&fs::read_to_string(file).unwrap()),
            "{file:?}"
        );
    }
}

/// The router over the project files only forwards a finished grant: it never names the way to
/// make one (ADR 0095).
#[test]
fn the_router_of_the_project_files_only_forwards_a_grant() {
    let file = product::product_sources()
        .into_iter()
        .find(|file| file.ends_with("storage/src/set/ports.rs"))
        .unwrap();
    let code = squeezed(&fs::read_to_string(file).unwrap());
    assert!(code.contains("store_consent"));
    for name in ["level2::", "ConsentGrant::new", "ConsentWriter"] {
        assert!(!code.contains(name), "{name}");
    }
}
