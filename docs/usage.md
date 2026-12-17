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

## Users, roles and profile (feature `admin`)

The port of `UsersController`, `RolesController`, `ProfileController` and their Vue views. It needs MySQL, [csgt-crud](https://github.com/softlogic-gt/crud-rust) and [csgt-cancerbero](https://github.com/softlogic-gt/cancerbero-rust), and the application's `users` table with the columns of csgt-auth and csgt-cancerbero (`id`, `name`, `email`, `password`, `active`, timestamps).

```toml
csgt-utils = { git = "https://github.com/softlogic-gt/utils-rust", tag = "v0.3.0", features = ["admin"] }
```

What the application registers:

```rust
// src/app.rs
.with_providers(|providers| {
    providers.add(csgt_cancerbero::CancerberoServiceProvider);
    providers.add(csgt_crud::CrudServiceProvider);
    providers.add(csgt_utils::admin::AdminServiceProvider);
})
.with_routing(|routing, _| {
    routing.web(|route| {
        // ... the application's own routes
        csgt_utils::admin::routes::<User>(route); // User: the type of the session guard
    });
})
```

```shell
laravel admin:publish     # resources/js/vendor/csgt-admin/*.vue; --force replaces edited files
```

```js
// resources/js/app.js (axios and vue must be in package.json)
import UsersEdit from './vendor/csgt-admin/UsersEdit.vue';
import RolesEdit from './vendor/csgt-admin/RolesEdit.vue';
import Profile from './vendor/csgt-admin/Profile.vue';

app.component('admin-users-edit', UsersEdit);
app.component('admin-roles-edit', RolesEdit);
app.component('admin-profile', Profile);
```

The listings use `<crud-index>`, so [`crud:publish`](https://github.com/softlogic-gt/crud-rust) and its component registration are needed too, and the pages extend `ADMIN_LAYOUT` (default `layouts.app`, with the blocks `title`, `page_title`, `breadcrumb` and `content`). Seed the modules `catalogs.users` and `catalogs.roles` (csgt-cancerbero `Section`s with all permissions) and grant them to a role.

| Route | Permission |
|---|---|
| `GET /catalogs/users`, `POST /catalogs/users/data` | `catalogs.users.index`, `catalogs.users.data` |
| `GET /catalogs/users/create`, `POST /catalogs/users` | `catalogs.users.create`, `catalogs.users.store` |
| `GET /catalogs/users/{id}/edit`, `GET .../{id}/detail`, `PUT` or `PATCH .../{id}` | `catalogs.users.edit`, `.detail`, `.update` |
| `DELETE /catalogs/users/{id}` | `catalogs.users.destroy` |
| the same under `/catalogs/roles` | `catalogs.roles.*` |
| `GET /profile`, `GET /profile/detail`, `POST /profile` | a logged-in user |

Rules worth knowing ([ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md)): users that hold the god role (`CANCERBERO_GOD_ROLE`) and the god role are invisible to everyone but god; only god assigns the god role; you cannot deactivate, delete or demote yourself; a role with users cannot be deleted; saving users or roles discards the cached menus (`invalidate_menus`). The texts are Spanish. Forms never print a value into the page: they load `detail` as JSON ([ADR 0007](decisions/0007-admin-screens-follow-the-users-table.md) explains the model).
