//! Golden test of `languages/python/flow.scm` (ADR 0158): the statements of a function and what
//! kind each one is, read through the port that the explanation uses.

#[cfg(test)]
#[path = "common/flow.rs"]
mod support;

#[cfg(test)]
mod tests {
    use codeskimr_domain::{FlowCase, FlowItem};

    use super::support::{at, else_if_items, read_as, step};

    const FILE: &str = "order.py";

    const TOTAL: &str = "def total(d):
    total = 0
    # a comment is no step
    for line in lines:
        total += line.price
    if d is not None and total > d.min:
        total -= d.amount
    return max(total, 0)";

    const RUN: &str = "def run(x):
    while x > 0:
        match x:
            case 1:
                x -= 1
                continue
            case 2:
                break
            case _:
                return
    try:
        go()
    except ValueError:
        fix()
    finally:
        done()
    raise RuntimeError()";

    #[test]
    fn a_function_reads_as_steps_a_loop_a_branch_and_a_return() {
        let wanted = vec![
            step(1),
            FlowItem::Loop {
                head: at(3, 3),
                body: vec![step(4)],
            },
            FlowItem::Branch {
                condition: at(5, 5),
                then: vec![step(6)],
                otherwise: Vec::new(),
            },
            FlowItem::Return(at(7, 7)),
        ];
        assert_eq!(read_as(FILE, TOTAL, 0, 7), Some(wanted));
    }

    #[test]
    fn a_loop_a_match_a_try_and_a_raise_read_as_their_kinds() {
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
                body: vec![step(11)],
                handlers: vec![vec![step(13)]],
                finally: vec![step(15)],
            },
            FlowItem::Throw(at(16, 16)),
        ];
        assert_eq!(read_as(FILE, RUN, 0, 16), Some(wanted));
    }

    #[test]
    fn an_elif_chain_nests_in_the_otherwise_way() {
        let text = "def a(x):
    if x == 1:
        one()
    elif x == 2:
        two()
    else:
        other()";
        assert_eq!(read_as(FILE, text, 0, 6), Some(else_if_items(1)));
    }

    #[test]
    fn an_elif_without_an_else_ends_the_chain() {
        let text = "def a(x):
    if x == 1:
        one()
    elif x == 2:
        two()";
        let inner = FlowItem::Branch {
            condition: at(3, 3),
            then: vec![step(4)],
            otherwise: Vec::new(),
        };
        let wanted = vec![FlowItem::Branch {
            condition: at(1, 1),
            then: vec![step(2)],
            otherwise: vec![inner],
        }];
        assert_eq!(read_as(FILE, text, 0, 4), Some(wanted));
    }

    #[test]
    fn the_else_of_a_try_follows_its_body_and_a_with_holds_its_body() {
        let text = "def a():
    with open(p) as f:
        read(f)
    try:
        go()
    except OSError:
        fix()
    else:
        more()";
        let wanted = vec![
            step(2),
            FlowItem::Try {
                body: vec![step(4), step(8)],
                handlers: vec![vec![step(6)]],
                finally: Vec::new(),
            },
        ];
        assert_eq!(read_as(FILE, text, 0, 8), Some(wanted));
    }

    #[test]
    fn a_lambda_with_an_expression_body_is_one_step() {
        let text = "f = lambda x: x + 1";
        assert_eq!(read_as(FILE, text, 0, 0), Some(vec![step(0)]));
    }
}
