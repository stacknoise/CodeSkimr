//! Golden test of `languages/cpp/flow.scm` (ADR 0158, ADR 0174): the statements of a function and
//! what kind each one is, read through the port that the explanation uses.

#[cfg(test)]
#[path = "common/flow.rs"]
mod support;

#[cfg(test)]
mod tests {
    use codeskimr_domain::{FlowCase, FlowItem};

    use super::support::{at, else_if_items, read_as, step};

    const FILE: &str = "order.cpp";

    const TOTAL: &str = "#define MAX(a, b) ((a) > (b) ? (a) : (b))
int total(const line *lines, int n, const discount *d) {
    int sum = 0;
    for (int i = 0; i < n; i++)
        sum += lines[i].price;
    if (d != 0 && sum > d->min)
    {
        sum -= d->amount;
    }
    return MAX(sum, 0);
}";

    const RUN: &str = "#include <stdlib.h>
void run(int x) {
    while (x > 0) {
        switch (x) {
        case 1:
            x--;
            continue;
        case 2:
            break;
        default:
            return;
        }
    }
    try { go(); } catch (const E &e) { fix(); } catch (...) { fix(); }
    throw 1;
}";

    /// A step, a loop, a branch and a return after them.
    fn total_items() -> Vec<FlowItem> {
        vec![
            step(2),
            FlowItem::Loop {
                head: at(3, 3),
                body: vec![step(4)],
            },
            FlowItem::Branch {
                condition: at(5, 5),
                then: vec![step(7)],
                otherwise: Vec::new(),
            },
            FlowItem::Return(at(9, 9)),
        ]
    }

    #[test]
    fn a_loop_a_branch_and_a_return_read_as_the_pack_describes_them() {
        assert_eq!(read_as(FILE, TOTAL, 1, 10), Some(total_items()));
    }

    #[test]
    fn a_switch_inside_a_loop_reads_with_its_cases_and_its_default() {
        let switch = FlowItem::Switch {
            head: at(3, 3),
            cases: vec![
                FlowCase {
                    items: vec![step(5), FlowItem::Continue],
                },
                FlowCase {
                    items: vec![FlowItem::Break],
                },
                FlowCase {
                    items: vec![FlowItem::Return(at(10, 10))],
                },
            ],
            has_default: true,
        };
        let wanted = vec![
            FlowItem::Loop {
                head: at(2, 2),
                body: vec![switch],
            },
            FlowItem::Try {
                body: vec![step(13)],
                handlers: vec![vec![step(13)], vec![step(13)]],
                finally: Vec::new(),
            },
            FlowItem::Throw(at(14, 14)),
        ];
        assert_eq!(read_as(FILE, RUN, 1, 15), Some(wanted));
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
        assert_eq!(read_as(FILE, text, 0, 7), Some(else_if_items(1)));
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
                body: vec![step(2)],
            },
            step(5),
            FlowItem::Branch {
                condition: at(6, 6),
                then: vec![step(7)],
                otherwise: Vec::new(),
            },
            FlowItem::Return(at(8, 8)),
        ];
        assert_eq!(read_as(FILE, text, 0, 9), Some(wanted));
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
        assert_eq!(read_as(FILE, text, 0, 5), Some(wanted));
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
                body: vec![step(3)],
            },
            FlowItem::Return(at(5, 5)),
        ];
        assert_eq!(read_as(FILE, text, 0, 6), Some(wanted));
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
        assert_eq!(read_as(FILE, text, 0, 6), Some(wanted));
    }

    #[test]
    fn no_body_inside_the_lines_gives_nothing() {
        assert_eq!(read_as(FILE, TOTAL, 11, 11), None);
    }
}
