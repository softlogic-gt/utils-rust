<?php

// Inputs outside the happy path: PHP either coerces them or throws; both are recorded.

use Csgt\Utils\Utils;

return function ($app) {
    config(['app.locale' => 'es']);

    $calls = [
        [''], ['abc'], ['-5'], ['-1'], ['1e3'], [' 5'], ['5 '], ['0x1A'], ['-0.5'], ['1.5e2'],
        ['12.'], ['150,75', null, 2, '.'], ['150.75', null, 2, ',', 'y'], ['.5'], ['5.'], ['5', 'EUR'], ['5', ''], ['-1', 'Q'], ['9999999999999999'], ['1000000000000000000000'],
    ];

    $row = function ($args) {
        try {
            return ['input' => $args, 'output' => Utils::numberSpellout(...$args)];
        } catch (Throwable $e) {
            return ['input' => $args, 'error' => get_class($e)];
        }
    };

    return array_map($row, $calls);
};
