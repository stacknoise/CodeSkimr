//! Golden test of `languages/kotlin/metrics.scm`: one case per counting rule of ADR 0015, run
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
        let found = by_name(&facts("kotlin", "Metrics.kt"));
        let cc = |name: &str| 1 + body(&found, name).decisions;
        assert_eq!(cc("plain"), 1);
        // if, &&, else if, ||, ?:, if-expression
        assert_eq!(cc("branches"), 7);
        assert_eq!(cc("loops"), 4); // for, while, do
        assert_eq!(cc("cases"), 3); // `1, 2 ->` counts once, `in 3..4 ->`; `else` does not
        assert_eq!(cc("guards"), 2); // `k > 1 ->`; `else` does not
        assert_eq!(cc("catches"), 3); // two catches; try and finally do not
        assert_eq!(cc("outer"), 2); // the lambda's `if` counts for outer
        assert_eq!(cc("inner"), 1); // a local function counts for itself only
        assert_eq!(cc("local"), 2);
    }

    #[test]
    fn halstead_counts_of_a_small_body() {
        let found = by_name(&facts("kotlin", "Metrics.kt"));
        let counts = |name: &str| {
            let h = body(&found, name).halstead;
            [
                h.distinct_operators,
                h.total_operators,
                h.distinct_operands,
                h.total_operands,
            ]
        };
        // `= 1` is one operand and no operator.
        assert_eq!(counts("plain"), [0, 0, 1, 1]);
        // A call counts as the operator `(`, a lambda as `->`; the lambda belongs to outer.
        let outer = counts("outer");
        assert!(outer[0] >= 3 && outer[3] > outer[2]);
    }

    #[test]
    fn callables_without_a_body_are_not_measured() {
        let found = by_name(&facts("kotlin", "Metrics.kt"));
        assert!(found["noBody"].body.is_none());
        assert!(found["area"].body.is_none());
    }

    #[test]
    fn a_secondary_constructor_is_measured() {
        let found = by_name(&facts("kotlin", "Metrics.kt"));
        assert!(found["M"].body.is_some());
    }

    #[test]
    fn the_loc_of_a_function_leaves_out_its_local_function() {
        let found = by_name(&facts("kotlin", "Metrics.kt"));
        assert_eq!(found["inner"].loc.0, 3);
        assert_eq!(found["local"].loc.0, 1);
    }

    #[test]
    fn cognitive_complexity_counts_structures_with_their_nesting() {
        let found = by_name(&facts("kotlin", "Cognitive.kt"));
        let cognitive = |name: &str| body(&found, name).cognitive;
        assert_eq!(cognitive("straight"), Some(0));
        // if (+1), for (+2), the if in it (+3)
        assert_eq!(cognitive("nested"), Some(6));
        // if (+1), else if (+1), else (+1)
        assert_eq!(cognitive("chain"), Some(3));
        // one run of `&&` (+1) and the `||` after it (+1)
        assert_eq!(cognitive("runs"), Some(2));
        // catch (+1), the if in it (+2)
        assert_eq!(cognitive("handler"), Some(3));
        // the lambda nests the if (+2) and adds nothing itself
        assert_eq!(cognitive("callbacks"), Some(2));
        // a `when` counts once, whatever its entries
        assert_eq!(cognitive("branches"), Some(1));
        // while (+1), do (+1), for (+1), the for in it (+2), the if in it (+3), `continue@outer` (+1)
        assert_eq!(cognitive("loops"), Some(9));
        // the outer if-expression (+1), the one in its branch (+2), its `else` (+1), the outer `else` (+1)
        assert_eq!(cognitive("ternaries"), Some(5));
        // the secondary constructor: if (+1), `&&` (+1)
        assert_eq!(cognitive("Cognitive"), Some(2));
        // `?:` adds nothing
        assert_eq!(cognitive("elvis"), Some(0));
    }

    #[test]
    fn parameters_are_counted_with_defaults_and_varargs() {
        let found = by_name(&facts("kotlin", "Cognitive.kt"));
        let parameters = |name: &str| body(&found, name).parameters;
        assert_eq!(parameters("straight"), Some(1));
        assert_eq!(parameters("runs"), Some(4));
        // a, b, the default value `c` and the vararg `rest`
        assert_eq!(parameters("many"), Some(4));
        // the lambda parameter `x` is not a parameter of `callbacks`
        assert_eq!(parameters("callbacks"), Some(1));
        // the secondary constructor counts its own parameter, not those of the primary one
        assert_eq!(parameters("Cognitive"), Some(1));
    }

    #[test]
    fn literals_follow_the_exceptions_of_the_rule() {
        let found = by_name(&facts("kotlin", "Literals.kt"));
        let literals = |name: &str| body(&found, name).literals;
        // 0, 1 and the long forms 0L and 1L are exceptions
        assert_eq!(literals("clean"), Some(0));
        // 0.0 and 1.0f are exceptions; only 2.5 counts
        assert_eq!(literals("floats"), Some(1));
        // 42, 0x10, 0b11 and 7L; 0 and 1 are exceptions
        assert_eq!(literals("numbers"), Some(4));
        // "x", 'y', the raw string and "tail"
        assert_eq!(literals("strings"), Some(4));
        // the empty string is an exception
        assert_eq!(literals("blank"), Some(0));
        // 99, the 2 and 50 and the 7 count, a local `val` is no exception
        assert_eq!(literals("local"), Some(4));
        // the annotation value is an exception; true, false and null are no literals; "a" is one
        assert_eq!(literals("flags"), Some(1));
        // the annotation values are exceptions; the lambda counts for its function: "lambda " and 5
        assert_eq!(literals("annotated"), Some(2));
        // a constant outside any function counts for nobody, reading it is no literal
        assert_eq!(literals("viaField"), Some(0));
        // a text with a placeholder is one literal
        assert_eq!(literals("templated"), Some(1));
    }

    #[test]
    fn highlights_compile_against_the_grammar() {
        highlights_compile("kotlin", &tree_sitter_kotlin_sg::LANGUAGE.into());
    }
}
