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

#[test]
fn the_text_names_the_probable_usage_and_the_split_of_the_open_places() {
    let place = |line: u32, how_sure: &str| {
        json!({"from": {"qualified_name": "Caller.go"}, "path": "caller.rs", "line": line,
               "kind": "reference", "confidence": how_sure, "status": "not_touched"})
    };
    let answer = json!({
        "base": {"snapshot": 4}, "target": {"snapshot": 5},
        "summary": {"changed_symbols": 1, "public_symbols": 1, "usages_certain": 2,
                    "usages_probable": 2, "usages_not_touched": 3,
                    "usages_not_touched_probable": 2},
        "impact": {"items": [{
            "symbol": {"qualified_name": "Target.go"}, "cause": "changed",
            "usages": {"items": [place(5, "certain"), place(11, "probable")]}
        }]},
    });
    let messages = Messages::load().unwrap();
    let speak = Speaker {
        messages: &messages,
        language: "en",
    };
    let text = change_lines(&speak, &answer).unwrap().join("\n");
    assert!(text.contains("not touched: 1 sure, 2 probable"), "{text}");
    assert!(text.contains("(not touched, probable)"), "{text}");
}
