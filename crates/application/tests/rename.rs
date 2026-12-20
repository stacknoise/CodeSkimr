//! The pure parts of the rename preview: names, whole-word matching and the kind of a text line.

use codeskimr_application::rename::{
    TextHit, TextKind, classify, find_word, is_valid_name, ordered_by_kind,
};

#[test]
fn a_new_name_is_letters_digits_and_underscores_not_starting_with_a_digit() {
    for good in ["Submit", "_x", "a1", "Größe", "snake_case"] {
        assert!(is_valid_name(good), "{good}");
    }
    for bad in ["", " ", "1a", "a b", "a-b", "a.b", "a()"] {
        assert!(!is_valid_name(bad), "{bad:?}");
    }
}

#[test]
fn a_word_is_found_only_as_a_whole() {
    assert_eq!(find_word("x.PlaceOrder(y)", "PlaceOrder"), Some(2));
    assert_eq!(
        find_word("PlaceOrderAsync(); _PlaceOrder; PlaceOrder", "PlaceOrder"),
        Some(32)
    );
    assert_eq!(find_word("PlaceOrder2 xPlaceOrder", "PlaceOrder"), None);
    assert_eq!(find_word("anything", ""), None);
    assert_eq!(find_word("ÄPlaceOrder", "PlaceOrder"), None);
}

#[test]
fn a_line_is_told_by_its_file_and_by_how_it_is_written() {
    let name = "PlaceOrder";
    let kind = |path: &str, line: &str| classify(path, line, name);
    assert_eq!(
        kind("docs/api.md", "POST /orders calls PlaceOrder"),
        TextKind::Documentation
    );
    assert_eq!(
        kind("Api/appsettings.JSON", "\"audit\": [\"PlaceOrder\"]"),
        TextKind::Configuration
    );
    assert_eq!(kind("a.cs", "nameof(PlaceOrder)"), TextKind::Nameof);
    assert_eq!(
        kind("a.cs", "    // PlaceOrder is called twice"),
        TextKind::Comment
    );
    assert_eq!(kind("a.py", "# PlaceOrder"), TextKind::Comment);
    assert_eq!(kind("a.cs", "Log(\"PlaceOrder failed\");"), TextKind::Text);
    assert_eq!(
        kind("a.cs", "var m = \"x\"; PlaceOrder(m);"),
        TextKind::Unresolved
    );
    assert_eq!(
        kind("a.cs", "Task<OrderId> PlaceOrder(Order order);"),
        TextKind::Unresolved
    );
    assert_eq!(kind("Makefile", "PlaceOrder:"), TextKind::Unresolved);
}

fn hit(path: &str, line: u32, kind: TextKind) -> TextHit {
    TextHit {
        path: path.to_owned(),
        line,
        text: String::new(),
        kind,
        container: None,
    }
}

#[test]
fn the_text_hits_come_by_kind_with_the_code_first_and_the_comments_last() {
    let all = vec![
        hit("a.cs", 1, TextKind::Comment),
        hit("a.cs", 2, TextKind::Text),
        hit("b.md", 1, TextKind::Documentation),
        hit("b.cs", 7, TextKind::Unresolved),
        hit("c.cs", 3, TextKind::Comment),
        hit("c.cs", 9, TextKind::Unresolved),
        hit("d.json", 1, TextKind::Configuration),
        hit("e.cs", 1, TextKind::Nameof),
    ];
    let (hits, kinds) = ordered_by_kind(all, 100);
    let order: Vec<_> = hits
        .iter()
        .map(|hit| (hit.path.as_str(), hit.line))
        .collect();
    // Within a kind the order of paths and lines stays.
    assert_eq!(
        order,
        [
            ("b.cs", 7),
            ("c.cs", 9),
            ("e.cs", 1),
            ("d.json", 1),
            ("b.md", 1),
            ("a.cs", 2),
            ("a.cs", 1),
            ("c.cs", 3)
        ]
    );
    assert_eq!(
        kinds,
        [
            (TextKind::Unresolved, 2),
            (TextKind::Nameof, 1),
            (TextKind::Configuration, 1),
            (TextKind::Documentation, 1),
            (TextKind::Text, 1),
            (TextKind::Comment, 2)
        ]
    );
}

#[test]
fn the_cut_keeps_the_best_hits_and_the_counts_stay_whole() {
    let all = vec![
        hit("a.cs", 1, TextKind::Comment),
        hit("b.cs", 1, TextKind::Comment),
        hit("c.cs", 1, TextKind::Unresolved),
    ];
    let (hits, kinds) = ordered_by_kind(all, 1);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].kind, TextKind::Unresolved);
    assert_eq!(kinds, [(TextKind::Unresolved, 1), (TextKind::Comment, 2)]);
}
