//! Golden test of `languages/go/metrics.scm`: one case per counting rule of ADR 0015 and ADR 0207,
//! run through the analyzer, which assigns every capture to the innermost callable.
//!
//! Go is a basic-tier language until ADR 0207 package 4: without the feature `basic-grammars` its
//! grammar is not built in, so this test is not built either.
#![cfg(feature = "basic-grammars")]

#[cfg(test)]
mod common;
#[cfg(test)]
#[path = "common/metrics.rs"]
mod support;

#[cfg(test)]
mod tests {
    use super::support::{body, by_name, facts, highlights_compile};

    /// Checks every `(name, expected)` pair of `values` against what `read` finds in the body.
    fn assert_each<T: PartialEq + std::fmt::Debug>(
        found: &std::collections::HashMap<String, codeskimr_domain::SymbolCounts>,
        read: impl Fn(codeskimr_domain::BodyCounts) -> T,
        values: &[(&str, T)],
    ) {
        for (name, expected) in values {
            assert_eq!(&read(body(found, name)), expected, "{name}");
        }
    }

    #[test]
    fn decision_points_follow_the_counting_rules() {
        let found = by_name(&facts("go", "Metrics.go"));
        // cc = 1 + decisions: if, &&, else if, || / `for` in four forms / `case 1, 2`, `case 3`, the
        // type case and the select case (`default` never counts) / the `if` of the function literal
        assert_each(
            &found,
            |counts| 1 + counts.decisions,
            &[
                ("plain", 1),
                ("branches", 5),
                ("loops", 5),
                ("cases", 5),
                ("outer", 2),
            ],
        );
    }

    #[test]
    fn halstead_counts_of_a_small_body() {
        let found = by_name(&facts("go", "Metrics.go"));
        // `return 1` is one operator and one operand.
        let plain = body(&found, "plain").halstead;
        let counts = [
            plain.distinct_operators,
            plain.total_operators,
            plain.distinct_operands,
            plain.total_operands,
        ];
        assert_eq!(counts, [1, 1, 1, 1]);
    }

    #[test]
    fn cognitive_complexity_counts_structures_with_their_nesting() {
        let found = by_name(&facts("go", "Cognitive.go"));
        // nested: if (+1), for (+2), inner if (+3); chain: if, the `else` before `else if`, `else`;
        // runs: the `&&` run and `||`; branches: the switch once; labelled: for (+1), inner for
        // (+2), if (+3), `continue outer` (+1); callbacks: the if in the function literal (+2)
        assert_each(
            &found,
            |counts| counts.cognitive,
            &[
                ("straight", Some(0)),
                ("nested", Some(6)),
                ("chain", Some(3)),
                ("runs", Some(2)),
                ("branches", Some(1)),
                ("labelled", Some(7)),
                ("callbacks", Some(2)),
            ],
        );
    }

    #[test]
    fn parameters_are_counted_by_name_and_without_the_receiver() {
        let found = by_name(&facts("go", "Metrics.go"));
        let parameters = |name: &str| body(&found, name).parameters;
        // a, b, c and the variadic `rest`
        assert_eq!(parameters("params"), Some(4));
        assert_eq!(parameters("unnamed"), Some(2));
        assert_eq!(parameters("method"), Some(1));
    }

    #[test]
    fn literals_follow_the_exceptions_of_the_rule() {
        let found = by_name(&facts("go", "Metrics.go"));
        // 42, 2.5, "x" and 'y'; 0, 1, 0.0, "" and the value of a local const are exceptions
        assert_eq!(body(&found, "literals").literals, Some(4));
    }

    #[test]
    fn highlights_compile_against_the_grammar() {
        highlights_compile("go", &tree_sitter_go::LANGUAGE.into());
    }
}
