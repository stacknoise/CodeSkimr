//! Drafts of bridge rules from `OpenAPI` files in YAML.

use std::fmt::Write;
use std::time::{Duration, Instant};

use crate::bridge_yaml::drafts_from_yaml;

const SPEC: &str = r#"
openapi: 3.0.0
info: {title: "Shop", version: '1'}   # flow style and a comment
x-common: &common
  responses:
    '200': {description: ok}
paths:
  /orders/{id}:
    get:
      operationId: getOrder
      <<: *common
      description: |
        a multi-line
        text
  /orders:
    post:
      operationId: createOrder
    get:
      summary: no id
---
openapi: 3.0.0
paths:
  /other:
    get:
      operationId: secondDocument
"#;

#[test]
fn operations_of_the_first_document_become_drafts() {
    let found = drafts_from_yaml(SPEC).expect("an OpenAPI file");
    let mut names: Vec<_> = found.drafts.iter().map(|rule| rule.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["openapi-createOrder", "openapi-getOrder"]);
    assert_eq!(found.skipped, 1, "the operation without an id is counted");
}

#[test]
fn a_yaml_file_that_is_no_openapi_document_gives_nothing() {
    assert_eq!(drafts_from_yaml("name: ci\non: [push]\n"), None);
    assert_eq!(drafts_from_yaml("- just\n- a list\n"), None);
    assert_eq!(drafts_from_yaml("a: [unclosed"), None);
}

#[test]
fn a_file_of_nested_aliases_is_refused_quickly() {
    let mut text =
        String::from("openapi: 3.0.0\npaths: {}\nbomb:\n  - &a0 [x, x, x, x, x, x, x, x, x]\n");
    for level in 1..30 {
        let items = vec![format!("*a{}", level - 1); 9].join(", ");
        writeln!(text, "  - &a{level} [{items}]").unwrap();
    }
    let started = Instant::now();
    assert_eq!(drafts_from_yaml(&text), None, "over the node limit");
    assert!(started.elapsed() < Duration::from_secs(2));
}

fn flat(paths: usize) -> String {
    let mut text = String::from("openapi: 3.0.0\npaths:\n");
    for number in 0..paths {
        write!(
            text,
            "  /p{number}:\n    get:\n      operationId: op{number}\n"
        )
        .unwrap();
    }
    text
}

#[test]
fn a_big_flat_file_is_read_completely() {
    let started = Instant::now();
    let found = drafts_from_yaml(&flat(20_000)).expect("within the node limit");
    eprintln!("20 000 operations read in {:?}", started.elapsed());
    assert_eq!(found.drafts.len(), 20_000);
}

#[test]
fn a_file_over_the_node_limit_is_not_read() {
    assert_eq!(drafts_from_yaml(&flat(40_000)), None);
}

#[test]
fn a_deeply_nested_file_is_refused_without_overflowing_the_stack() {
    let block = format!("openapi: 3.0.0\npaths:\n  x:\n{}", "- ".repeat(150_000));
    assert_eq!(drafts_from_yaml(&block), None);
    let flow = format!("openapi: 3.0.0\npaths: {}", "[".repeat(1_000));
    assert_eq!(drafts_from_yaml(&flow), None);
    let mut nested_maps = String::new();
    for level in 0..3_000 {
        writeln!(nested_maps, "{}a:", " ".repeat(level)).expect("writing to a string");
    }
    assert_eq!(drafts_from_yaml(&nested_maps), None);
}
