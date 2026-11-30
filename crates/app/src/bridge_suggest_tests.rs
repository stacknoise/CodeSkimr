//! Drafts of bridge rules from `OpenAPI` files.

use crate::bridge_suggest::drafts_from_openapi;

const SPEC: &str = r#"{
  "openapi": "3.0.0",
  "paths": {
    "/orders/{id}": {
      "parameters": [],
      "get": { "operationId": "getOrder" },
      "delete": { "operationId": "deleteOrder" }
    },
    "/orders": {
      "post": { "operationId": "createOrder" },
      "get": { "summary": "no id" }
    }
  }
}"#;

#[test]
fn every_operation_with_an_id_becomes_a_route_draft() {
    let found = drafts_from_openapi(SPEC).unwrap();
    let contracts: Vec<_> = found
        .drafts
        .iter()
        .map(|rule| rule.contract.as_str())
        .collect();
    assert_eq!(
        contracts,
        ["POST /orders", "GET /orders/{id}", "DELETE /orders/{id}"]
    );
    assert_eq!(found.skipped, 1);
    let first = &found.drafts[1];
    assert_eq!(first.name, "openapi-getOrder");
    assert_eq!(first.provider.symbols, ["*.getOrder", "*.GetOrder"]);
    assert_eq!(first.provider.language, None);
    assert!(first.is_valid());
}

#[test]
fn two_operations_with_one_id_give_one_draft() {
    let text = r#"{"swagger":"2.0","paths":{"/a":{"get":{"operationId":"x"}},"/b":{"get":{"operationId":"x"}}}}"#;
    assert_eq!(drafts_from_openapi(text).unwrap().drafts.len(), 1);
}

#[test]
fn a_file_that_is_no_interface_gives_nothing() {
    assert!(drafts_from_openapi("{\"name\": \"package\"}").is_none());
    assert!(drafts_from_openapi("not json").is_none());
    assert!(drafts_from_openapi("{\"openapi\":\"3\"}").is_none());
}

#[test]
fn a_document_with_many_operations_is_read_in_linear_time() {
    let paths: Vec<String> = (0..20_000)
        .map(|number| format!("\"/p{number}\":{{\"get\":{{\"operationId\":\"op{number}\"}}}}"))
        .collect();
    let text = format!("{{\"openapi\":\"3\",\"paths\":{{{}}}}}", paths.join(","));
    let started = std::time::Instant::now();
    let found = drafts_from_openapi(&text).expect("an OpenAPI file");
    assert_eq!(found.drafts.len(), 20_000);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(20),
        "the check for repeated ids must not compare every pair"
    );
}
