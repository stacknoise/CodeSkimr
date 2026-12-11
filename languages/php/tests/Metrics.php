<?php
function plain() { return 1; }

function branches($a, $b) {
    if ($a && $b) { return 1; } elseif ($a || $b) { return 2; }
    return $a ?: 3;
}

function loops($xs) {
    for ($i = 0; $i < 3; $i++) {}
    foreach ($xs as $x) {}
    while ($xs) {}
    do {} while ($xs);
}

function cases($x) {
    switch ($x) {
        case 1:
        case 2:
            return 1;
        default:
            return 0;
    }
}

function arms($x) {
    return match ($x) { 1, 2 => 'a', 3 => 'b', default => 'c' };
}

function catches() {
    try { go(); } catch (A $e) { } catch (B | C $e) { } finally { }
}

function outer($v) {
    $f = function ($y) { return $y ? 1 : 2; };
    return $f($v) ?? 0;
}

interface Shape { public function area(): float; }
