# CSGT application template

A minimal Laravel for Rust (`laravel-rust` 0.3) application template for the csgt packages. Pages are server-rendered MiniJinja templates that mount Vue 3 components inside the `<csgt-layout>` component of `@csgt/sidebar` (Vue 3 + Bootstrap 5.3). There is no Inertia, React, or Tailwind. The database is MySQL. The csgt packages (auth, cancerbero, crud, utils admin, menu) are wired in `src/app.rs`; read `docs/decisions/0002-wire-the-csgt-packages.md` before changing the wiring.

## Rules

- **TDD: write the failing test first.** Add the test under `tests/`, run it and see it fail for the right reason, then implement until it passes. Do not write production code without a failing test that demands it.
- Never print user data in a way that bypasses the Vue delimiter guard in `src/view.rs` (no `|safe`, `Html::raw`, or `tojson` in text content with untrusted data): Vue compiles the server-rendered DOM, so a printed `{{ ... }}` would execute. To output Vue syntax on purpose, use `{% raw %}...{% endraw %}`. See `docs/decisions/0001-neutralise-vue-delimiters-in-printed-values.md`.
- Code, comments, commit messages, and docs are in English.
- Never guess framework APIs: read the installed docs (see the `writing-laravel-rust-apps` skill).

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`). Authenticated routes sit in the `(Authenticate, Acl::new())` group: the handler path names the permission.
- `src/sections.rs` — The modules (`Section`s) that seeders write to the permission tables and the menu.
- `scripts/setup.sh`, `scripts/sync-skills.sh` — Project setup (never prints `CSGT_GOD_PASSWORD`) and the refresh of the package skills.
- `Dockerfile`, `compose.yaml`, `docker/` — The image and the local/production stack.
- `resources/js/vendor/` — Components published by `crud:publish` and `admin:publish`; refresh, do not edit.
- `src/http/handlers/` — Request handlers organized by resource.
- `src/view.rs` — MiniJinja output formatter that breaks `{{` in every printed value (Vue template injection guard).
- `docs/decisions/` — Architecture decision records.
- `src/http/middleware/` — Application middleware (`share_layout` gives every page the user and the menu).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Database migrations.
- `resources/views/` — MiniJinja templates (`layouts/app.html` holds `<csgt-layout>`; pages extend it).
- `resources/js/app.js` — Vue 3 entry: registers `CsgtSidebar` and page components, mounts `#app`.
- `resources/sass/` — `app.scss` imports Bootstrap and the sidebar CSS; `_variables.scss` overrides Bootstrap variables.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Format check: `cargo fmt --check`
- Frontend tests (Vue compile of rendered HTML and of the published components): `npm test`
- Set up a new database: `scripts/setup.sh` (migrations, god user, seeders, components, assets); re-run seeders after editing `src/sections.rs`: `cargo run -- db:seed`
- Docker: `docker compose up -d --build`
- Build frontend assets: `npm run build` (dev server: `npm run dev:vite`)
- Never print, log or render `CSGT_GOD_PASSWORD`.
- Tests need MySQL. Set `DATABASE_URL` (in `.env.testing`, git-ignored, or the environment), e.g. `docker run -d --name csgt-starter-mysql -e MYSQL_ROOT_PASSWORD=password -e MYSQL_DATABASE=laravel -p 33061:3306 mysql:8.4` and `DATABASE_URL=mysql://root:password@127.0.0.1:33061/laravel`.

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `using-csgt-auth`, `using-csgt-cancerbero`, `using-csgt-crud`, `using-csgt-menu`, `using-csgt-utils` — How to use each csgt package (copied by `scripts/sync-skills.sh`).
- `csgt-frontend` — Pages as MiniJinja views that mount Vue components inside `<csgt-layout>`, passing JSON props safely, and Vite assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
