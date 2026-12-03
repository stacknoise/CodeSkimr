//! Golden test of `languages/csharp/flow.scm` (ADR 0158): the statements of a callable and what
//! kind each one is, read through the port that the explanation uses.

#[cfg(test)]
#[path = "common/flow_samples.rs"]
mod samples;
#[cfg(test)]
#[path = "common/flow.rs"]
mod support;

#[cfg(test)]
mod tests {
    use codeskimr_domain::FlowItem;

    use super::samples::{run_items, total_items};
    use super::support::{at, read_as, step};

    fn read(text: &str, first: u32, last: u32) -> Option<Vec<FlowItem>> {
        read_as("Order.cs", text, first, last)
    }

    const TOTAL: &str = "class C {
        decimal Total(Discount d) {
            var sum = 0m;
            foreach (var l in lines)
                sum += l.Price;
            if (d != null && sum > d.Min)
            {
                sum -= d.Amount;
            }
            return Math.Max(sum, 0m);
        }
    }";

    const RUN: &str = "class C {
        void Run(int x) {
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
            try { Do(); } catch (Exception) { Fix(); } finally { Done(); }
            throw new Exception();
        }
    }";

    #[test]
    fn a_method_reads_as_steps_a_loop_and_a_branch() {
        assert_eq!(read(TOTAL, 1, 10), Some(total_items()));
    }

    #[test]
    fn switch_try_and_the_exits_are_told_apart() {
        assert_eq!(read(RUN, 1, 15), Some(run_items()));
    }

    #[test]
    fn an_expression_body_is_one_step() {
        let text = "class C {\n    int One() => 1;\n}";
        assert_eq!(read(text, 1, 1), Some(vec![step(1)]));
    }

    #[test]
    fn no_body_inside_the_lines_and_a_language_without_a_query_give_nothing() {
        assert_eq!(read(TOTAL, 11, 11), None);
        assert_eq!(read_as("notes.unknown", TOTAL, 0, 11), None);
    }

    #[test]
    fn an_else_if_chain_nests_in_the_otherwise_way() {
        let text = "class C {
    void A(int x) {
        if (x == 1)
            Do();
        else if (x == 2)
            Fix();
        else
            Done();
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
    fn a_local_function_is_one_step_and_the_outer_body_wins() {
        let text = "class C {
    int Outer(int x) {
        int Twice(int y) {
            return y * 2;
        }
        return Twice(x);
    }
}";
        let outer = vec![FlowItem::Step(at(2, 4)), FlowItem::Return(at(5, 5))];
        assert_eq!(read(text, 1, 6), Some(outer));
        // Asked for the lines of the local function itself, its own body is read.
        assert_eq!(read(text, 2, 4), Some(vec![FlowItem::Return(at(3, 3))]));
    }

    #[test]
    fn a_for_loop_without_a_condition_has_the_line_of_its_header_as_head() {
        let text = "class C {
    void F() {
        for (;;)
            Tick();
    }
}";
        let wanted = vec![FlowItem::Loop {
            head: at(2, 2),
            body: vec![step(3)],
        }];
        assert_eq!(read(text, 1, 4), Some(wanted));
    }
}
