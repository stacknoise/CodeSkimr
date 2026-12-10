//! Golden test of `languages/c/flow.scm` and `languages/cpp/flow.scm` (ADR 0158, ADR 0174): the
//! statements of a function and what kind each one is, read through the port that the
//! explanation uses. What both languages read the same is checked for both.

#[cfg(test)]
#[allow(dead_code)]
#[path = "common/flow_samples.rs"]
mod samples;
#[cfg(test)]
#[path = "common/flow.rs"]
mod support;

#[cfg(test)]
mod tests {
    use codeskimr_domain::{FlowCase, FlowItem};

    use super::samples::total_items;
    use super::support::{at, else_if_items, read_as, read_in, step};

    /// The file names of a sample in each language; the extension names the language.
    const BOTH: [&str; 2] = ["order.c", "order.cpp"];

    const TOTAL: &str = "#define MAX(a, b) ((a) > (b) ? (a) : (b))
int total(struct line *lines, int n, struct discount *d) {
    int sum = 0;
    for (int i = 0; i < n; i++)
        sum += lines[i].price;
    if (d != 0 && sum > d->min)
    {
        sum -= d->amount;
    }
    return MAX(sum, 0);
}";

    /// The `switch` inside the loop of the samples below, as both languages read it.
    fn switch_in_loop() -> FlowItem {
        let case = |items| FlowCase { items };
        let switch = FlowItem::Switch {
            head: at(3, 3),
            span: at(3, 11),
            cases: vec![
                case(vec![step(5), FlowItem::Continue]),
                case(vec![FlowItem::Break]),
                case(vec![FlowItem::Return(at(10, 10))]),
            ],
            has_default: true,
        };
        FlowItem::Loop {
            head: at(2, 2),
            span: at(2, 12),
            body: vec![switch],
        }
    }

    /// A loop around a switch with a default, then what `tail` is.
    fn run_sample(tail: &str) -> String {
        format!(
            "#include <stdlib.h>
void run(int x) {{
    while (x > 0) {{
        switch (x) {{
        case 1:
            x--;
            continue;
        case 2:
            break;
        default:
            return;
        }}
    }}
{tail}
}}"
        )
    }

    #[test]
    fn a_loop_a_branch_and_a_return_read_as_the_pack_describes_them() {
        for file in BOTH {
            assert_eq!(read_as(file, TOTAL, 1, 10), Some(total_items()), "{file}");
        }
    }

    #[test]
    fn a_switch_inside_a_loop_reads_with_its_cases_and_its_default() {
        let wanted = vec![switch_in_loop(), step(13)];
        let text = run_sample("    abort();");
        assert_eq!(read_as("order.c", &text, 1, 14), Some(wanted));
    }

    #[test]
    fn a_cpp_try_reads_with_its_handlers_and_a_throw_is_an_exit() {
        let text = run_sample(
            "    try { go(); } catch (const E &e) { fix(); } catch (...) { fix(); }\n    throw 1;",
        );
        let wanted = vec![
            switch_in_loop(),
            FlowItem::Try {
                span: at(13, 13),
                body: vec![step(13)],
                handlers: vec![vec![step(13)], vec![step(13)]],
                finally: Vec::new(),
            },
            FlowItem::Throw(at(14, 14)),
        ];
        assert_eq!(read_as("order.cpp", &text, 1, 15), Some(wanted));
    }

    #[test]
    fn an_else_if_chain_nests_in_the_otherwise_way() {
        let text = "int a(int x) {
    if (x == 1)
        one();
    else if (x == 2)
        two();
    else
        other();
}";
        for file in BOTH {
            assert_eq!(
                read_as(file, text, 0, 7),
                Some(else_if_items(1, 6, 6)),
                "{file}"
            );
        }
    }

    #[test]
    fn a_do_loop_a_label_and_a_goto_are_read() {
        let text = "int a(int x) {
    do {
        x--;
    } while (x > 0);
retry:
    x++;
    if (x < 3)
        goto retry;
    return x;
}";
        let wanted = vec![
            FlowItem::Loop {
                head: at(3, 3),
                span: at(1, 3),
                body: vec![step(2)],
            },
            step(5),
            FlowItem::Branch {
                condition: at(6, 6),
                span: at(6, 7),
                then: vec![step(7)],
                otherwise: Vec::new(),
            },
            FlowItem::Return(at(8, 8)),
        ];
        for file in BOTH {
            assert_eq!(read_as(file, text, 0, 9), Some(wanted.clone()), "{file}");
        }
    }

    #[test]
    fn comments_and_declarations_are_steps_or_nothing() {
        let text = "int a(void) {
    /* a comment */
    int x = 0; // trailing
    { x++; }
    return x;
}";
        let wanted = vec![step(2), step(3), FlowItem::Return(at(4, 4))];
        for file in BOTH {
            assert_eq!(read_as(file, text, 0, 5), Some(wanted.clone()), "{file}");
        }
    }

    #[test]
    fn a_range_based_for_is_a_loop() {
        let text = "int a(const int (&xs)[3]) {
    int s = 0;
    for (int x : xs) {
        s += x;
    }
    return s;
}";
        let wanted = vec![
            step(1),
            FlowItem::Loop {
                head: at(2, 2),
                span: at(2, 4),
                body: vec![step(3)],
            },
            FlowItem::Return(at(5, 5)),
        ];
        assert_eq!(read_as("order.cpp", text, 0, 6), Some(wanted));
    }

    #[test]
    fn a_lambda_is_one_step_of_the_function_around_it() {
        let text = "int a(int n) {
    auto f = [n](int x) {
        if (x > 0) { return x; }
        return n;
    };
    return f(1);
}";
        let wanted = vec![FlowItem::Step(at(1, 4)), FlowItem::Return(at(5, 5))];
        assert_eq!(read_as("order.cpp", text, 0, 6), Some(wanted));
    }

    /// A `.h` file of a C++ project (ADR 0174) is read with the C++ query: the language comes from
    /// the scan, not from the extension.
    #[test]
    fn a_header_of_a_cpp_project_is_read_as_cpp() {
        let text = "inline int a(int x) {
    try {
        return x;
    } catch (...) {
        return 0;
    }
}";
        let wanted = vec![FlowItem::Try {
            span: at(1, 5),
            body: vec![FlowItem::Return(at(2, 2))],
            handlers: vec![vec![FlowItem::Return(at(4, 4))]],
            finally: Vec::new(),
        }];
        assert_eq!(read_in("cpp", text, 0, 6), Some(wanted));
        assert_ne!(read_in("c", text, 0, 6), read_in("cpp", text, 0, 6));
    }

    #[test]
    fn no_body_inside_the_lines_gives_nothing() {
        for file in BOTH {
            assert_eq!(read_as(file, TOTAL, 11, 11), None, "{file}");
        }
    }
}
