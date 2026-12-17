# Changelog

All notable changes to this package are documented here. Versions follow the `laravel-rust` minor they support (`0.3.x` ↔ `laravel-rust 0.3`).

## Unreleased

- Repository created from the csgt package template.
- Add `spell_out`, `SpellOutOptions`, `Currency`, `SpellOutError`, `UnknownCurrency`: Spanish number spell-out written by hand, parity with `Utils::numberSpellout()` ([ADR 0002](docs/decisions/0002-parse-amounts-strictly.md)).
- Add `human_to_mysql_date` and `mysql_to_human_date`, returning `Option` instead of PHP's sentinel strings, which stay as `HUMAN_TO_MYSQL_FAILURE` and `MYSQL_TO_HUMAN_FAILURE` ([ADR 0003](docs/decisions/0003-dates-return-option.md)). Dates and times that do not exist are `None` instead of Carbon's rollover ([ADR 0005](docs/decisions/0005-reject-impossible-dates.md)).
- `spell_out` never emits ICU's soft hyphen (U+00AD) ([ADR 0006](docs/decisions/0006-strip-icu-soft-hyphen.md)).
- Add `exchange_rate` and `exchange_rate_at` behind feature `banguat` (`reqwest`, `quick-xml`); it returns `0.0` on any failure ([ADR 0004](docs/decisions/0004-exchange-rate-over-https.md)).
- Parity harness runs in a `php:8.3-cli` image with `intl` (`parity/Dockerfile`); 11 parity cases.
- Add the `admin` feature: `AdminServiceProvider`, `routes::<User>` and `admin:publish`, the users, roles and profile screens of `UsersController`, `RolesController` and `ProfileController` on csgt-crud and csgt-cancerbero ([ADR 0007](docs/decisions/0007-admin-screens-follow-the-users-table.md), [ADR 0008](docs/decisions/0008-stricter-than-php-and-json-only-forms.md)). The god role and its users stay hidden from others, nobody deactivates, deletes or demotes themselves, and the profile asks for the current password.
- The app template is now a complete starting point: csgt-auth, csgt-cancerbero (menu and crud), csgt-crud with an example screen, and the admin screens; `scripts/setup.sh`, `scripts/sync-skills.sh`, a Dockerfile and `compose.yaml`, CI with a Docker build, end-to-end tests, and `.env.example` with every variable.
- CI also lints, tests and measures coverage with `--features banguat`, and with `--features admin` on a MySQL service (it passes once the crud and cancerbero `main` branches have their code).
