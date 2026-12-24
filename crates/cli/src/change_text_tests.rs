//! The dates of the text: the day of the epoch, a leap day, a date before 1970 and the turn of a
//! century; and the split of the open places by confidence.

use codeskimr_i18n::Messages;
use serde_json::json;

use super::{Speaker, change_lines, time_text};

#[test]
fn the_epoch_is_the_first_of_january_1970() {
    assert_eq!(time_text(0), "1970-01-01 00:00");
}

#[test]
fn a_leap_day_is_kept() {
    assert_eq!(time_text(951_782_400 + 3_600 + 120), "2000-02-29 01:02");
}

#[test]
fn a_date_before_1970_is_counted_backwards() {
    assert_eq!(time_text(-1), "1969-12-31 23:59");
    assert_eq!(time_text(-86_400 * 365), "1969-01-01 00:00");
}

#[test]
fn a_year_divisible_by_100_but_not_by_400_has_no_leap_day() {
    assert_eq!(time_text(4_107_542_400), "2100-03-01 00:00");
}

#[test]
fn the_last_day_of_a_year_and_a_current_date() {
    assert_eq!(time_text(1_798_761_600 - 60), "2026-12-31 23:59");
    assert_eq!(time_text(1_795_000_000), "2026-11-18 11:06");
}

/// The text of `change` for an answer, in English.
fn english_lines(messages: &Messages, answer: &serde_json::Value) -> String {
    let speak = Speaker {
        messages,
        language: "en",
    };
    change_lines(&speak, answer).unwrap().join("\n")
}

/// An answer with one changed symbol; `counts` are the usages: sure, probable, not touched and of
/// those the probable ones.
fn changed_answer(counts: (u32, u32, u32, u32), usages: &[serde_json::Value]) -> serde_json::Value {
    let (certain, probable, open, open_probable) = counts;
    json!({
        "base": {"snapshot": 4}, "target": {"snapshot": 5},
        "summary": {"changed_symbols": 1, "public_symbols": 1, "usages_certain": certain,
                    "usages_probable": probable, "usages_not_touched": open,
                    "usages_not_touched_probable": open_probable},
        "impact": {"items": [{
            "symbol": {"qualified_name": "Target.go"}, "cause": "changed",
            "usages": {"items": usages}
        }]},
    })
}

#[test]
fn the_text_names_the_probable_usage_and_the_split_of_the_open_places() {
    let place = |line: u32, how_sure: &str| {
        json!({"from": {"qualified_name": "Caller.go"}, "path": "caller.rs", "line": line,
               "kind": "reference", "confidence": how_sure, "status": "not_touched"})
    };
    let answer = changed_answer((2, 2, 3, 2), &[place(5, "certain"), place(11, "probable")]);
    let text = english_lines(&Messages::load().unwrap(), &answer);
    assert!(text.contains("not touched: 1 sure, 2 probable"), "{text}");
    assert!(text.contains("(not touched, probable)"), "{text}");
}

#[test]
fn a_line_that_uses_the_symbol_twice_is_one_row_with_a_count() {
    let place = |column: u32| {
        json!({"from": {"qualified_name": "Caller.go"}, "path": "caller.rs", "line": 40,
               "column": column, "kind": "reference", "confidence": "certain",
               "status": "not_touched"})
    };
    let answer = changed_answer((3, 0, 3, 0), &[place(3), place(9), place(21)]);
    let messages = Messages::load().unwrap();
    let text = english_lines(&messages, &answer);
    assert_eq!(text.matches("caller.rs:40").count(), 1, "{text}");
    assert!(text.contains("×3"), "{text}");
    let markdown = super::change_markdown(&messages, "en", &answer).unwrap();
    assert_eq!(markdown.matches("caller.rs:40").count(), 1, "{markdown}");
    assert!(markdown.contains("×3"), "{markdown}");
}

fn bridged_answer() -> serde_json::Value {
    let consumer = |status: &str| {
        json!({"from": {"qualified_name": "client.getOrder"}, "path": "web/orders.ts",
               "rule": "orders-route", "kind": "route", "contract": "GET /orders/{id}",
               "status": status})
    };
    json!({
        "base": {"snapshot": 4}, "target": {"snapshot": 5},
        "summary": {"changed_symbols": 1, "public_symbols": 1, "usages_certain": 1,
                    "usages_probable": 0, "usages_not_touched": 0,
                    "usages_not_touched_probable": 0, "usages_bridged": 2,
                    "usages_not_touched_bridged": 1},
        "impact": {"items": [{
            "symbol": {"qualified_name": "Orders.Get"}, "cause": "removed",
            "usages": {"items": []},
            "bridged": {"items": [consumer("not_touched"), consumer("adapted")]}
        }]},
    })
}

#[test]
fn the_text_lists_the_uses_over_a_bridge_apart_and_counts_them() {
    let messages = Messages::load().unwrap();
    for (language, count_line, rule_line) in [
        (
            "en",
            "2 places, 1 of them not touched",
            "bridge rule orders-route",
        ),
        (
            "de",
            "2 Stellen, davon 1 nicht angefasst",
            "Brücken-Regel orders-route",
        ),
    ] {
        let speak = Speaker {
            messages: &messages,
            language,
        };
        let text = change_lines(&speak, &bridged_answer()).unwrap().join("\n");
        assert!(text.contains(count_line), "{text}");
        assert!(text.contains(rule_line), "{text}");
        assert!(text.contains("GET /orders/{id}"), "{text}");
    }
}

#[test]
fn an_answer_without_bridge_uses_has_no_bridge_line() {
    let messages = Messages::load().unwrap();
    let speak = Speaker {
        messages: &messages,
        language: "en",
    };
    let mut answer = bridged_answer();
    answer["summary"]["usages_bridged"] = json!(0);
    answer["impact"]["items"][0]["bridged"] = json!({"items": []});
    let text = change_lines(&speak, &answer).unwrap().join("\n");
    assert!(!text.contains("bridge"), "{text}");
}

#[test]
fn the_markdown_puts_only_the_untouched_bridge_uses_on_the_checklist() {
    let messages = Messages::load().unwrap();
    let markdown = super::change_markdown(&messages, "en", &bridged_answer()).unwrap();
    assert!(
        markdown.contains("Via bridge (declared, not checked): 2, not touched: 1"),
        "{markdown}"
    );
    let items = markdown.matches("via bridge rule `orders-route`").count();
    assert_eq!(items, 1, "{markdown}");
    assert!(
        !markdown.contains("Every usage that the change can break"),
        "{markdown}"
    );
}

#[test]
fn the_markdown_names_the_symbols_of_high_attention_before_the_checklist() {
    let messages = Messages::load().unwrap();
    let mut answer = bridged_answer();
    answer["risk"] = json!([{"kind": "method", "qualified_name": "Orders.Get", "level": "high",
                             "reasons": [{"reason": "critical", "hard": true, "count": null}]}]);
    let markdown = super::change_markdown(&messages, "en", &answer).unwrap();
    let risk = markdown.find("Look at these first").expect(&markdown);
    assert!(
        markdown.contains("`Orders.Get`: marked as critical"),
        "{markdown}"
    );
    assert!(
        risk < markdown.find("### Not touched").unwrap(),
        "{markdown}"
    );
}
