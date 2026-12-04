//! Golden test of `languages/c/metrics.scm`: one case per counting rule of ADR 0015 and ADR 0048,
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
        let found = by_name(&facts("c", "metrics.c"));
        let cc = |name: &str| 1 + body(&found, name).decisions;
        assert_eq!(cc("plain"), 1);
        // if, &&, else if, ||, ?:
        assert_eq!(cc("branches"), 6);
        assert_eq!(cc("loops"), 4); // for, while, do
        assert_eq!(cc("cases"), 3); // case 1 and case 2 count each; default does not
    }

    #[test]
    fn halstead_counts_of_a_small_body() {
        let found = by_name(&facts("c", "metrics.c"));
        // `return 1;` is one operator and one operand.
        let plain = body(&found, "plain").halstead;
        assert_eq!((plain.distinct_operators, plain.total_operators), (1, 1));
        assert_eq!((plain.distinct_operands, plain.total_operands), (1, 1));
        // calls and subscripts count as operators, names and numbers as operands
        let calls = body(&found, "calls").halstead;
        assert!(calls.distinct_operators >= 5, "{calls:?}");
        assert!(calls.total_operands > calls.distinct_operands, "{calls:?}");
    }

    #[test]
    fn cognitive_complexity_counts_structures_with_their_nesting() {
        let found = by_name(&facts("c", "cognitive.c"));
        let cognitive = |name: &str| body(&found, name).cognitive;
        assert_eq!(cognitive("straight"), Some(0));
        // if (+1), for (+2), inner if (+3)
        assert_eq!(cognitive("nested"), Some(6));
        // if (+1), else if (+1 for its `else`), else (+1)
        assert_eq!(cognitive("chain"), Some(3));
        // the `&&` run (+1) and `||` (+1)
        assert_eq!(cognitive("runs"), Some(2));
        // switch (+1); the labels add nothing
        assert_eq!(cognitive("branches"), Some(1));
        // the conditional (+1), if (+1), goto (+1)
        assert_eq!(cognitive("jumps"), Some(3));
        // while (+1), do (+2), nothing for the `n--`
        assert_eq!(cognitive("loopy"), Some(3));
    }

    #[test]
    fn parameters_are_counted_with_varargs_and_without_void() {
        let found = by_name(&facts("c", "cognitive.c"));
        let parameters = |name: &str| body(&found, name).parameters;
        assert_eq!(parameters("straight"), Some(1));
        assert_eq!(parameters("runs"), Some(4));
        // `fmt` and the `...`
        assert_eq!(parameters("varargs"), Some(2));
        // a function that returns a pointer counts its parameters too
        assert_eq!(parameters("pointer"), Some(2));
        // `(void)` is no parameter
        assert_eq!(parameters("none"), Some(0));
    }

    #[test]
    fn literals_follow_the_exceptions_of_the_rule() {
        let found = by_name(&facts("c", "literals.c"));
        let literals = |name: &str| body(&found, name).literals;
        // 0 and 1 are exceptions
        assert_eq!(literals("clean"), Some(0));
        // 42, 0x10 and 017
        assert_eq!(literals("numbers"), Some(3));
        // 0.0 and 1.0f are exceptions; only 2.5 counts
        assert_eq!(literals("floats"), Some(1));
        // "x" (a pointer to const is no const object), "z", 'y' and the concatenation once
        assert_eq!(literals("strings"), Some(4));
        // the value of a local `const` is an exception; 98 counts
        assert_eq!(literals("constant"), Some(1));
    }

    #[test]
    fn highlights_compile_against_the_grammar() {
        highlights_compile("c", &tree_sitter_c::LANGUAGE.into());
    }
}
