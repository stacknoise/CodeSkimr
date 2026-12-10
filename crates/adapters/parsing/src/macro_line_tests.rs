use std::borrow::Cow;

use super::prepare;

#[test]
fn a_line_with_only_a_macro_call_becomes_spaces_of_the_same_width() {
    let source =
        "GTEST_DISABLE_MSC_WARNINGS_PUSH_(4100)\nnamespace testing {}\n  BEGIN_NS(a, (b))  \n";
    let fixed = prepare(source);
    assert_eq!(
        fixed,
        "                                      \nnamespace testing {}\n                    \n"
    );
    assert_eq!(fixed.len(), source.len());
}

#[test]
fn calls_with_a_semicolon_a_body_or_lower_case_stay_as_they_are() {
    let source =
        "  FOO(1);\nTEST(Suite, Name)\n{\n}\nbar(2)\nvoid f()\nint x = BAR(1)\n#define M(x)\n";
    assert!(matches!(prepare(source), Cow::Borrowed(_)));
}

#[test]
fn an_unbalanced_call_stays_as_it_is() {
    assert!(matches!(prepare("FOO(a))\nBAR((a)\n"), Cow::Borrowed(_)));
}

#[test]
fn multi_byte_text_keeps_its_offsets() {
    let source = "// Größe\nPUSH_(1)\nint a;";
    assert_eq!(prepare(source).len(), source.len());
}

#[test]
fn a_call_in_the_first_column_with_a_semicolon_is_blanked_but_an_indented_one_stays() {
    let source = "DEFINE_ACTION(bool, false);\nvoid f() {\n  CHECK_(x);\n}\n";
    let fixed = prepare(source);
    assert!(fixed.starts_with("                           \nvoid f()"));
    assert!(fixed.contains("  CHECK_(x);"));
    assert_eq!(fixed.len(), source.len());
}

#[test]
fn a_comment_behind_the_call_does_not_hide_it() {
    let fixed = prepare("MACRO_(unsigned long, 0);  // NOLINT\nint x;\n");
    assert!(fixed.starts_with("                       "));
    assert!(fixed.contains("// NOLINT"));
    assert!(fixed.ends_with("int x;\n"));
}

#[test]
fn a_slash_pair_inside_an_argument_is_no_comment_and_leaves_the_line_alone() {
    let source = "URL_(\"http://example.org\");\nint x;\n";
    assert!(matches!(prepare(source), Cow::Borrowed(_)));
}
