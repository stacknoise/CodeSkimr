//! Golden test of `languages/python/metrics.scm`: one case per counting rule of ADR 0015, run
//! through the analyzer, which assigns every capture to the innermost callable.

#[cfg(test)]
mod common;
#[cfg(test)]
#[path = "common/metrics.rs"]
mod support;

#[cfg(test)]
mod tests {
    use super::support::{body, by_name, facts, facts_with_calls, highlights_compile};

    #[test]
    fn a_function_that_only_builds_a_value_from_names_is_a_plain_mapping() {
        let found = by_name(&facts("python", "mapping.py"));
        let plain = |name: &str| {
            let counts = body(&found, name);
            (counts.plain_body, counts.steps > 0)
        };
        // names only: a text as argument of a call is not plain
        assert_eq!(plain("text_argument"), (Some(false), true));
        assert_eq!(plain("read"), (Some(true), true));
        assert_eq!(plain("positional"), (Some(true), true));
        assert_eq!(plain("as_dict"), (Some(true), true));
        assert_eq!(plain("computes"), (Some(false), true));
        assert_eq!(plain("branches"), (Some(false), true));
        assert_eq!(plain("lets"), (Some(false), true));
        assert_eq!(plain("arithmetic"), (Some(false), true));
        assert_eq!(plain("total"), (Some(false), true));
    }

    #[test]
    fn the_first_string_of_a_listed_call_is_not_counted() {
        let literals = |calls: &[&str]| {
            let found = by_name(&facts_with_calls("python", "literals.py", calls));
            body(&found, "translated").literals
        };
        // without a list all four strings count
        assert_eq!(literals(&[]), Some(4));
        // `self.text` is named by its last name; `ensure*` is a prefix; `other` is not listed
        assert_eq!(literals(&["text", "ensure*"]), Some(2));
    }

    #[test]
    fn decision_points_follow_the_counting_rules() {
        let found = by_name(&facts("python", "metrics.py"));
        let cc = |name: &str| 1 + body(&found, name).decisions;
        assert_eq!(cc("plain"), 1);
        // if, and, elif, or; the plain `else` does not count
        assert_eq!(cc("branches"), 5);
        assert_eq!(cc("conditional"), 2); // `x if c else y`
        // for, while (its `else` does not count), comprehension `for` and `if`
        assert_eq!(cc("loops"), 5);
        assert_eq!(cc("cases"), 3); // two cases, the wildcard `case _` does not count
        // two `except` clauses; `try`, `else` and `finally` do not count
        assert_eq!(cc("handlers"), 3);
        assert_eq!(cc("outer"), 2); // the conditional in the lambda counts for outer
        assert_eq!(cc("local"), 2); // the nested function counts for itself only
    }

    #[test]
    fn cognitive_complexity_counts_structures_with_their_nesting() {
        let found = by_name(&facts("python", "cognitive.py"));
        let cognitive = |name: &str| body(&found, name).cognitive;
        assert_eq!(cognitive("straight"), Some(0));
        // if (+1), for (+2), inner if (+3)
        assert_eq!(cognitive("nested"), Some(6));
        // if (+1), elif (+1), else (+1)
        assert_eq!(cognitive("chain"), Some(3));
        // `and` run (+1) and `or` (+1)
        assert_eq!(cognitive("runs"), Some(2));
        // except (+1), the if inside it (+2)
        assert_eq!(cognitive("handler"), Some(3));
        // the conditional expression in the lambda: +2 (nested once)
        assert_eq!(cognitive("lambdas"), Some(2));
        // match (+1); the cases add nothing
        assert_eq!(cognitive("method"), Some(1));
        assert_eq!(cognitive("looped"), Some(1));
    }

    #[test]
    fn literals_follow_the_exceptions_of_the_rule() {
        let found = by_name(&facts("python", "literals.py"));
        let literals = |name: &str| body(&found, name).literals;
        // the docstring, 0 and 1 are exceptions
        assert_eq!(literals("clean"), Some(0));
        // 42, 2.5; 0 and 1 are exceptions
        assert_eq!(literals("numbers"), Some(2));
        // "x", 'y' and the f-string
        assert_eq!(literals("strings"), Some(3));
        // the default 7; the two strings in annotations are exceptions
        assert_eq!(literals("annotated"), Some(1));
        // every part of a concatenation counts; so does a string inside an interpolation
        assert_eq!(literals("joined"), Some(2));
        assert_eq!(literals("interpolated"), Some(2));
        assert_eq!(literals("substituted"), Some(0));
        assert_eq!(literals("substituted_with_text"), Some(1));
        assert_eq!(literals("flags"), Some(0));
        // 1, 2 and 3: the 1 is an exception, a class field outside a function counts for nobody
        assert_eq!(literals("method"), Some(2));
        // the string keys of a dict and the type name of `cast` describe; only the 2 counts (ADR 0149)
        assert_eq!(literals("describing_keys"), Some(1));
        assert_eq!(literals("cast_type_name"), Some(0));
    }

    #[test]
    fn texts_that_only_describe_are_not_counted() {
        let found = by_name(&facts("python", "literals.py"));
        let literals = |name: &str| body(&found, name).literals;
        // the message of the raised exception, the docstring
        assert_eq!(literals("raising"), Some(0));
        // an interpolated message is still a message: the text is not the value
        assert_eq!(literals("raising_interpolated"), Some(0));
        // a message put together with an operator still counts: "bad "
        assert_eq!(literals("raising_computed"), Some(1));
        // the log call and the empty string
        assert_eq!(literals("describing"), Some(0));
        assert_eq!(literals("returning"), Some(1));
        // the floats 0.0 and 1.0 are exceptions, 2.5 is not
        assert_eq!(literals("weights"), Some(1));
        // the text for the parent constructor
        assert_eq!(
            body(
                &by_name(&facts("python", "literals.py")),
                "literals.Failure.__init__"
            )
            .literals,
            Some(0)
        );
    }

    #[test]
    fn a_constructor_that_only_stores_its_parameters_is_plain() {
        let found = by_name(&facts("python", "literals.py"));
        let plain = |name: &str| body(&found, name).plain_body;
        assert_eq!(plain("literals.Service.__init__"), Some(true));
        assert_eq!(plain("literals.Failure.__init__"), Some(true));
        // a call that works, and a branch, are not plain
        assert_eq!(plain("literals.Working.__init__"), Some(false));
        // a default built with `or` is wiring, too
        assert_eq!(plain("literals.Defaulted.__init__"), Some(true));
        assert_eq!(plain("literals.Branching.__init__"), Some(false));
        // fixed start values (literals, empty containers) are plain; a filled container is not
        assert_eq!(plain("literals.Seeded.__init__"), Some(true));
        assert_eq!(plain("literals.SeededFilled.__init__"), Some(false));
    }

    #[test]
    fn every_literal_is_reported_with_its_line() {
        let found = facts("python", "literals.py");
        let lines = |name: &str| -> Vec<u32> {
            let symbol = found.symbols.iter().find(|s| s.name.to_string() == name);
            found
                .literal_sites
                .iter()
                .filter(|site| Some(site.symbol) == symbol.map(|s| s.id))
                .flat_map(|site| site.lines.clone())
                .collect()
        };
        // zero-based: the two numbers share line 13, the three strings are on lines 17 and 18
        assert_eq!(lines("numbers"), [12, 12]);
        assert_eq!(lines("strings"), [16, 16, 17]);
        assert_eq!(lines("clean"), Vec::<u32>::new());
    }

    #[test]
    fn parameters_are_counted_without_the_receiver() {
        let found = by_name(&facts("python", "cognitive.py"));
        let parameters = |name: &str| body(&found, name).parameters;
        assert_eq!(parameters("straight"), Some(1));
        assert_eq!(parameters("runs"), Some(4));
        // a, b: int, c=3, *rest, **named; `self` does not count
        assert_eq!(parameters("method"), Some(5));
        assert_eq!(parameters("make"), Some(1));
    }

    #[test]
    fn halstead_counts_of_a_small_body() {
        let found = by_name(&facts("python", "metrics.py"));
        // `return 1` is one operator and one operand.
        let plain = body(&found, "plain").halstead;
        assert_eq!((plain.distinct_operators, plain.total_operators), (1, 1));
        assert_eq!((plain.distinct_operands, plain.total_operands), (1, 1));
        // A call counts as the operator `(`, a subscript as `[`.
        let calls = body(&found, "calls").halstead;
        assert!(calls.distinct_operators >= 5 && calls.total_operands > calls.distinct_operands);
    }

    #[test]
    fn the_loc_of_a_callable_leaves_out_its_nested_function() {
        let found = by_name(&facts("python", "metrics.py"));
        assert_eq!(found["local"].loc.0, 4);
        assert_eq!(found["outer"].loc.0, 3);
    }

    #[test]
    fn highlights_compile_against_the_grammar() {
        highlights_compile("python", &tree_sitter_python::LANGUAGE.into());
    }
}
