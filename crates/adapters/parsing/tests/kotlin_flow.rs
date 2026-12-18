//! Golden test of `languages/kotlin/flow.scm` (ADR 0158): the statements of a callable and what
//! kind each one is, read through the port that the explanation uses.

#[cfg(test)]
#[path = "common/flow.rs"]
mod support;

#[cfg(test)]
mod tests {
    use codeskimr_domain::{FlowCase, FlowItem};

    use super::support::{at, branch_over, else_if_items, loop_over, read_as, step};

    const FILE: &str = "Order.kt";

    const TOTAL: &str = "class C {
    fun total(d: Discount?): Int {
        var sum = 0
        for (l in lines) {
            sum += l.price
        }
        if (d != null && sum > d.min) {
            sum -= d.amount
        }
        return maxOf(sum, 0)
    }
}";

    #[test]
    fn a_function_reads_as_the_pack_describes_it() {
        let wanted = vec![
            step(2),
            loop_over(3, 5, vec![step(4)]),
            branch_over(6, 8, vec![step(7)]),
            FlowItem::Return(at(9, 9)),
        ];
        assert_eq!(read_as(FILE, TOTAL, 1, 10), Some(wanted));
    }

    #[test]
    fn a_loop_around_a_when_with_else_reads_as_its_kinds() {
        let text = "class C {
    fun run(x: Int) {
        while (x > 0) {
            when (x) {
                1 -> {
                    a()
                    continue
                }
                2, 3 -> break
                else -> return
            }
        }
    }
}";
        let switch = FlowItem::Switch {
            head: at(3, 3),
            span: at(3, 10),
            cases: vec![
                FlowCase {
                    items: vec![step(5), FlowItem::Continue],
                },
                FlowCase {
                    items: vec![FlowItem::Break],
                },
                FlowCase {
                    items: vec![FlowItem::Return(at(9, 9))],
                },
            ],
            has_default: true,
        };
        let wanted = vec![loop_over(2, 11, vec![switch])];
        assert_eq!(read_as(FILE, text, 1, 12), Some(wanted));
    }

    #[test]
    fn a_try_with_a_handler_and_a_finally_and_a_throw_read_as_their_kinds() {
        let text = "class C {
    fun run() {
        try { go() } catch (e: Exception) { fix() } finally { done() }
        throw IllegalStateException()
    }
}";
        let wanted = vec![
            FlowItem::Try {
                span: at(2, 2),
                body: vec![step(2)],
                handlers: vec![vec![step(2)]],
                finally: vec![step(2)],
            },
            FlowItem::Throw(at(3, 3)),
        ];
        assert_eq!(read_as(FILE, text, 1, 4), Some(wanted));
    }

    #[test]
    fn an_else_if_chain_nests_in_the_otherwise_way() {
        let text = "class C {
    fun a(x: Int) {
        if (x == 1)
            one()
        else if (x == 2)
            two()
        else
            other()
    }
}";
        assert_eq!(read_as(FILE, text, 1, 8), Some(else_if_items(2, 7, 7)));
    }

    #[test]
    fn a_when_without_else_has_no_default() {
        let text = "class C {\n    fun a(x: Int) {\n        when {\n            x > 1 -> one()\n        }\n    }\n}";
        let wanted = vec![FlowItem::Switch {
            head: at(2, 4),
            span: at(2, 4),
            cases: vec![FlowCase {
                items: vec![step(3)],
            }],
            has_default: false,
        }];
        assert_eq!(read_as(FILE, text, 1, 5), Some(wanted));
    }

    #[test]
    fn labels_and_labelled_exits_are_told_apart() {
        let text = "class C {
    fun a() {
        outer@ for (i in 1..3) {
            if (i == 2) continue@outer
            if (i == 3) break@outer
        }
        return
    }
}";
        let wanted = vec![
            loop_over(
                2,
                5,
                vec![
                    branch_over(3, 3, vec![FlowItem::Continue]),
                    branch_over(4, 4, vec![FlowItem::Break]),
                ],
            ),
            FlowItem::Return(at(6, 6)),
        ];
        assert_eq!(read_as(FILE, text, 1, 7), Some(wanted));
    }

    #[test]
    fn a_do_loop_shows_its_condition_as_the_head() {
        let text = "class C {\n    fun a() {\n        do {\n            go()\n        } while (more())\n    }\n}";
        assert_eq!(
            read_as(FILE, text, 1, 5),
            Some(vec![FlowItem::Loop {
                head: at(4, 4),
                span: at(2, 4),
                body: vec![step(3)],
            }])
        );
    }

    #[test]
    fn an_expression_body_is_one_step() {
        let text = "class C {\n    fun one(x: Int) = x + 1\n}";
        assert_eq!(read_as(FILE, text, 1, 1), Some(vec![step(1)]));
    }

    #[test]
    fn a_lambda_inside_a_function_is_one_step_of_it() {
        let text = "class C {\n    fun a() {\n        val f = { x: Int ->\n            if (x > 0) 1 else 2\n        }\n        f(1)\n    }\n}";
        let wanted = vec![FlowItem::Step(at(2, 4)), step(5)];
        assert_eq!(read_as(FILE, text, 1, 6), Some(wanted));
    }

    #[test]
    fn a_secondary_constructor_reads_like_a_function_body() {
        let text = "class C(val x: Int) {\n    constructor() : this(1) {\n        if (x < 0) {\n            throw IllegalArgumentException()\n        }\n        init()\n    }\n}";
        let wanted = vec![
            FlowItem::Branch {
                condition: at(2, 2),
                span: at(2, 4),
                then: vec![FlowItem::Throw(at(3, 3))],
                otherwise: Vec::new(),
            },
            step(5),
        ];
        assert_eq!(read_as(FILE, text, 1, 6), Some(wanted));
    }

    #[test]
    fn no_body_inside_the_lines_gives_nothing() {
        assert_eq!(read_as(FILE, TOTAL, 11, 11), None);
    }
}
