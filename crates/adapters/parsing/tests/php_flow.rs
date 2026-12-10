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
}
