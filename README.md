# Souq — سوق

An Arabic-first, RTL storefront, built in public on **Laravel for Rust**.

This repository is the project for a build-in-public series: a real storefront written on the Rust
port of Laravel — same conventions (Eloquent-style models, migrations, queues, Inertia), compiled
instead of interpreted.

> **Status: early scaffold.** This is a fresh Laravel for Rust application. The storefront
> (products, cart, checkout, orders) is being built in the open, feature by feature. Nothing here
> is production-ready yet.

## Stack

| Layer | What |
|---|---|
| Framework | [Laravel for Rust](https://laravel.com/rust/docs) — `laravel-rust` 0.1, edition 2024 |
| Frontend | Inertia + React 19 + TypeScript, Tailwind CSS 4, Vite |
| Database | Postgres (SQLite driver available via the `database-sqlite` feature) |
| Queue / cache | Redis, or the database driver |
| Extras | Server-side rendering support, a WebGPU welcome scene (`vgpu`) |

## Layout

- `src/app.rs` — application configuration, migrations, auth, routing and middleware
- `src/routes/` — route definitions (`web.rs`, `api.rs`, `channels.rs`)
- `src/http/handlers/` — request handlers, one module per resource
- `src/models/`, `src/config/`, `src/console/` — models, config structs, console commands
- `database/migrations/` — SQL migrations
- `resources/js/pages/` — Inertia React pages
- `tests/` — feature and component tests (`#[laravel::test]`)

## Run it

```bash
cp .env.example .env      # set DATABASE_URL and REDIS_URL
cargo run -- migrate      # or: laravel migrate
npm install
npm run dev               # server + queue worker + vite, together
```

Other commands:

```bash
cargo test                      # tests
cargo clippy --all-targets      # lint
cargo fmt                       # format
npm run types:check             # typecheck the frontend
npm run build                   # build assets (build:ssr for SSR)
```

## Following along

The series covers routing, models and migrations, validation, Inertia pages, queues and workflows,
and testing — the same ground as Laravel, in Rust. Notes and the AI-assisted workflow used to build
it are in `AGENTS.md` and `.agents/skills/`.

---

Built by [Mohamed Haroun](https://github.com/mohamed-haroun) — [mohamedharoun.site](https://mohamedharoun.site)
