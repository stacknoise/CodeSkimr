//! The number of arguments a call passes and the range a callable accepts (ADR 0191).

#![cfg(test)]

mod common;
mod resolving;

use std::path::Path;

use codeskimr_application::ports::FileFacts;

/// Analyzes one sample file of the pack of `language`.
fn facts_of(language: &str, file: &str) -> FileFacts {
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../../languages/{language}/tests"));
    let (mut facts, _) = resolving::resolve_files(&root.to_string_lossy(), language, &[file]);
    facts.remove(0)
}

/// The counts of the calls of `name`, in the order of the file.
fn counts_of(facts: &FileFacts, name: &str) -> Vec<Option<u16>> {
    let mut found: Vec<_> = facts
        .pending
        .iter()
        .filter(|p| p.kind == codeskimr_domain::ReferenceKind::Call && p.target.as_str() == name)
        .map(|p| (p.span.start().line, p.arguments))
        .collect();
    found.sort_unstable();
    found.into_iter().map(|(_, count)| count).collect()
}

/// The `(fewest, most)` of the callable `name`.
fn range_of(facts: &FileFacts, name: &str) -> (Option<u16>, Option<u16>) {
    let symbol = facts
        .symbols
        .iter()
        .find(|s| s.name.as_str() == name)
        .expect("symbol");
    (symbol.min_arguments, symbol.max_arguments)
}

#[test]
fn csharp_counts_every_kind_of_argument_and_ranges_follow_the_parameters() {
    let facts = facts_of("csharp", "arguments.cs");
    // `Plain(1)`, `Plain()`, named, with a comment, `out`, a conditional, a lambda, `Plain(GetValue(..))`, `this.Plain(1)`.
    assert_eq!(
        counts_of(&facts, "Plain"),
        vec![
            Some(1),
            Some(0),
            Some(1),
            Some(1),
            Some(1),
            Some(1),
            Some(1),
            Some(1),
            Some(1),
        ]
    );
    assert_eq!(counts_of(&facts, "Many"), vec![Some(3)]);
    assert_eq!(counts_of(&facts, "GetValue"), vec![Some(2)]);
    assert_eq!(range_of(&facts, "Plain"), (Some(1), Some(1)));
    assert_eq!(range_of(&facts, "Many"), (Some(0), None));
}

#[test]
fn java_counts_every_kind_of_argument_and_ranges_follow_the_parameters() {
    let facts = facts_of("java", "Arguments.java");
    assert_eq!(
        counts_of(&facts, "plain"),
        vec![Some(1), Some(0), Some(1), Some(1), Some(1), Some(1)]
    );
    assert_eq!(counts_of(&facts, "many"), vec![Some(3)]);
    assert_eq!(range_of(&facts, "plain"), (Some(1), Some(1)));
    assert_eq!(range_of(&facts, "many"), (Some(0), None));
}

#[test]
fn kotlin_counts_parenthesised_arguments_and_leaves_a_trailing_lambda_or_spread_unknown() {
    let facts = facts_of("kotlin", "Arguments.kt");
    // `plain(1)`, named, `this.plain(value(..))`, a trailing lambda, a call without parentheses, a lambda body.
    assert_eq!(
        counts_of(&facts, "plain"),
        vec![Some(1), Some(1), Some(1), None, None, Some(1)]
    );
    // `many(1, 2, 3)`, then the spread of an array.
    assert_eq!(counts_of(&facts, "many"), vec![Some(3), None]);
    assert_eq!(counts_of(&facts, "optional"), vec![Some(1)]);
    assert_eq!(counts_of(&facts, "value"), vec![Some(2)]);
    assert_eq!(range_of(&facts, "plain"), (Some(1), Some(1)));
    assert_eq!(range_of(&facts, "optional"), (Some(1), Some(2)));
    assert_eq!(range_of(&facts, "many"), (Some(0), None));
}

#[test]
fn kotlin_calls_reach_only_the_overload_with_their_number_of_arguments() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages/kotlin/tests");
    let (mut facts, found) =
        resolving::resolve_files(&root.to_string_lossy(), "kotlin", &["Overloads.kt"]);
    let facts = facts.remove(0);
    // The line of the declaration that each call of `add` reaches, with the line of the call.
    let mut reached: Vec<(u32, u32)> = found
        .iter()
        .filter(|r| r.kind == codeskimr_domain::ReferenceKind::Call)
        .filter_map(|r| {
            let target = facts.symbols.iter().find(|s| s.id == r.to)?;
            (target.name.as_str() == "add").then(|| (r.span.start().line, target.span.start().line))
        })
        .collect();
    reached.sort_unstable();
    // Lines count from 0. `add(product, 1)` and `service.add("tea", 3)` reach the two-parameter overload, `service.add("tea")` the first.
    assert_eq!(reached, vec![(4, 7), (12, 3), (16, 7)]);
}
