# CSGT application template

A minimal [Laravel for Rust](https://laravel.com/rust/docs) application template in the `csgt-utils` repository (`laravel-rust` 0.3).

- Server-rendered MiniJinja views that mount Vue 3 components inside `<csgt-layout>` from [`@csgt/sidebar`](https://www.npmjs.com/package/@csgt/sidebar) (Bootstrap 5.3). No Inertia.
- MySQL, with the users, sessions, cache, jobs and clients migrations and a `User` model.
- Developed test-first. See `AGENTS.md` for the rules and `.agents/skills/` for guides.

## What is wired

csgt-auth (login, password reset; no self-registration), csgt-cancerbero (roles, permissions, the role menu in `<csgt-layout>`), csgt-crud (one example screen, `/catalogs/clients`), the users, roles and profile screens of csgt-utils (`admin` feature), and csgt-menu through cancerbero. See [ADR 0002](docs/decisions/0002-wire-the-csgt-packages.md).

## Quick start

Needs Rust, Node 24 and a MySQL 8.4 (`docker compose up -d db` starts one).

```shell
cp .env.example .env     # set DATABASE_URL
scripts/setup.sh         # key, migrations, god user, seeders, components, assets
cargo run                # http://localhost:8000, log in with CSGT_GOD_EMAIL and CSGT_GOD_PASSWORD from .env
npm run dev:vite         # hot reload, in another terminal
```

`scripts/setup.sh` never prints the god password: read it from `.env`. Create users and roles from the Catálogos menu. To add a screen: add its `Section` to `src/sections.rs`, `cargo run -- make:crud catalogs/orders --model Order`, register it with `csgt_crud::crud_routes!` in `src/routes/web.rs`, and run `cargo run -- db:seed`.

## Docker and deployment

```shell
docker compose up -d --build                    # the app on :8000 and MySQL
docker compose run --rm app db:seed --force     # once: modules, permissions, god user
```

Set `APP_KEY` (`cargo run -- key:generate --show`), `APP_URL` (the app answers `400` to any other host name), `DB_PASSWORD` and the `CSGT_GOD_*` lines in `.env` first; keep `APP_DEBUG=false`. The container applies pending migrations when it starts and answers `/up` for health checks. Put HTTPS in front of port 8000 and set `middleware.trust_proxies(..)` in `src/app.rs` for your proxy. [ADR 0003](docs/decisions/0003-docker-image.md) explains the image. CI (`.github/workflows/ci.yml`) formats, lints and tests against a MySQL service, runs the frontend tests and builds the Docker image; deploy the image your registry holds with `docker compose pull && docker compose up -d`.

## Keeping the package skills current

`scripts/sync-skills.sh` refreshes `.agents/skills/using-csgt-*` from the packages (pass the directory holding their checkouts, or let it download them).

## Testing

Tests need a MySQL database:

```shell
docker run -d --name csgt-starter-mysql -e MYSQL_ROOT_PASSWORD=password -e MYSQL_DATABASE=laravel -p 33061:3306 mysql:8.4
echo 'DATABASE_URL=mysql://root:password@127.0.0.1:33061/laravel' > .env.testing
cargo test        # includes tests/e2e.rs: login, menu, 401 and the example CRUD
npm test          # the page compiles under Vue, and the published components compile
```

## License

MIT. Based on the [Laravel for Rust skeleton](https://github.com/laravel/rust); see `LICENSE.md`.
