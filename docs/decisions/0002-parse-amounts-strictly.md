# 0002. Parse amounts strictly and cap them at 18 digits

- Status: accepted
- Date: 2026-12-15

## Context

`Utils::numberSpellout` (`v10.1.1`) passes `explode($separator, $amount)[0]` straight to ICU's `NumberFormatter::format()`. PHP coerces that string, so numeric-looking text that is not a plain decimal still "works" (cases `spellout-edge`, `spellout-scales`):

- `"1e3"` is `mil`, `" 5"` and `"5 "` are `cinco`, `"1.5e2"` is `un con quinientos`.
- With the wrong separator (`"150.75"` and `,`) the whole text is a float and ICU says `ciento cincuenta coma siete cinco`.
- Anything that is not numeric (`""`, `"abc"`, `"0x1A"`, `".5"`) raises `TypeError`.
- From 10^18 on ICU stops spelling and prints digits (`1.000.000.000.000.000.000`); past 2^63 the float loses digits and the words are wrong (`mil millones billones cero`).

## Decision

`spell_out` accepts only `[-]digits` for the integer part and `digits` for the decimal part (an empty decimal part is allowed: `"12."` is `doce con cero`, as in PHP). Anything else is `SpellOutError::InvalidAmount`. A part with more than 18 significant digits is `SpellOutError::TooLarge`, so the output is never digits or garbage. An empty separator is `InvalidAmount` (PHP raises `ValueError`).

The currency is a `Currency` enum parsed from `Q`, `GTQ` or `US$`; an unknown code is `UnknownCurrency` (PHP raises `ErrorException`, "undefined array key"). PHP's empty currency string means "no currency"; use `None`.

## Consequences

- Every input PHP spells correctly in the supported range gives the same text; the rows that PHP coerced through `float` are errors here, and `tests/spell_out.rs` pins each one.
- A caller that fed PHP exponent notation or padded strings must clean the value first.
- The result is the same on every ICU version because the Spanish rules are written out by hand; the fixtures were recorded with the ICU bundled in `php:8.3-cli` (see `parity/README.md`).
