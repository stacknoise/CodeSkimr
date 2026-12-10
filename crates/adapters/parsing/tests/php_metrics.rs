//! Golden test of `languages/php/metrics.scm`: one case per counting rule of ADR 0015, run
//! through the analyzer, which assigns every capture to the innermost callable.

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
        let found = by_name(&facts("php", "Metrics.php"));
        let cc = |name: &str| 1 + body(&found, name).decisions;
        assert_eq!(cc("plain"), 1);
        // if, &&, elseif, ||, ?:
        assert_eq!(cc("branches"), 6);
        assert_eq!(cc("loops"), 5); // for, foreach, while, do
        assert_eq!(cc("cases"), 3); // case 1 and case 2 count; default does not
        assert_eq!(cc("arms"), 3); // two arms with conditions; `default` does not count
        assert_eq!(cc("catches"), 3); // two catches; try and finally do not count
        assert_eq!(cc("outer"), 3); // the ?: of the closure counts for outer, and the `??`
    }

    #[test]
    fn halstead_counts_of_a_small_body() {
        let found = by_name(&facts("php", "Metrics.php"));
        // `return 1;` is one operator and one operand.
        let plain = body(&found, "plain").halstead;
        assert_eq!((plain.distinct_operators, plain.total_operators), (1, 1));
        assert_eq!((plain.distinct_operands, plain.total_operands), (1, 1));
    }

    #[test]
    fn methods_without_a_body_are_not_measured() {
        let found = by_name(&facts("php", "Metrics.php"));
        assert!(found["area"].body.is_none());
    }

    #[test]
    fn cognitive_complexity_counts_structures_with_their_nesting() {
        let found = by_name(&facts("php", "Cognitive.php"));
        let cognitive = |name: &str| body(&found, name).cognitive;
        assert_eq!(cognitive("straight"), Some(0));
        // if (+1), foreach (+2), inner if (+3), elseif (+1), else (+1)
        assert_eq!(cognitive("nested"), Some(8));
        // if (+1), one run of && (+1), one || (+1)
        assert_eq!(cognitive("chain"), Some(3));
        // if (+1), else if: its else (+1), the last else (+1)
        assert_eq!(cognitive("elseIfTwoWords"), Some(3));
    }

    #[test]
    fn highlights_compile_against_the_grammar() {
        highlights_compile("php", &tree_sitter_php::LANGUAGE_PHP.into());
    }
}
