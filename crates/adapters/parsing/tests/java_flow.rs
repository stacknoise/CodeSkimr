//! Golden test of `languages/java/flow.scm` (ADR 0158): the statements of a callable and what
//! kind each one is, read through the port that the explanation uses.

#[cfg(test)]
mod tests {
    use std::path::Path;

    use codeskimr_application::ports::FlowReader;
    use codeskimr_domain::{FlowCase, FlowItem, LineRange, RelativePath};
    use codeskimr_parsing::TreeSitterFlowReader;

    fn read(text: &str, first: u32, last: u32) -> Option<Vec<FlowItem>> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let path = RelativePath::new("Order.java").expect("path");
        TreeSitterFlowReader::new(&root).read(&path, text, first..=last)
    }

    fn at(first: u32, last: u32) -> LineRange {
        LineRange::new(first, last)
    }

    fn step(line: u32) -> FlowItem {
        FlowItem::Step(at(line, line))
    }

    const TOTAL: &str = "class C {
    int total(Discount d) {
        int sum = 0;
        for (Line l : lines)
            sum += l.price;
        if (d != null && sum > d.min)
        {
            sum -= d.amount;
        }
        return Math.max(sum, 0);
    }
}";

    const RUN: &str = "class C {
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
        try { go(); } catch (Exception e) { fix(); } finally { done(); }
        throw new IllegalStateException();
    }
}";

    #[test]
    fn a_method_reads_as_steps_a_loop_and_a_branch() {
        let wanted = vec![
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
        ];
        assert_eq!(read(TOTAL, 1, 10), Some(wanted));
    }

    #[test]
    fn switch_try_and_the_exits_are_told_apart() {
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
                handlers: vec![vec![step(13)]],
                finally: vec![step(13)],
            },
            FlowItem::Throw(at(14, 14)),
        ];
        assert_eq!(read(RUN, 1, 15), Some(wanted));
    }

    #[test]
    fn an_else_if_chain_nests_in_the_otherwise_way() {
        let text = "class C {
    void a(int x) {
        if (x == 1)
            one();
        else if (x == 2)
            two();
        else
            other();
    }
}";
        let inner = FlowItem::Branch {
            condition: at(4, 4),
            then: vec![step(5)],
            otherwise: vec![step(7)],
        };
        let wanted = vec![FlowItem::Branch {
            condition: at(2, 2),
            then: vec![step(3)],
            otherwise: vec![inner],
        }];
        assert_eq!(read(text, 1, 8), Some(wanted));
    }

    #[test]
    fn a_lambda_with_an_expression_body_is_one_step() {
        let text = "class C {\n    Supplier<Integer> one = () -> 1;\n}";
        assert_eq!(read(text, 1, 1), Some(vec![step(1)]));
    }

    #[test]
    fn a_constructor_body_reads_like_a_method_body() {
        let text = "class C {\n    C(int x) {\n        if (x < 0) {\n            throw new IllegalArgumentException();\n        }\n        this.x = x;\n    }\n}";
        let wanted = vec![
            FlowItem::Branch {
                condition: at(2, 2),
                then: vec![FlowItem::Throw(at(3, 3))],
                otherwise: Vec::new(),
            },
            step(5),
        ];
        assert_eq!(read(text, 1, 6), Some(wanted));
    }

    #[test]
    fn no_body_inside_the_lines_gives_nothing() {
        assert_eq!(read(TOTAL, 11, 11), None);
    }
}
