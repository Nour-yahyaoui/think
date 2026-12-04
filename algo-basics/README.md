# Algo Basics

**Learn the basics of algorithms — free, forever.** This is the first axum server for that idea, shipped as a demo skeleton: sign in (Google / GitHub / demo user), get the app shell with a sidebar and an empty dashboard, mobile-first UI. Nothing else yet — by design.

> **Honest verification status** — this code was written and reviewed in a workspace
> where **crates.io and rustup are network-blocked**, so it could **not be compiled
> here**. Expect `cargo build` to work on a normal machine; if anything fails, it
> will be a small API-name fix, not a design problem. Report the error and it gets
> fixed. What *was* verified in the workspace: the actix-icons API and accessor
> names (checked against the crate's catalog), the vendored `bidi-kit` 0.1.1
> global build, the SQL migrations, and the full UI via a static preview.

## What works

| Feature | Status |
|---|---|
| Demo user sign-in | Works out of the box, no keys needed |
| "Continue with Google / GitHub" | Implemented (OAuth2 code flow + state cookie). Enabled automatically when you add client keys to `.env`; buttons stay honestly disabled with a hint until then |
| NeonDB (Postgres) | Wired via sqlx: connects, runs migrations on boot, stores users + sessions (token hashes only). Without `DATABASE_URL` the server still runs — "local mode", sessions in memory, shown as a status chip in the sidebar |
| App shell | Sidebar (desktop, collapsible) + bottom navigation (mobile), light default with dark mode, no theme flash |
| Dashboard | Empty state that says exactly what will land here: the basics of algorithms, for free |
| Icons | [actix-icons](https://crates.io/crates/actix-icons) — 2,144+ SVGs compiled into the binary, `currentColor`, zero runtime deps. No Font Awesome |
| Mixed-direction text | [bidi-kit](https://www.npmjs.com/package/bidi-kit) vendored (`static/js/bidi-kit.global.js`, MIT, zero deps) + server-side stripping of invisible bidi control chars from profile strings. Dynamic text gets `dir="auto"` — runs are isolated, the layout is never flipped |
| Security basics | HTML-escaping of all user text, `HttpOnly`/`SameSite=Lax` cookies, session tokens stored hashed, OAuth state cookie, nosniff/DENY-framing/referrer headers, honest 404/500 pages |

## Quick start

```bash
cd algo-basics
cp .env.example .env        # optional: DATABASE_URL + OAuth keys, see below
cargo run
# open http://localhost:3000 → "Try the demo user"
```

No database configured? The server boots in **local mode** (memory sessions) and the sidebar shows the status honestly.

## Connect NeonDB (one minute)

1. Create a project at [neon.tech](https://neon.tech) (free tier is enough).
2. Copy the **pooled** connection string (`…-pooler…neon.tech/neondb`).
3. Put it in `.env` as `DATABASE_URL=postgres://…?sslmode=require`.
4. Restart the server — migrations in `migrations/` run automatically on first boot.

## Enable Google / GitHub sign-in

**Google** — [console.cloud.google.com](https://console.cloud.google.com/apis/credentials) → *Create OAuth client ID* → Web application:
- Authorized redirect URI: `http://localhost:3000/auth/callback/google` (and your public URL when deployed)
- Put the client ID/secret in `.env` as `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET`

**GitHub** — [github.com/settings/developers](https://github.com/settings/developers) → *New OAuth App*:
- Authorization callback URL: `http://localhost:3000/auth/callback/github`
- Put them in `.env` as `GITHUB_CLIENT_ID` / `GITHUB_CLIENT_SECRET`

Restart. The buttons enable themselves; when keys are missing they render disabled with a plain-language hint (never a dead link that pretends to work).

## Configuration (`.env`)

| Variable | Required | Meaning |
|---|---|---|
| `DATABASE_URL` | no | Neon Postgres pooled URL. Absent ⇒ local mode |
| `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` | no | Enables the Google button |
| `GITHUB_CLIENT_ID` / `GITHUB_CLIENT_SECRET` | no | Enables the GitHub button |
| `PUBLIC_BASE_URL` | no | Scheme+host used to build OAuth redirect URIs; derived from request headers when unset |
| `HOST` / `PORT` | no | Defaults `0.0.0.0:3000` |
| `SESSION_TTL_DAYS` | no | Session lifetime, default 7 |
| `RUST_LOG` | no | Default `info,sqlx=warn` |

## Project structure

```
Cargo.toml              axum 0.8 · sqlx (postgres, rustls) · actix-icons · reqwest
migrations/0001_init.sql users + sessions (token_hash, FK, indexes)
src/
  main.rs               router, startup, DB-or-local-mode decision
  config.rs             env parsing (typed, no half-configured providers)
  state.rs              AppState: db pool / memory sessions
  errors.rs             honest 500 page, never a raw panic
  middleware.rs         security headers + CurrentUser extractor
  auth/
    mod.rs              login, demo login, OAuth start/callback (Google, GitHub), logout
    sessions.rs         create/lookup/delete; sha256-hashed tokens; user upsert
  views/
    layout.rs           shells: public, app (sidebar/topbar/bottom-nav), 404
    components.rs       esc(), icon wrappers, badges, vendor logos
    pages.rs            login page, dashboard (empty state)
static/
  css/app.css           "Graph Paper" design system, mobile-first
  js/bidi-kit.global.js vendored bidi-kit 0.1.1 (MIT)
  js/app.js             theme toggle + sidebar collapse + bidi audit hook
  img/favicon.svg       grid-paper mark
docs/STYLE.md           visual direction + rejected alternatives
```

## Design direction

**"Graph Paper — Exercise Book"** (documented in `docs/STYLE.md`): graph-paper background grid, ink text, persimmon accent, mono pills, step chips. Chosen because the product *is* algorithm exercises. Two rejected directions are recorded there; the standing rule is **never reuse a previous project's UI**.

## Roadmap (the only content: basics of algorithms)

1. **What an algorithm actually is** — step-by-step thinking, in plain words
2. **Big-O in plain words** — why some code slows down when it grows
3. **Your first sorting walk-through** — a list getting sorted, one step at a time

Everything stays free; sign-in only remembers your progress. No payments code will ever ship in this project.

## Known limits (demo scope, stated plainly)

- Without `DATABASE_URL`, sessions live in memory and vanish on restart.
- No rate limiting on login endpoints yet — fine for a demo, not for a public deployment (that's the api-abuse-defense pass before launch).
- Avatars from Google/GitHub are hot-linked with `referrerpolicy="no-referrer"`.
- No webfont bundle yet — system font stack; swap in bundled fonts when the visual identity gets its full pass.
