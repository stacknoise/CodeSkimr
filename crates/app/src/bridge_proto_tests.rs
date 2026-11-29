//! Drafts of bridge rules from `.proto` files.

use crate::bridge_proto::drafts_from_proto;

const PROTO: &str = r#"
syntax = "proto3";
package shop;

// service Hidden { rpc Nope (A) returns (B); }
message Order { string id = 1; }

service Orders {
  /* rpc AlsoHidden (A) returns (B); */
  rpc GetOrder (OrderId) returns (Order);
  rpc Watch (OrderId) returns (stream Order) {
    option (google.api.http) = { get: "/v1/orders/{id}" };
  }
}

service Billing {
  rpc Charge(Payment) returns (Receipt);
}
"#;

#[test]
fn every_call_of_every_service_becomes_a_draft() {
    let found = drafts_from_proto(PROTO);
    let contracts: Vec<_> = found
        .drafts
        .iter()
        .map(|rule| rule.contract.as_str())
        .collect();
    assert_eq!(
        contracts,
        ["Orders/GetOrder", "Orders/Watch", "Billing/Charge"]
    );
    assert_eq!(found.skipped, 0);
    let first = &found.drafts[0];
    assert_eq!(first.name, "proto-Orders.GetOrder");
    assert_eq!(first.provider.symbols, ["*.GetOrder", "*.getOrder"]);
    assert_eq!(first.provider.language, None);
    assert!(first.is_valid());
}

#[test]
fn comments_texts_and_messages_give_no_draft() {
    let text = "message M { string rpc = 1; }\n// service S { rpc A(X) returns (Y); }\nservice = \"service S { rpc B(X) returns (Y); }\";";
    assert_eq!(drafts_from_proto(text).drafts, Vec::new());
}

#[test]
fn a_file_without_a_closing_brace_gives_what_was_read() {
    let found = drafts_from_proto("service S { rpc A(X) returns (Y);");
    assert_eq!(found.drafts.len(), 1);
    assert_eq!(drafts_from_proto("").drafts, Vec::new());
}
