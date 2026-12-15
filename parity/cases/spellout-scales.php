<?php

// Hundreds, "uno" forms and the scale words (mil, millón, billón) when they multiply a count.

use Csgt\Utils\Utils;

return function ($app) {
    config(['app.locale' => 'es']);

    $inputs = [];
    foreach ([1, 2, 21, 31, 101, 121, 100, 200, 300, 400, 500, 600, 700, 800, 900, 901, 999, 1000, 1001, 999999] as $count) {
        foreach ([3, 6, 9, 12, 15] as $zeros) {
            $inputs[] = $count . str_repeat('0', $zeros);
        }
    }

    $inputs = array_merge($inputs, [
        '1100', '1500', '1999', '100000', '500000', '900000', '999000', '1001000000', '1000001000', '1000000001',
        '1000000000001', '999999999999999', '1000000000000000', '999999999999999999', '1000000000000000000',
        '12345678901234',
    ]);

    return array_map(fn ($input) => ['input' => $input, 'output' => Utils::numberSpellout($input)], array_values(array_unique($inputs)));
};
