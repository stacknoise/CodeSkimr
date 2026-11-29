//! The text of `bridges` before and after the first scan.

use codeskimr_i18n::Messages;
use serde_json::json;

use super::bridges_lines;
use crate::speech::Speaker;

fn lines(answer: &serde_json::Value) -> Vec<String> {
    let messages = Messages::load().unwrap();
    let speak = Speaker {
        messages: &messages,
        language: "en",
    };
    bridges_lines(&speak, answer).unwrap()
}

fn rule() -> serde_json::Value {
    json!({
        "name": "totals", "kind": "name", "contract": "shop asks calculator",
        "links": 0, "code": null, "sample": []
    })
}

#[test]
fn before_the_first_scan_the_rules_are_listed_without_a_count() {
    let text = lines(&json!({ "scanned": false, "rules": [rule()] }));
    assert!(text[0].contains("no scan yet"), "{text:?}");
    assert!(
        text[1].contains("totals (name, shop asks calculator)"),
        "{text:?}"
    );
    assert!(!text.join("\n").contains("0 link"), "{text:?}");
}

#[test]
fn after_a_scan_a_rule_with_no_links_says_so() {
    let text = lines(&json!({ "scanned": true, "rules": [rule()] }));
    assert!(text[0].contains("0 links"), "{text:?}");
}

#[test]
fn without_rules_the_text_says_where_they_go() {
    let text = lines(&json!({ "scanned": true, "rules": [] }));
    assert!(text[0].contains(".codeskimr.toml"), "{text:?}");
}
