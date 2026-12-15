# Using csgt-utils

All functions are free functions; there is no state. Add the crate as shown in the [README](../README.md). The exchange rate needs the `banguat` feature:

```toml
csgt-utils = { git = "https://github.com/softlogic-gt/utils-rust", tag = "v0.3.0", features = ["banguat"] }
```

## Number spell-out

```rust
use csgt_utils::{Currency, SpellOutOptions, spell_out};

spell_out("1250", &SpellOutOptions::default())?;                  // "mil doscientos cincuenta"
spell_out("1", &SpellOutOptions { currency: Some(Currency::Q), ..Default::default() })?;
// "un QUETZAL"
spell_out("150.75", &SpellOutOptions { currency: Some("US$".parse()?), ..Default::default() })?;
// "ciento cincuenta DÓLARES con setenta y cinco"
```

- Spanish only. The amount is `[-]digits` plus an optional decimal part after `separator` (default `.`).
- The decimal part is spelled as a number after its leading zeros (`150.05` is `ciento cincuenta con cero cinco`) and right-padded to `decimals` digits (default 2, never truncated); `decimals: 0` drops it. `separator_word` (default `con`) goes between both parts.
- `uno` becomes `un` only when the whole integer part is 1 (`un`, but `veintiuno`). Before `mil`, `millón` and `billón` the count takes `un`/`veintiún`.
- The output never contains ICU's soft hyphen (U+00AD) that PHP prints inside `seiscientos`...`novecientos` before `mil` ([ADR 0006](decisions/0006-strip-icu-soft-hyphen.md)); it is safe for documents such as the FEL `TotalenLetras`.
- Errors: `SpellOutError::InvalidAmount` (not digits, see [ADR 0002](decisions/0002-parse-amounts-strictly.md)), `SpellOutError::TooLarge` (a part over 18 digits), `UnknownCurrency` from `"EUR".parse::<Currency>()`.

## Dates

```rust
use csgt_utils::{human_to_mysql_date, mysql_to_human_date};

human_to_mysql_date("25/12/2023 08:30", "/");  // Some("2023-12-25 08:30")
mysql_to_human_date("2023-12-25", "-");         // Some("25-12-2023")
human_to_mysql_date("not a date", "/");         // None
```

- `None` is where PHP returned `0000-00-00 00:00` / `00-00-0000 00:00`. To keep the sentinel: `.unwrap_or_else(|| csgt_utils::HUMAN_TO_MYSQL_FAILURE.to_string())`.
- Text with exactly one space is date and time; seconds are dropped.
- Dates and times that do not exist (31/02, month 13, 24:00) are `None`; PHP's Carbon rolled them over (31/02/2023 became 2023-03-03). See [ADR 0005](decisions/0005-reject-impossible-dates.md).

## Exchange rate (feature `banguat`)

```rust
let rate: f64 = csgt_utils::exchange_rate().await;
if rate > 0.0 { /* use it */ }
```

Banguat's reference rate for today. It returns `0.0` on any failure and never an error: this is a management contract, consumers skip a rate of 0 ([ADR 0004](decisions/0004-exchange-rate-over-https.md)). The call times out after 10 seconds. `exchange_rate_at(url)` targets another URL.
