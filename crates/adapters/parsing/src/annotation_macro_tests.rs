use std::borrow::Cow;

use super::prepare;

#[test]
fn an_annotation_in_front_of_a_body_becomes_spaces_of_the_same_width() {
    let source = "void Run() GTEST_LOCK_EXCLUDED_(mutex_) {\n}\nint Get() const LOCKS(a, (b))\n{ }";
    let fixed = prepare(source);
    assert_eq!(
        fixed,
        "void Run()                              {\n}\nint Get() const              \n{ }"
    );
    assert_eq!(fixed.len(), source.len());
}

#[test]
fn calls_that_are_no_annotations_stay_as_they_are() {
    let source =
        "if (x) LOG(a);\nint v = F(1);\nvoid g() PLAIN(1);\nCHECK(a) << \"x\";\nfoo(1) {}";
    assert!(matches!(prepare(source), Cow::Borrowed(_)));
}

#[test]
fn an_annotation_without_a_closing_parenthesis_stays() {
    assert!(matches!(prepare("void f() MACRO(a {\n"), Cow::Borrowed(_)));
}
