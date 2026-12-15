# Parity harness

Runs the PHP package at the pinned version and records what it returns, so the Rust tests can assert the same output.

- `cases/<name>.php` returns `function (Illuminate\Foundation\Application $app) { ... }`. Return anything JSON-serializable.
- `providers.php` lists the service providers to register.
- `./run.sh` (or `./run.sh <case>`) writes `fixtures/<name>.json`. Needs Docker; nothing else.
- Rust tests read a fixture with `common::fixture("<name>")`.

Fixtures are committed and frozen at the pinned version. Regenerate them only when bumping that version, and review the diff.

## intl and the image

`Utils::numberSpellout` uses `NumberFormatter`, which needs the PHP `intl` extension. `composer:2` does not ship it, so `run.sh` builds `Dockerfile` (`php:8.3-cli` + `intl` + composer) and runs the cases in that image. Spell-out text comes from the ICU version bundled in the image; each fixture records the PHP version.

Cases that need `app.locale = es` set it themselves with `config(['app.locale' => 'es'])`.
