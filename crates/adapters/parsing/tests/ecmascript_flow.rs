//! Golden test of `languages/{typescript,tsx,javascript}/flow.scm` (ADR 0158): the statements of a
//! callable and what kind each one is, read through the port that the explanation uses.

#[cfg(test)]
mod tests {
    use std::path::Path;

    use codeskimr_application::ports::FlowReader;
    use codeskimr_domain::{FlowCase, FlowItem, LineRange, RelativePath};
    use codeskimr_parsing::TreeSitterFlowReader;

    fn reader() -> TreeSitterFlowReader {
        TreeSitterFlowReader::new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages"))
    }

    fn read_as(file: &str, text: &str, first: u32, last: u32) -> Option<Vec<FlowItem>> {
        let path = RelativePath::new(file).expect("path");
        reader().read(&path, text, first..=last)
    }

    fn read(text: &str, first: u32, last: u32) -> Option<Vec<FlowItem>> {
        read_as("order.ts", text, first, last)
    }

    fn at(first: u32, last: u32) -> LineRange {
        LineRange::new(first, last)
    }

    fn step(line: u32) -> FlowItem {
        FlowItem::Step(at(line, line))
    }

    const TOTAL: &str = "class C {
    total(d: Discount | null): number {
        let sum = 0;
        for (const l of lines)
            sum += l.price;
        if (d !== null && sum > d.min)
        {
            sum -= d.amount;
        }
        return Math.max(sum, 0);
    }
}";

    const RUN: &str = "function run(x: number): void {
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
    try { go(); } catch (e) { fix(); } finally { done(); }
    throw new Error('end');
}";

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
    fn a_method_reads_as_steps_a_loop_and_a_branch() {
        assert_eq!(read(TOTAL, 1, 10), Some(total_items()));
    }

    #[test]
    fn switch_try_and_the_exits_are_told_apart() {
        let switch = FlowItem::Switch {
            head: at(2, 2),
            cases: vec![
                FlowCase {
                    items: vec![step(4), FlowItem::Continue],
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
        let wanted = vec![
            FlowItem::Loop {
                head: at(1, 1),
                body: vec![switch],
            },
            FlowItem::Try {
                body: vec![step(12)],
                handlers: vec![vec![step(12)]],
                finally: vec![step(12)],
            },
            FlowItem::Throw(at(13, 13)),
        ];
        assert_eq!(read(RUN, 0, 14), Some(wanted));
    }

    #[test]
    fn an_else_if_chain_nests_in_the_otherwise_way() {
        let text = "function a(x: number) {
    if (x === 1)
        do1();
    else if (x === 2)
        fix();
    else
        done();
}";
        let inner = FlowItem::Branch {
            condition: at(3, 3),
            then: vec![step(4)],
            otherwise: vec![step(6)],
        };
        let wanted = vec![FlowItem::Branch {
            condition: at(1, 1),
            then: vec![step(2)],
            otherwise: vec![inner],
        }];
        assert_eq!(read(text, 0, 7), Some(wanted));
    }

    #[test]
    fn an_arrow_function_with_an_expression_body_is_one_step() {
        let text = "const one = (): number => 1;";
        assert_eq!(read(text, 0, 0), Some(vec![step(0)]));
    }

    #[test]
    fn a_nested_function_is_one_step_and_the_outer_body_wins() {
        let text = "function outer(x: number): number {
    const twice = (y: number) => {
        return y * 2;
    };
    return twice(x);
}";
        let outer = vec![FlowItem::Step(at(1, 3)), FlowItem::Return(at(4, 4))];
        assert_eq!(read(text, 0, 5), Some(outer));
        assert_eq!(read(text, 1, 3), Some(vec![FlowItem::Return(at(2, 2))]));
    }

    #[test]
    fn a_for_loop_without_a_condition_has_the_line_of_its_header_as_head() {
        let text = "function f() {
    for (;;)
        tick();
}";
        let wanted = vec![FlowItem::Loop {
            head: at(1, 1),
            body: vec![step(2)],
        }];
        assert_eq!(read(text, 0, 3), Some(wanted));
    }

    #[test]
    fn tsx_and_javascript_read_the_same_way() {
        let js = "class C {
    total(d) {
        let sum = 0;
        for (const l of lines)
            sum += l.price;
        if (d !== null && sum > d.min)
        {
            sum -= d.amount;
        }
        return Math.max(sum, 0);
    }
}";
        assert_eq!(read_as("order.js", js, 1, 10), Some(total_items()));
        assert_eq!(read_as("order.tsx", TOTAL, 1, 10), Some(total_items()));
    }

    #[test]
    fn no_body_inside_the_lines_gives_nothing() {
        assert_eq!(read(TOTAL, 11, 11), None);
    }
}
