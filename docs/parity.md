# Parity with `csgt/utils` `v10.1.1`

One row per PHP feature. Status: `todo`, `done`, `changed` (done, deliberately different), `moved` (belongs to another package), or `dropped` (with the reason).

Fixtures in `parity/fixtures/` are recorded by `parity/run.sh` from PHP 8.3 with the `intl` extension and `app.locale = es`.

## Names

| PHP | Rust |
|---|---|
| `Utils::numberSpellout($n, $currency, $decimals, $sep, $sepWord)` | `spell_out(amount, &SpellOutOptions { currency, decimals, separator, separator_word })` |
| `$aCurrency` `'Q'`, `'GTQ'`, `'US$'` | `Currency::Q`, `Currency::Gtq`, `Currency::UsDollar` (`"Q".parse()`) |
| `Utils::fechaHumanoAMysql($date, $sep)` | `human_to_mysql_date(date, sep) -> Option<String>` |
| `Utils::fechaMysqlAHumano($date, $sep)` | `mysql_to_human_date(date, sep) -> Option<String>` |
| sentinels `'0000-00-00 00:00'`, `'00-00-0000 00:00'` | `None`; constants `HUMAN_TO_MYSQL_FAILURE`, `MYSQL_TO_HUMAN_FAILURE` |
| `Utils::tipoCambio()` | `exchange_rate().await -> f64`, feature `banguat` |

PHP defaults (`$aDecimals = 2`, `'.'`, `'con'`, `'/'`) are `SpellOutOptions::default()` and the caller passing `"/"`.

## Number spell-out

| PHP | Rust | Test | Status |
|---|---|---|---|
| Spanish integers 0 to 999 999 999 999 999 999 (ICU `es`, no ICU dependency) | `spell_out` | `integers_across_every_irregular_range`, `counts_before_a_scale_word_take_un_and_unhyphenated_hundreds` | done |
| Negative amounts: `menos cinco`; `-0.5` loses its sign | `spell_out` | `what_php_cannot_format_is_an_error` (rows `-5`, `-1`, `-0.5`) | done |
| `uno` becomes `un` only when the whole integer part is `uno` | `spell_out` | `uno_loses_its_o_only_when_it_is_the_whole_integer_part` | done |
| Counts before `mil`/`millones`/`billones` take `un`/`veintiún`; `un millón`, `mil` | `spell` | `counts_before_a_scale_word_take_un_and_unhyphenated_hundreds` | done |
| ICU soft hyphen (U+00AD) in `seis-`, `sete-`, `ocho-`, `nove-cientos` before a scale word | never emitted | `counts_before_a_scale_word_take_un_and_unhyphenated_hundreds`, `output_never_contains_a_soft_hyphen` | changed, [ADR 0006](decisions/0006-strip-icu-soft-hyphen.md) |
| Currency word after the integer part, singular only when it equals 1 | `Currency`, `spell_out` | `currencies_are_singular_only_for_one` | done |
| Unknown currency: `ErrorException` | `UnknownCurrency` from `Currency::from_str` | `unknown_currency_code_is_rejected` | changed, [ADR 0002](decisions/0002-parse-amounts-strictly.md) |
| Empty currency string means none | `currency: None` | `what_php_cannot_format_is_an_error` (row `["5", ""]`) | done |
| Decimals: leading zeros as `cero`, right-padded to `$decimals`, never truncated, `0` drops them | `spell_out` | `decimals_keep_leading_zeros_and_are_right_padded` | done |
| Custom separator and separator word; parts after the second are ignored | `SpellOutOptions` | `decimals_keep_leading_zeros_and_are_right_padded` | done |
| `"12."` is `doce con cero` | `spell_out` | `what_php_cannot_format_is_an_error` (row `12.`) | done |
| `TypeError` for `""`, `"abc"`, `".5"`, `"0x1A"` | `SpellOutError::InvalidAmount` | `what_php_cannot_format_is_an_error`, `amounts_that_are_not_digits_are_invalid` | done |
| Exponents, padded text and the wrong separator accepted through `float` | `InvalidAmount` | `what_php_cannot_format_is_an_error` | changed, [ADR 0002](decisions/0002-parse-amounts-strictly.md) |
| 10^18 and above: digits or garbage | `SpellOutError::TooLarge` | `eighteen_digit_parts_are_too_large`, `counts_before_a_scale_word_take_un_and_unhyphenated_hundreds` | changed, [ADR 0002](decisions/0002-parse-amounts-strictly.md) |
| Empty separator: `ValueError` | `InvalidAmount` | `an_empty_separator_is_invalid` | done |
| Locale from `config('app.locale')` | Spanish only, hand-written | all | dropped: other locales are out of scope |

## Dates

| PHP | Rust | Test | Status |
|---|---|---|---|
| `d/m/Y` to `Y-m-d`, `d/m/Y H:i` to `Y-m-d H:i`; 1 or 2 digit day, month, hour; 1 to 4 digit year | `human_to_mysql_date` | `human_dates_become_mysql_dates` | done |
| Text with exactly one space is date and time; only its first 16 characters are read (seconds dropped) | `split_time` | `human_dates_become_mysql_dates`, `mysql_dates_become_human_dates` | done |
| Minutes need two digits; trailing text, extra spaces, other separators fail | `Input` | `field_widths_and_stray_characters`, `unparseable_human_dates_are_none` | done |
| Impossible dates and times roll over (31/02, 25/13, 24:00, 99:99, year 0, years past 9999) | `None` (`Moment::new`) | `human_dates_that_do_not_exist_are_none_where_carbon_rolls_over`, `leap_days_exist_only_in_leap_years` | changed, [ADR 0005](decisions/0005-reject-impossible-dates.md) |
| Custom separator, including empty | `separator` argument | `human_dates_become_mysql_dates`, `field_widths_and_stray_characters` | done |
| Failure returns `'0000-00-00 00:00'` | `None` | `unparseable_human_dates_are_none` | changed, [ADR 0003](decisions/0003-dates-return-option.md) |
| `Y-m-d` to `d/m/Y`, with time, custom output separator | `mysql_to_human_date` | `mysql_dates_become_human_dates` | done |
| `fechaMysqlAHumano` overflow (`0000-00-00` is `30/11/-0001`) | `None` | `mysql_dates_become_human_dates` | changed, [ADR 0005](decisions/0005-reject-impossible-dates.md) |
| Failure returns `'00-00-0000 00:00'` | `None` | `mysql_dates_become_human_dates` | changed, [ADR 0003](decisions/0003-dates-return-option.md) |
| Separator made of PHP format letters (`d`, `Y`, `\`) | literal text | none | changed, [ADR 0003](decisions/0003-dates-return-option.md) |

## Exchange rate

| PHP | Rust | Test | Status |
|---|---|---|---|
| `SoapClient` `TipoCambioDia`, returns `referencia` | `exchange_rate` | `returns_the_reference_rate_of_the_day` (recorded response), `posts_the_soap_envelope_php_would_send` | changed, [ADR 0004](decisions/0004-exchange-rate-over-https.md) |
| Any failure returns `0` (management contract) | returns `0.0` | `a_server_error_is_zero_not_an_error`, `a_soap_fault_is_zero`, `a_response_without_a_rate_is_zero`, `a_rate_that_is_not_a_number_is_zero`, `a_body_that_is_not_xml_is_zero`, `an_unreachable_service_is_zero` | done |
| `http://` endpoint | HTTPS endpoint, `ENDPOINT` | `the_default_endpoint_is_banguats_https_service` | changed, [ADR 0004](decisions/0004-exchange-rate-over-https.md) |

## Out of this package

| PHP | Status |
|---|---|
| `Utils\Menu` (`menu`, `nodes`, `json`, `menuForRole`) | moved: `csgt-cancerbero`, feature `menu` (phase 3); `tree` is already in `csgt-menu` |
| `UsersController`, `RolesController`, `ProfileController`, `GodMW`, Vue views | planned in `app-template/` (phase 6) |
| `make:csgtci`, `make:csgtdocker`, `make:csgtdocs`, `make:csgtutils` | planned in `app-template/` (phase 8) |
| `UtilsServiceProvider`, `Utils` facade and alias | dropped: a plain crate needs no provider; the functions are free functions |
