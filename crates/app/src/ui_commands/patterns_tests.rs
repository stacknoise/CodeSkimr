//! `patterns.find` through the path the server takes: a small TypeScript project is scanned with
//! the real language pack, and the places of the patterns come from its symbols and references.

use std::fs;

use serde_json::{Value, json};

use super::stats_tests::project;
use super::tests::Fixture;

const OBSERVER: &str = "export interface OrderObserver {\n  update(event: string): void;\n}\n\nexport class MailObserver implements OrderObserver {\n  update(event: string): void {}\n}\n\nexport class AuditObserver implements OrderObserver {\n  update(event: string): void {}\n}\n\nexport class EventBus {\n  private observers: OrderObserver[] = [];\n  subscribe(observer: OrderObserver): void {\n    this.observers.push(observer);\n  }\n}\n";

const DECORATOR: &str = "export interface Coffee {\n  cost(): number;\n}\n\nexport class MilkDecorator implements Coffee {\n  constructor(private inner: Coffee) {}\n  cost(): number {\n    return this.inner.cost();\n  }\n}\n";

fn places<'a>(answer: &'a Value, pattern: &str) -> Vec<&'a Value> {
    answer["places"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|place| place["pattern"] == pattern)
        .collect()
}

#[test]
fn an_observer_and_a_decorator_are_found_with_their_roles() {
    let fixture = Fixture::installed(None);
    fs::write(fixture.root.path().join("app/bus.ts"), OBSERVER).unwrap();
    fs::write(fixture.root.path().join("app/coffee.ts"), DECORATOR).unwrap();
    let id = project(&fixture);
    let answer = fixture
        .call("patterns.find", json!({ "project": id }))
        .unwrap();
    let observer = places(&answer, "observer");
    let role_of = |name: &str| {
        observer
            .iter()
            .find(|place| {
                place["qualified_name"]
                    .as_str()
                    .is_some_and(|n| n.ends_with(name))
            })
            .map(|place| place["role"].clone())
    };
    assert_eq!(role_of("OrderObserver"), Some(json!("base")), "{answer}");
    assert_eq!(role_of("MailObserver"), Some(json!("variant")), "{answer}");
    assert_eq!(role_of("EventBus"), Some(json!("holder")), "{answer}");
    assert!(
        observer
            .iter()
            .all(|place| place["certainty"] == "probable" && place["experimental"] == true),
        "{answer}"
    );
    let decorator = places(&answer, "decorator");
    assert!(
        decorator.iter().any(|place| place["role"] == "wrapper"
            && place["qualified_name"]
                .as_str()
                .is_some_and(|n| n.ends_with("MilkDecorator"))),
        "{answer}"
    );
    assert!(
        decorator.iter().all(|place| place["experimental"] == true),
        "{answer}"
    );
    assert_eq!(answer["truncated"], false, "{answer}");
}

#[test]
fn a_project_without_a_pattern_answers_with_an_empty_list() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let answer = fixture
        .call("patterns.find", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["places"], json!([]), "{answer}");
}

#[test]
fn the_places_follow_the_sort_that_the_input_names() {
    let fixture = Fixture::installed(None);
    fs::write(fixture.root.path().join("app/bus.ts"), OBSERVER).unwrap();
    let id = project(&fixture);
    let by_role = |descending: bool| {
        let answer = fixture
            .call(
                "patterns.find",
                json!({ "project": id, "sort": { "column": "role", "descending": descending } }),
            )
            .unwrap();
        places(&answer, "observer")
            .iter()
            .map(|place| place["role"].clone())
            .collect::<Vec<_>>()
    };
    let (up, mut down) = (by_role(false), by_role(true));
    down.reverse();
    let refused = fixture.call(
        "patterns.find",
        json!({ "project": id, "sort": { "column": "nonsense" } }),
    );
    assert_eq!(
        (up.len() > 1, up == down, refused.is_err()),
        (true, true, true)
    );
}
