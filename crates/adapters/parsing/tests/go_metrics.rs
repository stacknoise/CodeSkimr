//! Golden test of `languages/go/metrics.scm`: one case per counting rule of ADR 0015 and ADR 0207,
//! run through the analyzer, which assigns every capture to the innermost callable.

#[cfg(test)]
mod common;
#[cfg(test)]
#[path = "common/metrics.rs"]
mod support;

#[cfg(test)]
mod tests {
    use super::support::{body, by_name, facts, highlights_compile};

    #[test]
    fn decision_points_follow_the_counting_rules() {
        let found = by_name(&facts("go", "Metrics.go"));
        let cc = |name: &str| 1 + body(&found, name).decisions;
        assert_eq!(cc("plain"), 1);
        // if, &&, else if, ||
        assert_eq!(cc("branches"), 5);
        // `for {}`, `for cond`, `for clause`, `for range`
        assert_eq!(cc("loops"), 5);
        // `case 1, 2`, `case 3`, the type case and the select case; `default` never counts
        assert_eq!(cc("cases"), 5);
        // the `if` of the function literal counts for outer
        assert_eq!(cc("outer"), 2);
    }

    #[test]
    fn halstead_counts_of_a_small_body() {
        let found = by_name(&facts("go", "Metrics.go"));
        // `return 1` is one operator and one operand.
        let plain = body(&found, "plain").halstead;
        assert_eq!((plain.distinct_operators, plain.total_operators), (1, 1));
        assert_eq!((plain.distinct_operands, plain.total_operands), (1, 1));
    }

    #[test]
    fn cognitive_complexity_counts_structures_with_their_nesting() {
        let found = by_name(&facts("go", "Cognitive.go"));
        let cognitive = |name: &str| body(&found, name).cognitive;
        assert_eq!(cognitive("straight"), Some(0));
        // if (+1), for (+2), inner if (+3)
        assert_eq!(cognitive("nested"), Some(6));
        // if (+1), else if (+1 for its `else`), else (+1)
        assert_eq!(cognitive("chain"), Some(3));
        // the `&&` run (+1) and `||` (+1)
        assert_eq!(cognitive("runs"), Some(2));
        // switch (+1); the cases add nothing
        assert_eq!(cognitive("branches"), Some(1));
        // for (+1), inner for (+2), if (+3), `continue outer` (+1)
        assert_eq!(cognitive("labelled"), Some(7));
        // the if in the function literal: +2 (nested once by the literal)
        assert_eq!(cognitive("callbacks"), Some(2));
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
