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
    const FILE: &str = "Order.cs";

    use codeskimr_domain::FlowItem;

    use super::samples::check_samples;
    use super::support::{at, else_if_items, read_as, step};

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
    fn methods_read_as_steps_loops_switches_and_exits() {
        check_samples(FILE, TOTAL, RUN);
    }

    #[test]
    fn an_expression_body_is_one_step() {
        let text = "class C {\n    int One() => 1;\n}";
        assert_eq!(read_as(FILE, text, 1, 1), Some(vec![step(1)]));
    }

    #[test]
    fn no_body_inside_the_lines_and_a_language_without_a_query_give_nothing() {
        assert_eq!(read_as(FILE, TOTAL, 11, 11), None);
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
        assert_eq!(read_as(FILE, text, 1, 8), Some(else_if_items(2, 7, 7)));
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
        assert_eq!(read_as(FILE, text, 1, 6), Some(outer));
        // Asked for the lines of the local function itself, its own body is read.
        assert_eq!(
            read_as(FILE, text, 2, 4),
            Some(vec![FlowItem::Return(at(3, 3))])
        );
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
            span: at(2, 3),
            body: vec![step(3)],
        }];
        assert_eq!(read_as(FILE, text, 1, 4), Some(wanted));
    }

    #[test]
    fn a_using_declaration_is_one_step_and_a_using_statement_holds_its_body() {
        let text = "class C {
    async Task<byte[]?> ReadAsync(Stream s) {
        using var buffer = new MemoryStream();
        var source = await Open();
        await using (source.Configure(false))
        {
            var chunk = new byte[4];
            int read;
        }
        return null;
    }
}";
        let wanted = vec![
            FlowItem::Alone(at(2, 2)),
            step(3),
            FlowItem::Scope {
                head: at(4, 4),
                span: at(4, 8),
                body: vec![step(6), step(7)],
            },
            FlowItem::Return(at(9, 9)),
        ];
        assert_eq!(read_as(FILE, text, 1, 10), Some(wanted));
    }

    #[test]
    fn lock_fixed_checked_and_unsafe_hold_their_bodies_like_using() {
        let text = "class C {
    void F() {
        lock (gate) { A(); }
        checked { B(); }
        unsafe { fixed (byte* p = data) { C(); } }
    }
}";
        let scope = |head: u32, last: u32, body| FlowItem::Scope {
            head: at(head, head),
            span: at(head, last),
            body,
        };
        let wanted = vec![
            scope(2, 2, vec![step(2)]),
            scope(3, 3, vec![step(3)]),
            scope(4, 4, vec![scope(4, 4, vec![step(4)])]),
        ];
        assert_eq!(read_as(FILE, text, 1, 5), Some(wanted));
    }
}
