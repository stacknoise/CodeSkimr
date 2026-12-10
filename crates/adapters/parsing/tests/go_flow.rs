//! Golden test of `languages/go/flow.scm` (ADR 0158, ADR 0207): the statements of a function and
//! what kind each one is, read through the port that the explanation uses.
//!
//! Go is a basic-tier language until ADR 0207 package 4: without the feature `basic-grammars` its
//! grammar is not built in, so this test is not built either.
#![cfg(feature = "basic-grammars")]

#[cfg(test)]
#[allow(dead_code)]
#[path = "common/flow.rs"]
mod support;

#[cfg(test)]
mod tests {
    use codeskimr_domain::{FlowCase, FlowItem};

    use super::support::{at, branch_over, loop_over, read_as, step};

    const FILE: &str = "order.go";

    const TOTAL: &str = "package p
func total(lines []Line, d *Discount) int {
	sum := 0
	for _, l := range lines {
		sum += l.Price
	}
	if d != nil && sum > d.Min {
		sum -= d.Amount
	}
	return max(sum, 0)
}";

    const RUN: &str = "package p
func run(x int) {
	for x > 0 {
		switch x {
		case 1:
			x--
			continue
		case 2:
			break
		default:
			return
		}
	}
	go done()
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
    fn a_switch_in_a_loop_reads_with_its_cases_and_exits() {
        let cases = [
            vec![step(5), FlowItem::Continue],
            vec![FlowItem::Break],
            vec![FlowItem::Return(at(10, 10))],
        ]
        .map(|items| FlowCase { items })
        .to_vec();
        let switch = FlowItem::Switch {
            head: at(3, 3),
            span: at(3, 11),
            cases,
            has_default: true,
        };
        let wanted = vec![
            FlowItem::Loop {
                head: at(2, 2),
                span: at(2, 12),
                body: vec![switch],
            },
            step(13),
        ];
        assert_eq!(read_as(FILE, RUN, 1, 14), Some(wanted));
    }

    #[test]
    fn an_else_if_chain_nests_in_the_otherwise_way() {
        let text = "package p
func a(x int) {
	if x == 1 {
		one()
	} else if x == 2 {
		two()
	} else {
		other()
	}
}";
        let inner = FlowItem::Branch {
            condition: at(4, 4),
            span: at(4, 8),
            then: vec![step(5)],
            otherwise: vec![step(7)],
        };
        let wanted = vec![FlowItem::Branch {
            condition: at(2, 2),
            span: at(2, 8),
            then: vec![step(3)],
            otherwise: vec![inner],
        }];
        assert_eq!(read_as(FILE, text, 1, 9), Some(wanted));
    }

    #[test]
    fn a_function_literal_is_one_step_of_the_function_around_it() {
        let text = "package p
func f() {
	g := func() {
		if x {
		}
	}
	g()
}";
        assert_eq!(
            read_as(FILE, text, 1, 7),
            Some(vec![FlowItem::Step(at(2, 5)), step(6)])
        );
    }
}
