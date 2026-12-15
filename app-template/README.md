# CSGT application template

A minimal [Laravel for Rust](https://laravel.com/rust/docs) application template in the `csgt-utils` repository (`laravel-rust` 0.3).

- Server-rendered MiniJinja views that mount Vue 3 components inside `<csgt-layout>` from [`@csgt/sidebar`](https://www.npmjs.com/package/@csgt/sidebar) (Bootstrap 5.3). No Inertia.
- MySQL, with the users, sessions, cache, and jobs migrations and a `User` model.
- Developed test-first. See `AGENTS.md` for the rules and `.agents/skills/` for guides.

## Getting started

Run these commands from this directory. To start a separate app, copy the template files into the new project, including the dotfiles such as `.env.example` and `.github/`.

```shell
cp .env.example .env     # set DATABASE_URL (MySQL) and APP_KEY
npm install && npm run build
cargo run -- migrate
cargo run                # http://localhost:8000
```

## Testing

Tests need a MySQL database:

```shell
docker run -d --name csgt-starter-mysql -e MYSQL_ROOT_PASSWORD=password -e MYSQL_DATABASE=laravel -p 33061:3306 mysql:8.4
echo 'DATABASE_URL=mysql://root:password@127.0.0.1:33061/laravel' > .env.testing
cargo test
```

## License

MIT. Based on the [Laravel for Rust skeleton](https://github.com/laravel/rust); see `LICENSE.md`.
