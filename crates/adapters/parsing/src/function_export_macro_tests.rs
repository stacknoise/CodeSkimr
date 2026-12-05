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
