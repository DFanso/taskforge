# TaskForge

A small project and task board built with [Laravel for Rust](https://laravel.com/rust/docs) (Axum + Tokio under the hood), with an Inertia v3 + React + TypeScript + Tailwind v4 frontend and PostgreSQL.

## Features

- **Accounts.** Register, log in with "remember me", and log out. Logins are rate limited per email and IP, and registration is throttled.
- **Projects.** Full CRUD for projects. Every project belongs to its owner, and other users get a 404 through `ProjectPolicy`.
- **Board.** Each project has a three-column board (To do, In progress, Done) with quick-add, one-click status moves, priorities, and due dates. Tasks are sorted by priority.
- **Task detail.** Edit any field and comment on tasks. Only a comment's author can delete it.
- **Dashboard.** Shows counts for projects, open tasks, and overdue tasks, plus what's due in the next 7 days. The queries run concurrently with `task::try_join!`.
- **Daily digest.** A scheduled job runs at 08:00 and emails each owner the tasks due within a day, using a queued mailable rendered from a MiniJinja template.

### Framework features used

| Area | What it uses |
| --- | --- |
| Models | `#[model]` with typed columns, `belongs_to`/`has_many`, query scopes (`is_open`, `is_overdue`, `is_due_within`), and model hooks that maintain `completed_at` |
| Validation | `#[laravel::input]` structs with `Sometimes<T>` for partial updates, `unique`, `confirmed`, and `authorize(...)` hooks bound to route models |
| Authorization | `#[policy]` structs with `Access::deny_as_not_found()` |
| Routing | `resource!` with nested, `scope_bindings()` resources, plus the `Authenticate`, `RedirectIfAuthenticated`, and `Throttle` middleware |
| Inertia | Shared props, flash toasts, history encryption, and `<Form>` with server-side validation errors |
| Queues & mail | `#[derive(Queueable)]` jobs, `#[derive(Mailable)]` with MiniJinja views, and `schedule.job(...).daily_at(...)` |
| Tests | `#[laravel::test]` with `refresh_database`, factories with states, `assert_inertia`, `mail::fake`, and direct job tests |

## Requirements

- Rust 1.99+
- Node.js 22+
- PostgreSQL 15+
- The [Laravel CLI](https://laravel.com/rust/docs/installation) (optional; `cargo run -- <command>` works too)

## Getting started

```bash
cp .env.example .env              # then set DATABASE_URL (URL-encode special characters in the password)
createdb taskforge

cargo run -- migrate --seed       # or: laravel migrate --seed
npm install
npm run build                     # or run `laravel dev` for Vite + server with hot reload
cargo run                         # serves http://127.0.0.1:8000
```

Log in as **test@example.com** with the password **password**. The seeder creates two sample projects.

If port 8000 is taken, set another port and URL:

```bash
SERVER_PORT=8010 APP_URL=http://127.0.0.1:8010 cargo run
```

To run the scheduler and the queue worker for the daily digest:

```bash
cargo run -- schedule:work
cargo run -- queue:work
```

## Testing

The tests use the database in `DATABASE_URL`, and each test runs in a fresh, migrated state.

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
```

CI runs all of these against a PostgreSQL service container (`.github/workflows/ci.yml`).

> **Why PostgreSQL rather than SQLite?** With `laravel-rust` 0.1.4, sqlx-sqlite builds an invalid connection URL from Windows drive-letter paths, so SQLite-backed tests crash on Windows. PostgreSQL works the same on every platform.

## Project layout

```
src/
  app.rs                   application config, middleware, auth pages
  routes/web.rs            routes
  http/handlers/           dashboard, sessions, registrations, projects/{tasks/{comments}}
  models/                  User, Project, Task, Comment, with their factories and policies
  jobs/                    SendDueSoonDigests
  mail.rs                  DueSoonDigest mailable
  console/mod.rs           schedule
database/
  migrations/              projects, tasks, comments
  seeders/                 demo data
resources/
  js/pages/                Inertia pages (Dashboard, Projects/*, Tasks/Show, auth/*)
  js/components/           shared UI
  css/app.css              Tailwind v4 theme tokens and utilities
tests/                     HTTP feature tests and job tests
```

## License

MIT
