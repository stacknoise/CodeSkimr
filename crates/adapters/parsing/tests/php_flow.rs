//! Golden test of `languages/php/flow.scm` (ADR 0158, ADR 0210): the statements of a callable and
//! what kind each one is, read through the port that the explanation uses.

#[cfg(test)]
#[path = "common/flow_samples.rs"]
mod samples;
#[cfg(test)]
#[path = "common/flow.rs"]
mod support;

#[cfg(test)]
mod tests {
    use super::samples::check_samples;
    use super::support::{else_if_items, read_as};

    const FILE: &str = "Order.php";

    // The samples share the line layout of the other languages (`<?php` stands on the line of
    // the class).
    const TOTAL: &str = "<?php class C {
    function total($d) {
        $sum = 0;
        foreach ($lines as $l)
            $sum += $l->price;
        if ($d != null && $sum > $d->min)
        {
            $sum -= $d->amount;
        }
        return max($sum, 0);
    }
}";

    const RUN: &str = "<?php class C {
    function run($x) {
        while ($x > 0) {
            switch ($x) {
                case 1:
                    $x--;
                    continue;
                case 2:
                    break;
                default:
                    return;
            }
        }
        try { go(); } catch (Exception $e) { fix(); } finally { done(); }
        throw new RuntimeException();
    }
}";

    #[test]
    fn methods_read_as_the_pack_describes_them() {
        check_samples(FILE, TOTAL, RUN);
    }

    #[test]
    fn an_else_if_chain_nests_in_the_otherwise_way() {
        let text = "<?php class C {
    function a($x) {
        if ($x == 1)
            one();
        else if ($x == 2)
            two();
        else
            other();
    }
}";
        assert_eq!(read_as(FILE, text, 1, 8), Some(else_if_items(2, 7, 7)));
    }
}
