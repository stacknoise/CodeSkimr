//! Tests of the branch pattern (ADR 0315; tests only).

use super::BranchPattern;
use crate::ModelError;

fn pattern(text: &str) -> BranchPattern {
    BranchPattern::new(text).unwrap()
}

#[test]
fn a_glob_matches_names_of_branches() {
    assert!(pattern("claude/*").matches("claude/fix-one"));
    assert!(pattern("claude/*").matches("claude/a/b"));
    assert!(!pattern("claude/*").matches("claud/x"));
    assert!(pattern("*").matches("anything/at/all"));
    assert!(pattern("a*b*c").matches("axxbyyc"));
    assert!(!pattern("a*b*c").matches("axxbyy"));
    assert!(pattern("exact").matches("exact"));
    assert!(!pattern("exact").matches("exactly"));
}

#[test]
fn many_wildcards_do_not_blow_up() {
    let hostile = BranchPattern::new("*a".repeat(40)).unwrap();
    assert!(!hostile.matches(&"a".repeat(39)));
}

#[test]
fn a_pattern_that_could_form_a_hostile_reference_is_refused() {
    for text in [
        "a:b", "a b", "a?", "a[b", "a\\b", "../x", "a..b", "/x", "x/", "-f", "a//b", "x.lock",
        "a@{b", "a~1", "a^", ".hidden", "end.",
    ] {
        assert_eq!(
            BranchPattern::new(text),
            Err(ModelError::Inconsistent),
            "{text:?}"
        );
    }
    assert_eq!(BranchPattern::new("  "), Err(ModelError::EmptyText));
    assert_eq!(
        BranchPattern::new("a".repeat(101)),
        Err(ModelError::TooLong)
    );
}
