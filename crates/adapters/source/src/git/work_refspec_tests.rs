//! Tests of the reference of a followed branch (ADR 0315; tests only).

use codeskimr_domain::WorkId;

use super::work_refspec;

#[test]
fn a_branch_lands_below_the_namespace_of_its_work() {
    assert_eq!(
        work_refspec(WorkId::new(7), "claude/fix-one").unwrap(),
        "+refs/heads/claude/fix-one:refs/codeskimr/work/7/claude/fix-one"
    );
}

#[test]
fn a_hostile_name_never_forms_a_refspec() {
    for name in [
        "a:b", "*", "a*", "-f", "a b", "../x", "a..b", "x^", "x~1", "a\\b", "@{u}", "a?", "",
        "x.lock", "a//b",
    ] {
        assert!(work_refspec(WorkId::new(1), name).is_none(), "{name:?}");
    }
}
