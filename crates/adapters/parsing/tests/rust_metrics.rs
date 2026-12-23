//! Golden test of `languages/rust/metrics.scm`: one case per counting rule of ADR 0015, run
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
    fn a_function_that_only_builds_a_value_from_names_is_a_plain_mapping() {
        let found = by_name(&facts("rust", "mapping.rs"));
        let plain = |name: &str| {
            let counts = body(&found, name);
            (counts.plain_body, counts.steps > 0)
        };
        assert_eq!(plain("read"), (Some(true), true));
        assert_eq!(plain("shorthand"), (Some(true), true));
        assert_eq!(plain("wrapped"), (Some(true), true));
        assert_eq!(plain("with_let"), (Some(true), true));
        assert_eq!(plain("arithmetic"), (Some(false), true));
        assert_eq!(plain("lower"), (Some(false), true));
        assert_eq!(plain("computes"), (Some(false), true));
        assert_eq!(plain("branches"), (Some(false), true));
        assert_eq!(plain("lets"), (Some(false), true));
        assert_eq!(plain("sum"), (Some(false), true));
        // no step at all: the checks do not call it a mapping
        assert_eq!(plain("nothing"), (Some(true), false));
    }

    #[test]
    fn decision_points_follow_the_counting_rules() {
        let found = by_name(&facts("rust", "metrics.rs"));
        let cc = |name: &str| 1 + body(&found, name).decisions;
        assert_eq!(cc("plain"), 1);
        // if, `&&`, else if, `||`; the plain `else` does not count
        assert_eq!(cc("branches"), 5);
        assert_eq!(cc("patterns"), 3); // `if let` and `while let`
        assert_eq!(cc("loops"), 3); // for and while; `loop` does not count
        assert_eq!(cc("arms"), 3); // two arms, the wildcard arm does not count
        assert_eq!(cc("wildcard_guard"), 2); // the `&&` of the guard counts, the arm does not
        // `?`, `let ... else` and `unsafe` do not count
        assert_eq!(cc("not_counted"), 1);
        assert_eq!(cc("outer"), 2); // the closure counts for outer
        assert_eq!(cc("local"), 2); // the nested function counts for itself only
    }

    #[test]
    fn cognitive_complexity_counts_structures_with_their_nesting() {
        let found = by_name(&facts("rust", "cognitive.rs"));
        let cognitive = |name: &str| body(&found, name).cognitive;
        assert_eq!(cognitive("straight"), Some(0));
        // if (+1), for (+2 nested once), inner if (+3 nested twice)
        assert_eq!(cognitive("nested"), Some(6));
        // if (+1), else if (+1), else (+1): the `else if` is no deeper than the first `if`
        assert_eq!(cognitive("chain"), Some(3));
        // `&&` run (+1) and `||` (+1)
        assert_eq!(cognitive("runs"), Some(2));
        // the closure nests: if (+2) and else (+1)
        assert_eq!(cognitive("closure_nests"), Some(3));
        // match (+1); the arms add nothing
        assert_eq!(cognitive("method"), Some(1));
        // `||` (+1), `&&` (+1), `||` (+1): every change of operator starts a run
        assert_eq!(cognitive("mixed"), Some(3));
        // for (+1), loop (+2), if (+3), labelled break (+1)
        assert_eq!(cognitive("labelled"), Some(7));
        // while (+1); loop (+1), its if (+2), else if (+1, the body is no deeper)
        assert_eq!(cognitive("loops"), Some(5));
    }

    #[test]
    fn parameters_are_counted_without_the_receiver() {
        let found = by_name(&facts("rust", "cognitive.rs"));
        let parameters = |name: &str| body(&found, name).parameters;
        assert_eq!(parameters("straight"), Some(1));
        assert_eq!(parameters("runs"), Some(4));
        assert_eq!(parameters("method"), Some(3));
    }

    #[test]
    fn halstead_counts_of_a_small_body() {
        let found = by_name(&facts("rust", "metrics.rs"));
        // `1` is one operand and no operator.
        let plain = body(&found, "plain").halstead;
        assert_eq!((plain.distinct_operators, plain.total_operators), (0, 0));
        assert_eq!((plain.distinct_operands, plain.total_operands), (1, 1));
        // A call counts as the operator `(`, an index expression as `[`.
        let calls = body(&found, "calls").halstead;
        assert!(calls.distinct_operators >= 5 && calls.total_operands > calls.distinct_operands);
    }

    #[test]
    fn the_loc_of_a_callable_leaves_out_its_nested_function() {
        let found = by_name(&facts("rust", "metrics.rs"));
        assert_eq!(found["local"].loc.0, 3);
        assert_eq!(found["outer"].loc.0, 3);
    }

    #[test]
    fn literals_follow_the_exceptions_of_the_rule() {
        let found = by_name(&facts("rust", "literals.rs"));
        let literals = |name: &str| body(&found, name).literals;
        // 0, 1 and their suffixed forms are exceptions
        assert_eq!(literals("clean"), Some(0));
        // 0.0 and 1.0f64 are exceptions; only 2.5 counts
        assert_eq!(literals("floats"), Some(1));
        // 42, 0x10, 0b11 and 7u64; 0 and 1 are exceptions
        assert_eq!(literals("numbers"), Some(4));
        // "x", 'y' and the format string with fixed text
        assert_eq!(literals("strings"), Some(3));
        // the empty string is an exception
        assert_eq!(literals("blank"), Some(0));
        // `"{a}{b}"`, `"{a}: {}"` and `"{a}-{b}%"` hold no letter outside the placeholders; `"{{{a}}}"` has
        // braces that are no placeholder and counts
        assert_eq!(literals("joined"), Some(1));
        // the values of a local `const` and `static` are exceptions, the 2 and 50 and the 7 are not
        assert_eq!(literals("local"), Some(3));
        // what an attribute holds is an exception; true and false are no literals
        assert_eq!(literals("attributes"), Some(0));
        // the index of a tuple field is no literal
        assert_eq!(literals("tuple"), Some(0));
        // the closure counts for its function
        assert_eq!(literals("closure"), Some(1));
        // a raw string and a byte string
        assert_eq!(literals("raw"), Some(2));
        // the arguments of `cfg!` and `env!` are no literals
        assert_eq!(literals("build"), Some(0));
    }

    #[test]
    fn highlights_compile_against_the_grammar() {
        highlights_compile("rust", &tree_sitter_rust::LANGUAGE.into());
    }
}
