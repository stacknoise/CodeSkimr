use super::prepare;

#[test]
fn the_annotation_of_a_function_type_becomes_spaces_of_the_same_width() {
    let source = "fun f(a: @Slot () -> Unit, b: (@Slot (Int) -> Unit)? = null) {}";
    let fixed = prepare(source);
    assert_eq!(
        fixed,
        "fun f(a:       () -> Unit, b: (      (Int) -> Unit)? = null) {}"
    );
    assert_eq!(fixed.len(), source.len());
}

#[test]
fn annotations_with_arguments_or_on_declarations_stay_as_they_are() {
    let source = "@Slot(1) class A\n@Slot fun f() {}\n@Slot (x) { }\nval r = @Slot() -> 1";
    assert!(matches!(prepare(source), std::borrow::Cow::Borrowed(_)));
}

#[test]
fn nested_parameter_lists_are_skipped_as_a_whole() {
    let fixed = prepare("x: @A.B (  (Int) -> Int, String ) -> Unit");
    assert!(fixed.starts_with("x:     "));
    assert!(fixed.ends_with("(  (Int) -> Int, String ) -> Unit"));
}

#[test]
fn multi_byte_text_keeps_its_offsets() {
    let source = "// Größe\nval a: @Slot () -> Unit";
    assert_eq!(prepare(source).len(), source.len());
}

#[test]
fn a_match_in_a_string_or_a_comment_is_blanked_with_the_same_width() {
    let source = "val s = \"@Slot () -> Unit\" // @Slot () -> Unit";
    let fixed = prepare(source);
    assert_eq!(fixed.len(), source.len());
    assert_eq!(fixed, "val s = \"      () -> Unit\" //       () -> Unit");
}
