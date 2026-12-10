//! `rules --explain`: the flag and the places it lists.

use codeskimr_cli::{Action, Parsed, QueryAction, QueryKind, parse, query_text};
use codeskimr_i18n::Messages;
use serde_json::json;

#[test]
fn explain_is_read_as_a_flag_of_rules() {
    let messages = Messages::load().unwrap();
    for (arguments, wanted) in [
        (["codeskimr", "rules", "--explain"], true),
        (["codeskimr", "rules", "--json"], false),
    ] {
        let Ok(Parsed::Run(invocation)) = parse(arguments, &messages, "en") else {
            panic!("not parsed: {arguments:?}");
        };
        let Action::Query(query) = invocation.action else {
            panic!("not a query");
        };
        let QueryAction::Rules(rules) = *query else {
            panic!("not rules");
        };
        assert_eq!(rules.explain, wanted);
    }
}

#[test]
fn explain_lists_every_place_of_a_violation_and_without_it_only_the_first() {
    let messages = Messages::load().unwrap();
    let answer = json!({
        "new": 1, "old": 0, "resolved": 0,
        "rules": [{"id": "ban", "new": 1, "total": 1, "violations": [{
            "from": "A.B", "to": "C.D", "old": false,
            "places": [
                {"path": "a.cs", "line": 3, "column": 5},
                {"path": "a.cs", "line": 9, "column": 2}
            ]
        }]}]
    });
    let plain = query_text(&messages, "en", QueryKind::Rules, (&answer, None)).unwrap();
    assert!(!plain.contains("a.cs:9:2"), "{plain}");
    let explained = query_text(&messages, "en", QueryKind::RulesExplain, (&answer, None)).unwrap();
    assert!(explained.contains("a.cs:3:5"), "{explained}");
    assert!(explained.contains("a.cs:9:2"), "{explained}");
}
