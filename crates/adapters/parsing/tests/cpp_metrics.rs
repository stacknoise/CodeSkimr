//! Golden test of `languages/cpp/metrics.scm`: one case per counting rule of ADR 0015 and ADR 0048,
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
        let found = by_name(&facts("cpp", "metrics.cpp"));
        let cc = |name: &str| 1 + body(&found, name).decisions;
        assert_eq!(cc("plain"), 1);
        // if, &&, else if, ||, ?:
        assert_eq!(cc("branches"), 6);
        assert_eq!(cc("loops"), 4); // for, while, do
        assert_eq!(cc("cases"), 3); // case 1 and case 2 count each; default does not
    }

    #[test]
    fn halstead_counts_of_a_small_body() {
        let found = by_name(&facts("cpp", "metrics.cpp"));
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
    fn the_additions_of_cpp_count_as_decision_points() {
        let found = by_name(&facts("cpp", "metrics.cpp"));
        let cc = |name: &str| 1 + body(&found, name).decisions;
        assert_eq!(cc("ranges"), 2); // the range-based for
        assert_eq!(cc("handlers"), 3); // two catch clauses
        assert_eq!(cc("words"), 3); // `and`, `or`
        assert_eq!(cc("lambdas"), 2); // the ?: in the lambda counts for the function around it
    }

    #[test]
    fn cognitive_complexity_counts_structures_with_their_nesting() {
        let found = by_name(&facts("cpp", "cognitive.cpp"));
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
        // if (+2 inside the try? no: `try` nests nothing), the if (+1), catch (+1), its if (+2)
        assert_eq!(cognitive("catching"), Some(4));
        // the lambda nests its if once: +2
        assert_eq!(cognitive("callbacks"), Some(2));
        // range-based for (+1), if (+2)
        assert_eq!(cognitive("ranges"), Some(3));
    }

    #[test]
    fn parameters_are_counted_with_varargs_and_without_void() {
        let found = by_name(&facts("cpp", "cognitive.cpp"));
        let parameters = |name: &str| body(&found, name).parameters;
        assert_eq!(parameters("straight"), Some(1));
        assert_eq!(parameters("runs"), Some(4));
        // `fmt` and the `...`
        assert_eq!(parameters("varargs"), Some(2));
        // a function that returns a pointer counts its parameters too
        assert_eq!(parameters("pointer"), Some(2));
        // `(void)` is no parameter
        assert_eq!(parameters("none"), Some(0));
        // a reference function counts its parameters, one with a default value too
        assert_eq!(parameters("ref"), Some(2));
        // a parameter pack is one parameter
        assert_eq!(parameters("pack"), Some(1));
    }

    #[test]
    fn literals_follow_the_exceptions_of_the_rule() {
        let found = by_name(&facts("cpp", "literals.cpp"));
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
        // 7; `nullptr` is no literal here
        assert_eq!(literals("words"), Some(1));
    }

    #[test]
    fn highlights_compile_against_the_grammar() {
        highlights_compile("cpp", &tree_sitter_cpp::LANGUAGE.into());
    }
}
