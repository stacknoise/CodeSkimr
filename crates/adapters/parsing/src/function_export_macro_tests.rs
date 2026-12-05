use super::prepare;

#[test]
fn blanks_the_export_macro_of_a_function_head() {
    let source = "GTEST_API_ std::string Name(int a) {\n  return {};\n}\n";
    let blanked = prepare(source);
    assert_eq!(blanked.len(), source.len());
    assert!(blanked.starts_with("           std::string Name"));
}

#[test]
fn keeps_what_is_no_export_macro() {
    for source in [
        "TEST_F(Suite, Name) {}\n",
        "GTEST_API_(int) f();\n",
        "  GTEST_API_ int indented();\n",
        "MAX_VALUE x;\n",
        "GTEST_API_\n",
        "int GTEST_API_ late();\n",
    ] {
        assert_eq!(prepare(source), source, "{source}");
    }
}

#[test]
fn blanks_every_line_that_has_one() {
    let source = "LUA_API int a();\nGMOCK_EXPORT void b();\n";
    let blanked = prepare(source);
    assert!(blanked.starts_with("        int a();"));
    assert!(blanked.contains("\n             void b();"));
}

#[test]
fn text_in_a_comment_or_a_string_is_blanked_but_keeps_its_width() {
    // The prepared text only feeds the parser. Documentation and signatures are read from the
    // original source, so a comment line that starts with `API` or `EXPORT` keeps its words.
    let source = "/**\nAPI change: the value.\n*/\nconst char* t = R\"(\nEXPORT the result\n)\";\n";
    let blanked = prepare(source);
    assert_eq!(blanked.len(), source.len());
    assert!(blanked.contains("\n    change: the value."));
    assert!(blanked.contains("\n       the result"));
}
