# PLAN — Axum · HTML rendered in .rs files · actix-icons · bidi-kit

**Status: PLAN ONLY — no code written, per instruction.**

---

## 1. Stack decision record

| Layer | Choice | Why | Rejected for now |
|---|---|---|---|
| Server framework | **axum** | Your declared standard for Rust web apps | actix-web, Rocket |
| HTML | **Rendered in .rs files** — view modules returning HTML strings, no template engine, no SPA | Your declared preference (help-me-trading pattern) | askama/maud files, Tera, React SPA |
| Icons | **actix-icons crate** (server-side) | 2,558 SVG icons compiled into the binary — zero runtime deps, no filesystem, no network; inherits `currentColor`; this is standing convention #3 | Font Awesome (banned), CDN/npm icon routes (unnecessary here) |
| Mixed-direction text | **bidi-kit** (vendored classic script + server-side `<bdi>` for known strings) | Your own package; 23 kB `bidi-kit.global.js` needs no bundler — ideal for server-rendered HTML; standing convention #4 | Rewriting bidi logic in Rust, flipping layout to RTL |
| Styling | Tailwind compiled to one static CSS file (+ design tokens in CSS variables) | Same as help-me-trading; no CDN flash, deterministic | Tailwind CDN (prototype only) |
| Frontend JS | One small progressive-enhancement file only (bidi apply, theme toggle, sidebar) | Server-rendered pages barely need JS | Any bundler/framework |

---

## 2. How the pieces fit

```
Request → axum Router → handler (thin: parse input, call service)
        → views::pages::X (builds HTML in .rs, composing components)
        → actix-icons SVGs interpolated inline (static, trusted)
        → known Arabic strings already wrapped in <bdi dir lang>
        → Html<String> response
        → browser: static/css/app.css + static/js/bidi-kit.global.js + app.js
                   (bidi-kit handles user-generated / dynamic text, dir="auto")
```

One binary serves everything: HTML handlers + `/static` assets. No separate frontend build.

---

## 3. Repo layout (project-blueprint conventions)

```
Cargo.toml
.env.example            ← names only, never real secrets (R-002)
docs/                   ← BRIEF.md · DECISIONS.md · STYLE.md · RUNBOOK.md
migrations/             ← if a database is confirmed
src/
  main.rs               ← router, state, middleware, startup
  state.rs              ← AppState (db pool, config)
  config.rs             ← env parsing, typed
  errors.rs             ← error type + HTML 404/500 pages
  routes/               ← one module per resource; handlers stay thin
  views/
    layout.rs           ← <html> shell: lang, dir, head, css, favicon, nav
    components.rs       ← icon(), button(), card(), badge(), table(), input(), toast()
    pages/              ← one module per page, fn per screen → Html<String>
  services/             ← business logic, zero HTML
  db/                   ← queries only
static/
  css/app.css           ← compiled Tailwind + token variables
  js/bidi-kit.global.js ← vendored from dist (23 kB, zero deps)
  js/app.js             ← tiny enhancements (apply(), theme, sidebar)
  fonts/                ← Cairo + latin faces bundled locally
  img/                  ← favicon, logo
```

---

## 4. Views-in-.rs conventions

- **One function per screen**, composing component functions. Page fns return the HTML response type; components return strings.
- `layout::shell(Page { title, lang, dir, active_nav, content })` owns `<html lang=…>`, meta, css link, nav, footer. **`lang` on `<html>` is mandatory** (bidi-kit's rule #1).
- **Escape discipline (appsec rule):** user-supplied text goes through one escaping helper before interpolation — never raw interpolation. actix-icons SVG strings are trusted statics and may interpolate as-is.
- Handlers never build HTML inline; views never contain business logic or queries.
- Icon wrapper convention: decorative → `aria-hidden` span; meaningful → `role="img"` + label; **icon-only buttons get their accessible name on the button**, not the artwork.

---

## 5. actix-icons integration

- Dependency: `actix-icons = "1.0"` (2,144 icons today; the 1.1.0 guide adds 414 Tabler outlines → 2,558 when published).
- Typed accessors (`icons::home()`, `icons::settings()`) or kebab-case `get("name")` for name-driven nav rendering. Rust keywords resolve via `_icon` accessors (`box_icon`, `type_icon`, `move_icon`).
- All icons: 24×24 viewBox, `currentColor`, stroke 2 — so they follow the palette automatically; size in `em` (e.g. 1.25em) so they scale with text.
- A central `icon(name, size)` component so every icon is wrapped, sized and labelled the same way.
- CDN/npm variants exist but are **not needed**: HTML is built in Rust, so the crate keeps zero runtime network/filesystem. Reserve CDN for fully-static prototype pages only.

---

## 6. bidi-kit integration (two-tier)

**Tier 1 — server-side, deterministic UI strings** (nav, labels, buttons, statuses):
- Known Arabic strings are wrapped at render time in the views with `<bdi dir="rtl" lang="ar">…</bdi>`; French stays LTR. No JS needed for these.

**Tier 2 — client-side, dynamic/user text** (comments, names, inputs, toasts):
- Vendor `dist/bidi-kit.global.js` into `static/js/` (sets `window.bidiKit`; works with a plain script tag, no bundler, no npm install at runtime).
- User-text elements get `dir="auto"` (bidi-kit's rule #2), or `kit.apply(el, text)` for dynamic insertion.
- `stripBidiControls()` on user input before storing — blocks invisible U+202E spoofing.
- Dev-only: `kit.audit()` flags bidi control chars in content.

**Numbers & phones inside Arabic** (prices, `+216…`): keep the number **with its own punctuation** as one LTR run — server-side wrap, or `segments()` logic client-side. This is exactly the failure mode bidi-kit documents.

**Fonts:** `FONT_STACKS.arabic` + raised line-height; bundle Cairo locally with system Arabic fallbacks — one word must never render in two faces.

**Standing rule #4 restated:** bidi-kit *isolates text runs*; it never flips the layout. Positioning stays as built; only the text runs get direction.

---

## 7. UX ride-alongs (from memory — confirm at build time)

- **Unique UI is mandatory** (no-same-UI-twice rule): before any build I propose **3 distinct visual directions** (different ancestor/palette/type/radius/layout); you pick one; the two rejects are recorded in `docs/STYLE.md`. "Ledger & Ink" (matjari) and the AgencyOS paper-green set are off the table by default.
- help-me-trading's UX set (skeleton loaders, resizable + collapsible sidebar, bottom mobile nav, light default + dark mode, no FOUC) — **carry over or fresh?** Default: propose fresh, since every project gets its own identity.
- Non-negotiables regardless of direction: 320px-first responsive, 44px tap targets, loading/empty/error/success states everywhere, keyboard + focus-visible, WCAG AA contrast in both themes, `prefers-reduced-motion`.

---

## 8. Milestones

| Milestone | Scope | Gate |
|---|---|---|
| **M0 — Skeleton** | Router, state, error pages, layout shell, static dir; one sample page proving icons + bidi render end-to-end | Page serves, icons visible, `<bdi>` present |
| **M1 — Design** | 3 UI directions proposed → you pick → tokens into `docs/STYLE.md` + `app.css` | Direction locked, rejects recorded |
| **M2 — Pages & data** | Real screens, routes, db layer + migrations (engine TBD), forms with server-side validation + CSRF | Critical path works with real data |
| **M3 — Polish** | All four states, dark mode without FOUC, full bidi pass (`audit` clean), responsive sweep | No raw 500s, no direction bugs |
| **M4 — Verify** | cargo test + smoke script, a11y pass, appsec checklist (escape audit, headers, session rules if auth) | Checklists pass/fail green |
| **M5 — Ship** | Deploy target, `write-documentation` README, handoff pack | Docs truthful, runbook exists |

---

## 9. Verification & definition of done

- Zero unescaped interpolations (grep-able audit).
- Every icon-only control named; every decorative icon hidden.
- `bidi-kit` audit clean; mixed Arabic/French/Arabizi sentences render with punctuation on the correct side.
- Contrast AA in light + dark; 320px → desktop no horizontal overflow.
- `cargo test` green + smoke script over critical routes.
- README written usage-first (write-documentation skill).

---

## 10. Open questions before coding starts

1. **Which app is this stack for?** New project, or a rebuild of an existing one (matjari-web in axum?) — this decides M2 entirely.
2. **Database?** Postgres + sqlx / SQLite / none.
3. **Auth?** If yes: sessions + auth-and-access skill patterns from day one.
4. **Tailwind compiled** (recommended) or plain CSS tokens?
5. **Deploy target?** axum needs a server host (VPS/Docker, Fly, Railway…) — Vercel's Vite shape doesn't apply here.
6. **UI direction:** fresh 3-way choice, or inherit the help-me-trading UX set?

---

## 11. Skills to load when coding starts

vibecoder-orchestrator (flow) · project-blueprint (repo/docs) · backend-api-design (any endpoints) · appsec-hardening (escape/CSRF/headers) · auth-and-access (if auth) · distinctive-visual-style (3 directions) · frontend-craft + responsive-mobile-first + accessibility (states/a11y) · ux-writing-and-onboarding (copy incl. Arabic/French) · testing-and-verification · production-readiness · write-documentation (M5).
