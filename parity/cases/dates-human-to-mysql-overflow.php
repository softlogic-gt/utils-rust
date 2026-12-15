<?php

// Carbon::createFromFormat rolls impossible dates over instead of rejecting them (31/02 becomes 03/03).

use Csgt\Utils\Utils;

return function ($app) {
    $calls = [
        ['31/02/2023'], ['30/02/2024'], ['31/04/2023'], ['32/01/2023'], ['00/01/2023'], ['01/00/2023'], ['00/00/0000'],
        ['25/13/2023'], ['01/14/2023'], ['01/99/2023'], ['99/99/2023'],
        ['31/12/2023 24:00'], ['25/12/2023 25:30'], ['25/12/2023 08:60'], ['25/12/2023 08:75'], ['25/12/2023 99:99'],
        ['31/02/2023 24:00'], ['31/12/9999 24:00'],
    ];

    $row = function ($args) {
        try {
            return ['input' => $args, 'output' => Utils::fechaHumanoAMysql(...$args)];
        } catch (Throwable $e) {
            return ['input' => $args, 'error' => get_class($e)];
        }
    };

    return array_map($row, $calls);
};
