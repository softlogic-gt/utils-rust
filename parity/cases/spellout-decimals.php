<?php

// Decimal handling: leading zeros spelled "cero", the rest right-padded to $decimals, never truncated.

use Csgt\Utils\Utils;

return function ($app) {
    config(['app.locale' => 'es']);

    $calls = [
        ['150.75'], ['150.5'], ['150.05'], ['150.005'], ['150.000'], ['150.0'], ['150.00'], ['150.123'], ['150.1234'],
        ['0.5'], ['0.05'], ['0.50'], ['12.007'], ['12.7'], ['12.70'], ['5.0001'],
        ['150.5', null, 0], ['150.75', null, 1], ['150.5', null, 4], ['150.5', null, 3], ['150.07', null, 4],
        ['150.75', null, 2, '.', 'y'], ['150,75', null, 2, ',', 'y'], ['1.2.3'],
        ['150.75', 'Q', 2, '.', 'con'], ['1.75', 'US$'],
    ];

    return array_map(fn ($args) => ['input' => $args, 'output' => Utils::numberSpellout(...$args)], $calls);
};
