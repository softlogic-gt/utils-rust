<?php

// Currencies Q, GTQ and US$: singular when the integer part equals 1, plural otherwise.

use Csgt\Utils\Utils;

return function ($app) {
    config(['app.locale' => 'es']);

    $calls = [];
    foreach (['Q', 'GTQ', 'US$'] as $currency) {
        foreach (['0', '1', '2', '150.75', '1000000', '1.99', '0.5'] as $amount) {
            $calls[] = [$amount, $currency];
        }
    }

    return array_map(fn ($args) => ['input' => $args, 'output' => Utils::numberSpellout(...$args)], $calls);
};
