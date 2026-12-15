<?php

// Spanish spell-out of integers across every irregular range, no currency, no decimals.

use Csgt\Utils\Utils;

return function ($app) {
    config(['app.locale' => 'es']);

    $inputs = [
        '0', '1', '2', '9', '10', '11', '15', '16', '19', '20', '21', '22', '23', '26', '29', '30', '31', '41', '99',
        '100', '101', '115', '121', '200', '300', '500', '700', '900', '999',
        '1000', '1001', '1021', '1100', '2000', '2021', '10000', '21000', '31000', '100000', '101000', '999999',
        '1000000', '1000001', '2000000', '21000000', '121000000', '999999999',
        '1000000000', '2000000000', '1000000000000', '999999999999',
    ];

    return array_map(fn ($input) => ['input' => $input, 'output' => Utils::numberSpellout($input)], $inputs);
};
