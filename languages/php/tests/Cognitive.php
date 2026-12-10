<?php
function straight() { return 1; }

function nested($a, $b, $xs) {
    if ($a) {
        foreach ($xs as $x) {
            if ($b) { return 1; }
        }
    } elseif ($b) {
        return 2;
    } else {
        return 3;
    }
    return 0;
}

function chain($a, $b, $c) {
    if ($a && $b && $c) { return 1; }
    return $a || $b;
}

function elseIfTwoWords($a) {
    if ($a == 1) { return 1; } else if ($a == 2) { return 2; } else { return 3; }
}
