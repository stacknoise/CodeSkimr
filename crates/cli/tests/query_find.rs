//! `similar` and `constants`: their arguments and their text.

use codeskimr_cli::{
    Action, ConstantsQuery, Parsed, QueryAction, QueryKind, QueryTarget, SimilarQuery, parse,
    query_text,
};
use codeskimr_i18n::Messages;
use serde_json::json;

#[cfg(test)]
fn parsed(arguments: &[&str]) -> Result<QueryAction, String> {
    let messages = Messages::load().unwrap();
    match parse(arguments.iter().copied(), &messages, "en") {
        Ok(Parsed::Run(invocation)) => match invocation.action {
            Action::Query(query) => Ok(*query),
            other => panic!("not a query: {other:?}"),
        },
        Ok(Parsed::Display(text)) => panic!("unexpected output: {text}"),
        Err(error) => Err(error.to_string()),
    }
}

#[test]
fn constants_reads_its_options() {
    assert_eq!(
        parsed(&[
            "codeskimr",
            "constants",
            "timeout",
            "--limit",
            "3",
            "--json"
        ])
        .unwrap(),
        QueryAction::Constants(ConstantsQuery {
            query: "timeout".to_owned(),
            limit: Some(3),
            offset: None,
            target: QueryTarget {
                project: None,
                json: true
            },
        })
    );
}

#[test]
fn similar_takes_a_symbol_or_a_file_with_its_language_and_nothing_else() {
    let by_symbol = parsed(&["codeskimr", "similar", "A.B", "--min-similarity", "70"]).unwrap();
    assert_eq!(
        by_symbol,
        QueryAction::Similar(SimilarQuery {
            symbol: Some("A.B".to_owned()),
            file: None,
            language: None,
            min_similarity: Some(70),
            limit: None,
            offset: None,
            target: QueryTarget::default(),
        })
    );
    let by_file = parsed(&[
        "codeskimr",
        "similar",
        "--file",
        "x.cs",
        "--language",
        "csharp",
    ])
    .unwrap();
    assert_eq!(
        by_file,
        QueryAction::Similar(SimilarQuery {
            symbol: None,
            file: Some("x.cs".to_owned()),
            language: Some("csharp".to_owned()),
            min_similarity: None,
            limit: None,
            offset: None,
            target: QueryTarget::default(),
        })
    );
}

#[test]
fn similar_refuses_a_missing_subject_both_subjects_and_a_file_without_its_language() {
    for refused in [
        vec!["codeskimr", "similar"],
        vec![
            "codeskimr",
            "similar",
            "A.B",
            "--file",
            "x.cs",
            "--language",
            "csharp",
        ],
        vec!["codeskimr", "similar", "--file", "x.cs"],
        vec!["codeskimr", "similar", "--language", "csharp"],
    ] {
        assert!(parsed(&refused).is_err(), "{refused:?}");
    }
}

#[test]
fn the_text_lists_functions_constants_and_keys_and_says_when_keys_were_not_searched() {
    let messages = Messages::load().unwrap();
    let similar = json!({"matches": [{
        "id": 3, "qualified_name": "A.B", "kind": "function", "path": "a.cs",
        "line": 4, "end_line": 9, "similarity_percent": 87
    }]});
    let text = query_text(&messages, "en", QueryKind::Similar, (&similar, None)).unwrap();
    assert!(text.contains("87 %"), "{text}");
    assert!(text.contains("a.cs:4-9"), "{text}");
    let constants = json!({
        "constants": [
            {"name": "N", "qualified_name": "A.N", "path": "a.cs", "signature": "const int N = 5;"},
            {"name": "M", "qualified_name": "A.M", "path": "a.cs", "signature": null}
        ],
        "keys": [{"name": "timeout", "kind": "config", "path": "c.toml", "line": 2}],
        "keys_searched": true
    });
    let text = query_text(&messages, "en", QueryKind::Constants, (&constants, None)).unwrap();
    assert!(text.contains("A.N  a.cs  const int N = 5;"), "{text}");
    assert!(text.contains("c.toml:2"), "{text}");
    let skipped = json!({"constants": [], "keys": [], "keys_searched": false});
    let text = query_text(&messages, "de", QueryKind::Constants, (&skipped, None)).unwrap();
    assert!(text.contains("Nichts gefunden."), "{text}");
    assert!(text.contains("nicht durchsucht"), "{text}");
}
