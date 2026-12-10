use super::person::person_name;
use crate::consts::{ENV_LOGNAME, ENV_USER, ENV_USERNAME, PERSON_NAME_MAX_CHARS};
use std::collections::HashMap;

/// An environment with the given variables.
fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    move |key| map.get(key).cloned()
}

#[test]
fn the_windows_name_wins_over_the_others() {
    let read = env(&[
        (ENV_USERNAME, "Anton"),
        (ENV_USER, "anton"),
        (ENV_LOGNAME, "a"),
    ]);
    assert_eq!(person_name(read), "Anton");
}

#[test]
fn user_and_then_logname_serve_where_there_is_no_windows_name() {
    assert_eq!(
        person_name(env(&[(ENV_USER, "anton"), (ENV_LOGNAME, "a")])),
        "anton"
    );
    assert_eq!(person_name(env(&[(ENV_LOGNAME, "anton")])), "anton");
}

#[test]
fn an_empty_name_is_skipped_and_the_rest_is_cleaned() {
    let read = env(&[(ENV_USERNAME, "  "), (ENV_USER, " an\u{0}ton \n")]);
    assert_eq!(person_name(read), "anton");
}

#[test]
fn without_a_name_it_is_local() {
    assert_eq!(person_name(env(&[])), "local");
}

#[test]
fn invisible_formatting_characters_are_dropped() {
    let read = env(&[(ENV_USERNAME, "an\u{202E}ton\u{200B}\u{FEFF}")]);
    assert_eq!(person_name(read), "anton");
}

#[test]
fn a_long_name_is_cut() {
    let long = "a".repeat(PERSON_NAME_MAX_CHARS * 2);
    let name = person_name(env(&[(ENV_USERNAME, &long)]));
    assert_eq!(name.chars().count(), PERSON_NAME_MAX_CHARS);
}

#[test]
fn soft_hyphens_marks_operators_and_tag_characters_are_dropped() {
    let read = env(&[(ENV_USERNAME, "a\u{AD}n\u{61C}t\u{206A}o\u{2065}n\u{E0041}")]);
    assert_eq!(person_name(read), "anton");
}

#[test]
fn a_name_of_invisible_characters_only_is_local() {
    let read = env(&[(ENV_USERNAME, "\u{FE0F}\u{3164}\u{FFA0}\u{180E}\u{034F}")]);
    assert_eq!(person_name(read), "local");
}

#[test]
fn auth_me_names_the_person_at_this_computer() {
    let fixture = super::tests::Fixture::new();
    let me = fixture.call("auth.me", serde_json::Value::Null).unwrap();
    assert_eq!(me["name"], super::current_person());
}
