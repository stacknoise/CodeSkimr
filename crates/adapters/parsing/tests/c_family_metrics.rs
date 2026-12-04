//! Golden test of `languages/c/metrics.scm` and `languages/cpp/metrics.scm`: one case per
//! counting rule of ADR 0015 and ADR 0048, run through the analyzer, which assigns every capture
//! to the innermost callable. The fixtures of both languages have the same names and, where the
//! languages agree, the same functions, so one table checks both.

#[cfg(test)]
mod common;
#[cfg(test)]
#[path = "common/metrics.rs"]
mod support;

#[cfg(test)]
mod tests {
    use codeskimr_domain::BodyCounts;

    use super::support::{body, by_name, facts, highlights_compile};

    /// The language and the extension of its fixtures.
    const BOTH: [(&str, &str); 2] = [("c", "c"), ("cpp", "cpp")];
    const CPP: [(&str, &str); 1] = [("cpp", "cpp")];

    /// Checks one count of the callables named in `cases` in the fixture `stem` of each language.
    fn check(
        languages: &[(&str, &str)],
        stem: &str,
        pick: fn(&BodyCounts) -> Option<u32>,
        cases: &[(&str, u32)],
    ) {
        for (language, extension) in languages {
            let found = by_name(&facts(language, &format!("{stem}.{extension}")));
            for (name, wanted) in cases {
                let got = pick(&body(&found, name));
                assert_eq!(got, Some(*wanted), "{language}: {name}");
            }
        }
    }

    #[test]
    fn decision_points_follow_the_counting_rules() {
        // if, &&, else if, ||, ?:; for, while, do; case 1 and case 2 count each, default not
        let cases = [("plain", 1), ("branches", 6), ("loops", 4), ("cases", 3)];
        check(
            &BOTH,
            "metrics",
            |counts| Some(1 + counts.decisions),
            &cases,
        );
    }

    #[test]
    fn the_additions_of_cpp_count_as_decision_points() {
        // the range-based for, two catch clauses, `and` and `or`, the ?: of a lambda
        let cases = [("ranges", 2), ("handlers", 3), ("words", 3), ("lambdas", 2)];
        check(&CPP, "metrics", |counts| Some(1 + counts.decisions), &cases);
    }

    #[test]
    fn halstead_counts_of_a_small_body() {
        for (language, extension) in BOTH {
            let found = by_name(&facts(language, &format!("metrics.{extension}")));
            // `return 1;` is one operator and one operand
            let plain = body(&found, "plain").halstead;
            assert_eq!((plain.distinct_operators, plain.total_operators), (1, 1));
            assert_eq!((plain.distinct_operands, plain.total_operands), (1, 1));
            // calls and subscripts count as operators, names and numbers as operands
            let calls = body(&found, "calls").halstead;
            assert!(calls.distinct_operators >= 5, "{language}: {calls:?}");
            assert!(calls.total_operands > calls.distinct_operands, "{language}");
        }
    }

    #[test]
    fn cognitive_complexity_counts_structures_with_their_nesting() {
        let cases = [
            ("straight", 0),
            // if (+1), for (+2), inner if (+3)
            ("nested", 6),
            // if (+1), else if (+1 for its `else`), else (+1)
            ("chain", 3),
            // the `&&` run (+1) and `||` (+1)
            ("runs", 2),
            // switch (+1); the labels add nothing
            ("branches", 1),
            // the conditional (+1), if (+1), goto (+1)
            ("jumps", 3),
            // while (+1), do (+2), nothing for the `n--`
            ("loopy", 3),
        ];
        check(&BOTH, "cognitive", |counts| counts.cognitive, &cases);
    }

    #[test]
    fn cognitive_complexity_of_the_additions_of_cpp() {
        let cases = [
            // the if (+1) in the try, catch (+1), its if (+2); `try` nests nothing
            ("catching", 4),
            // the lambda nests its if once: +2
            ("callbacks", 2),
            // range-based for (+1), if (+2)
            ("ranges", 3),
        ];
        check(&CPP, "cognitive", |counts| counts.cognitive, &cases);
    }

    #[test]
    fn parameters_are_counted_with_varargs_and_without_void() {
        let cases = [
            ("straight", 1),
            ("runs", 4),
            // `fmt` and the `...`
            ("varargs", 2),
            // a function that returns a pointer counts its parameters too
            ("pointer", 2),
            // `(void)` is no parameter
            ("none", 0),
        ];
        check(&BOTH, "cognitive", |counts| counts.parameters, &cases);
        // a reference function and a default value count, a parameter pack is one parameter
        let cpp = [("ref", 2), ("pack", 1)];
        check(&CPP, "cognitive", |counts| counts.parameters, &cpp);
    }

    #[test]
    fn literals_follow_the_exceptions_of_the_rule() {
        let cases = [
            // 0 and 1 are exceptions
            ("clean", 0),
            // 42, 0x10 and 017
            ("numbers", 3),
            // 0.0 and 1.0f are exceptions; only 2.5 counts
            ("floats", 1),
            // "x" (a pointer to const is no const object), "z", 'y' and the concatenation once
            ("strings", 4),
            // the empty string is an exception
            ("blank", 0),
            // the value of a local `const` is an exception; 98 counts
            ("constant", 1),
        ];
        check(&BOTH, "literals", |counts| counts.literals, &cases);
        // 7 counts; `nullptr` is no literal here
        check(&CPP, "literals", |counts| counts.literals, &[("words", 1)]);
    }

    #[test]
    fn highlights_compile_against_the_grammar() {
        highlights_compile("c", &tree_sitter_c::LANGUAGE.into());
        highlights_compile("cpp", &tree_sitter_cpp::LANGUAGE.into());
    }
}
