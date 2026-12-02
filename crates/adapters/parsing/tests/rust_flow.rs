//! Golden test of `languages/rust/flow.scm` (ADR 0158): the statements of a function and what
//! kind each one is, read through the port that the explanation uses.

#[cfg(test)]
mod tests {
    use std::path::Path;

    use codeskimr_application::ports::FlowReader;
    use codeskimr_domain::{FlowCase, FlowItem, LineRange, RelativePath};
    use codeskimr_parsing::TreeSitterFlowReader;

    fn read(text: &str, first: u32, last: u32) -> Option<Vec<FlowItem>> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let path = RelativePath::new("order.rs").expect("path");
        TreeSitterFlowReader::new(&root).read(&path, text, first..=last)
    }

    fn at(first: u32, last: u32) -> LineRange {
        LineRange::new(first, last)
    }

    fn step(line: u32) -> FlowItem {
        FlowItem::Step(at(line, line))
    }

    const TOTAL: &str = "fn total(d: Option<&Discount>) -> u32 {
    let mut sum = 0;
    // a comment is no step
    for l in lines {
        sum += l.price;
    }
    if d.is_some() && sum > 10 {
        sum -= 1;
    }
    sum.max(0)
}";

    const RUN: &str = "fn run(mut x: u32) {
    while x > 0 {
        match x {
            1 => {
                x -= 1;
                continue;
            }
            2 => break,
            _ => return,
        }
    }
    loop {
        tick();
    }
}";

    #[test]
    fn a_function_reads_as_steps_a_loop_a_branch_and_a_tail() {
        let wanted = vec![
            step(1),
            FlowItem::Loop {
                head: at(3, 3),
                body: vec![step(4)],
            },
            FlowItem::Branch {
                condition: at(6, 6),
                then: vec![step(7)],
                otherwise: Vec::new(),
            },
            step(9),
        ];
        assert_eq!(read(TOTAL, 0, 10), Some(wanted));
    }

    #[test]
    fn match_loops_and_the_exits_are_told_apart() {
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
                    items: vec![FlowItem::Return(at(8, 8))],
                },
            ],
            has_default: true,
        };
        let wanted = vec![
            FlowItem::Loop {
                head: at(1, 1),
                body: vec![switch],
            },
            FlowItem::Loop {
                head: at(11, 11),
                body: vec![step(12)],
            },
        ];
        assert_eq!(read(RUN, 0, 14), Some(wanted));
    }

    #[test]
    fn an_else_if_chain_nests_in_the_otherwise_way() {
        let text = "fn a(x: u32) {
    if x == 1 {
        one();
    } else if x == 2 {
        two();
    } else {
        other();
    }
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
        assert_eq!(read(text, 0, 8), Some(wanted));
    }

    #[test]
    fn a_closure_with_an_expression_body_is_one_step() {
        assert_eq!(read("let one = || 1;", 0, 0), Some(vec![step(0)]));
    }

    #[test]
    fn a_nested_closure_is_one_step_and_the_outer_body_wins() {
        let text = "fn outer(x: u32) -> u32 {
    let twice = |y: u32| {
        return y * 2;
    };
    return twice(x);
}";
        let outer = vec![FlowItem::Step(at(1, 3)), FlowItem::Return(at(4, 4))];
        assert_eq!(read(text, 0, 5), Some(outer));
        assert_eq!(read(text, 1, 3), Some(vec![FlowItem::Return(at(2, 2))]));
    }

    #[test]
    fn no_body_inside_the_lines_gives_nothing() {
        assert_eq!(read(TOTAL, 11, 11), None);
    }
}
