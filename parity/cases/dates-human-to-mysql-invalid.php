<?php

// Input that Carbon cannot parse returns the sentinel '0000-00-00 00:00' (even for a date without time).

use Csgt\Utils\Utils;

return function ($app) {
    $calls = [
        [''], ['not-a-date'], ['2023-12-25'], ['25/12'], ['25/12/2023/1'], ['a5/12/2023'], ['25/12/2023 '], [' 25/12/2023'],
        ['25/12/2023  08:30'], ['25/12/2023 08'], ['25/12/2023 08-30'], ['25/12/2023 ab:cd'], ['25/12/2023T08:30'],
        ['25/12/2023 08:30 PM'], ['  '], ['25/12/2023 08:30 x'], ['25//2023'], ['+5/12/2023'], ['-5/12/2023'],
    ];

    return array_map(fn ($args) => ['input' => $args, 'output' => Utils::fechaHumanoAMysql(...$args)], $calls);
};
