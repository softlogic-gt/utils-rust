<?php

// "uno" becomes "un" only when the whole integer part is "uno"; other endings in "uno" stay.

use Csgt\Utils\Utils;

return function ($app) {
    config(['app.locale' => 'es']);

    $calls = [
        ['1'], ['01'], ['1.0'], ['1.5'], ['21'], ['31'], ['101'], ['1001'], ['1000001'], ['21000000'],
        ['1', 'Q'], ['01', 'Q'], ['1.5', 'Q'], ['21', 'Q'], ['101', 'Q'], ['1', 'GTQ'], ['1', 'US$'], ['1.00', 'US$'],
    ];

    return array_map(fn ($args) => ['input' => $args, 'output' => Utils::numberSpellout(...$args)], $calls);
};
