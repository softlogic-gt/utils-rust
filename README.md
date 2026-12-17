# csgt-utils

Shared utilities and project setup for CSGT apps.

This repository ports [`csgt/utils`](https://github.com/csgt/utils) `v10.1.1` to [Laravel for Rust](https://laravel.com/rust). The Rust crate provides Spanish number spell-out, date conversions, the Banguat exchange rate, and (feature `admin`) the Users, Roles and Profile screens.

## Start a CSGT project

Use [`app-template/`](app-template/README.md) as the app root. It contains the Laravel for Rust skeleton adapted for MySQL, Vue, Bootstrap, and the CSGT sidebar. The shared Users, Roles, and Profile screens are the `admin` feature (see [docs/usage.md](docs/usage.md)); project setup is tracked in [the parity guide](docs/parity.md).

## Install the helpers

```toml
[dependencies]
csgt-utils = { git = "https://github.com/softlogic-gt/utils-rust", tag = "v0.3.0" }
```

## Usage

See [docs/](docs/README.md). Coming from the PHP package? [docs/parity.md](docs/parity.md) maps every PHP feature to its Rust counterpart.

## Development

See [AGENTS.md](AGENTS.md). It is written for coding agents and is the shortest complete guide for people too.
