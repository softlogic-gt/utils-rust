<?php

// How many digits each field accepts, and what Carbon does with surrounding characters.

use Csgt\Utils\Utils;

return function ($app) {
    $calls = [
        ['025/12/2023'], ['25/012/2023'], ['25/12/02023'], ['25/12/0023'], ['25/12/2'], ['5/3/2023 8:5'], ['5/3/2023 08:5'],
        ['5/3/2023 008:30'], ['5/3/2023 8:305'], ['5/3/2023 1:2:3'], ['5/3/2023 8.30'], ['25/12/2023 08:30:'], ['25/12/2023 8:30:1'],
        ['25/12/2023 ', '/'], ['25/12/ 2023'], ['25 /12/2023'], ['٢٥/12/2023'], ["25/12/2023\n"], ["25/12/2023\t08:30"],
        ['25122023', ''], ['25122023 0830', ''], ['251220230830', ''], ['25 12 2023', ' '], ['25/12/2023 08:30', ' '],
        ['25--12--2023', '--'], ['25--12--2023 08:30', '--'], ['25/12/2023 08:30', '\\'],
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
