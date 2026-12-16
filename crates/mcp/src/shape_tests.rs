use serde_json::{Value, json};

use super::*;
use crate::consts::{TOOL_FIND_USAGES, TOOL_GET_SYMBOL};

fn arguments(value: &Value) -> Option<JsonObject> {
    value.as_object().cloned()
}

fn usages() -> Value {
    json!({
        "total": 2,
        "preliminary": true,
        "usages": [
            {"path": "a.rs", "line": 3, "column": 5, "depth": 1, "kind": "call",
             "confidence": "certain", "verified": true, "from": {"id": 1}, "to": {"id": 2}},
            {"path": "b.rs", "line": 9, "column": 1, "depth": 1, "kind": "read",
             "confidence": "probable", "verified": false, "from": {"id": 3}, "to": {"id": 2}}
        ]
    })
}

#[test]
fn the_arguments_are_taken_off_before_the_tool_sees_them() {
    let given = arguments(&json!({"symbol": "a", "detail": "compact", "fields": ["path"]}));
    let (rest, shape) = take(TOOL_FIND_USAGES, given).unwrap();
    assert_eq!(rest, arguments(&json!({"symbol": "a"})));
    assert!(shape.compact);
    assert_eq!(shape.fields, Some(vec!["path".to_owned()]));
}

#[test]
fn a_tool_without_lists_keeps_its_arguments() {
    let given = arguments(&json!({"symbol": "a", "detail": "compact"}));
    let (rest, shape) = take(TOOL_GET_SYMBOL, given.clone()).unwrap();
    assert_eq!((rest, shape), (given, Shape::default()));
}

#[test]
fn an_unknown_mode_or_a_list_of_numbers_is_refused() {
    assert!(take(TOOL_FIND_USAGES, arguments(&json!({"detail": "tiny"}))).is_err());
    assert!(take(TOOL_FIND_USAGES, arguments(&json!({"fields": [1]}))).is_err());
    assert!(take(TOOL_FIND_USAGES, arguments(&json!({"fields": "path"}))).is_err());
}

#[test]
fn compact_keeps_what_opens_and_judges_a_place_and_never_cuts_the_counts() {
    let shape = Shape {
        compact: true,
        fields: None,
    };
    let answer = apply(TOOL_FIND_USAGES, usages(), &shape);
    let first = &answer["usages"][0];
    assert_eq!(first.as_object().unwrap().len(), 6);
    assert!(first.get("column").is_none() && first.get("to").is_none());
    assert_eq!(first["verified"], json!(true));
    assert_eq!(
        (answer["total"].clone(), answer["preliminary"].clone()),
        (json!(2), json!(true))
    );
}

#[test]
fn fields_win_over_compact() {
    let shape = Shape {
        compact: true,
        fields: Some(vec!["path".to_owned(), "line".to_owned()]),
    };
    let answer = apply(TOOL_FIND_USAGES, usages(), &shape);
    assert_eq!(answer["usages"][1], json!({"path": "b.rs", "line": 9}));
}

#[test]
fn the_normal_answer_keeps_its_items_and_names_its_size() {
    let answer = apply(TOOL_FIND_USAGES, usages(), &Shape::default());
    assert_eq!(answer["usages"], usages()["usages"]);
    assert!(answer["approx_tokens"].as_u64().unwrap() > 0);
}

#[test]
fn a_compact_answer_is_smaller_than_the_normal_one() {
    let normal = apply(TOOL_FIND_USAGES, usages(), &Shape::default());
    let compact = apply(
        TOOL_FIND_USAGES,
        usages(),
        &Shape {
            compact: true,
            fields: None,
        },
    );
    assert!(compact["approx_tokens"].as_u64() < normal["approx_tokens"].as_u64());
}
