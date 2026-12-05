use std::borrow::Cow;

use super::prepare;

#[test]
fn the_export_macro_of_a_type_head_becomes_spaces_of_the_same_width() {
    let source = "class GTEST_API_ Test : public Base {};\nstruct LUA_API node { int a; };";
    let fixed = prepare(source);
    assert_eq!(
        fixed,
        "class            Test : public Base {};\nstruct         node { int a; };"
    );
    assert_eq!(fixed.len(), source.len());
}

#[test]
fn types_without_a_macro_stay_as_they_are() {
    let source = "class Test {};\nclass RGB final {};\nenum class RGB : int {};\nclass API;\nstruct A b;\nstruct NODE_T n = {1};\nenum COLOR c = RED;";
    assert!(matches!(prepare(source), Cow::Borrowed(_)));
}

#[test]
fn a_name_in_capitals_with_a_following_name_is_the_only_trigger() {
    let fixed = prepare("enum COLOR_API Color { Red };\nunion DLL_EXPORT Value { int a; };");
    assert!(fixed.starts_with("enum           Color"));
    assert!(fixed.contains("union            Value {"));
}

#[test]
fn multi_byte_text_keeps_its_offsets() {
    let source = "// Größe\nclass MY_API Box {};";
    assert_eq!(prepare(source).len(), source.len());
}

#[test]
fn an_attribute_behind_the_macro_is_part_of_the_head() {
    let fixed = prepare("class GTEST_API_ [[nodiscard]] Result { int a; };");
    assert_eq!(fixed, "class            [[nodiscard]] Result { int a; };");
}

#[test]
fn a_macro_behind_an_attribute_is_blanked_too() {
    let source = "class [[nodiscard]] GTEST_EMPTY_BASE NiceMock\n    : public Base {};";
    let fixed = prepare(source);
    assert_eq!(fixed.len(), source.len());
    assert!(fixed.starts_with("class [[nodiscard]]                  NiceMock"));
    assert!(matches!(
        prepare("class [[nodiscard]] Plain : public Base {};\nclass [[nodiscard]] NODE Name;"),
        Cow::Borrowed(_)
    ));
}
