//! The limits of the name and the note of a release are written twice, in the domain and in the
//! form of the web UI; this test keeps them equal (ADR 0290).

use codeskimr_domain::{ReleaseName, ReleaseNote};

const WEB_CONSTS: &str = include_str!("../../../web/src/features/scan/consts.ts");

#[cfg(test)]
/// The number in the line `export const <name> = <number>;` of the web constants.
fn web_limit(name: &str) -> usize {
    let line = WEB_CONSTS
        .lines()
        .find(|line| line.contains(&format!("const {name} =")))
        .unwrap();
    line.split('=')
        .nth(1)
        .unwrap()
        .trim()
        .trim_end_matches(';')
        .parse()
        .unwrap()
}

#[test]
fn the_name_of_the_web_form_is_the_longest_one_the_domain_accepts() {
    let longest = web_limit("RELEASE_NAME_MAX");
    assert!(ReleaseName::new("n".repeat(longest)).is_ok());
    assert!(ReleaseName::new("n".repeat(longest + 1)).is_err());
}

#[test]
fn the_note_of_the_web_form_is_the_longest_one_the_domain_accepts() {
    let longest = web_limit("RELEASE_NOTE_MAX");
    assert!(ReleaseNote::new("n".repeat(longest)).is_ok());
    assert!(ReleaseNote::new("n".repeat(longest + 1)).is_err());
}
