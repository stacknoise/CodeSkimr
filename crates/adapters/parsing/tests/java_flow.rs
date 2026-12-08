//! Golden test of `languages/java/flow.scm` (ADR 0158): the statements of a callable and what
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

    use super::samples::check_samples;
    use super::support::{at, else_if_items, read_as, step};

    const FILE: &str = "Order.java";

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
    fn methods_read_as_the_pack_describes_them() {
        check_samples(FILE, TOTAL, RUN);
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
        assert_eq!(read_as(FILE, text, 1, 8), Some(else_if_items(2, 7, 7)));
    }

    #[test]
    fn a_lambda_with_an_expression_body_is_one_step() {
        let text = "class C {\n    Supplier<Integer> one = () -> 1;\n}";
        assert_eq!(read_as(FILE, text, 1, 1), Some(vec![step(1)]));
    }

    #[test]
    fn a_constructor_body_reads_like_a_method_body() {
        let text = "class C {\n    C(int x) {\n        if (x < 0) {\n            throw new IllegalArgumentException();\n        }\n        this.x = x;\n    }\n}";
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

    #[test]
    fn a_synchronized_statement_holds_its_body() {
        let text = "class C {\n    void f() {\n        synchronized (this) {\n            a();\n        }\n    }\n}";
        let wanted = vec![FlowItem::Scope {
            head: at(2, 2),
            span: at(2, 4),
            body: vec![step(3)],
        }];
        assert_eq!(read_as(FILE, text, 1, 5), Some(wanted));
    }
}
