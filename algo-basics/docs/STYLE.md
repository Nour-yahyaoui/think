# STYLE.md — Algo Basics visual direction

Recorded per the distinctive-visual-style skill: one chosen direction, rejected
alternatives written down, and the standing **no-same-UI-twice** rule honored.

## Chosen: "Graph Paper — Exercise Book"

**Ancestor:** a math exercise book — graph paper, ink pen, red pen for corrections.
The product teaches algorithms; the exercise book is where algorithmic thinking
actually happens, so the design derives from that object instead of decorating a
generic template.

| Token | Value | Note |
|---|---|---|
| Background | `#faf9f7` + 24px graph grid (`rgba(30,42,58,.055)` lines) | the signature surface |
| Surface | `#ffffff` | cards |
| Ink | `#1e2a3a` | text |
| Muted | `#5c6773` / `#8b95a1` | secondary text |
| Accent | `#e05d3d` (persimmon "red pen"), ink-hover `#b23f24` | primary actions, active nav, step chips |
| Ok / Warn | `#2f7d5c` / `#b7862c` | DB status dot |
| Border | `#e6e3dc` / strong `#d5d1c8` | hairlines, dashed for placeholders |

- **Type:** system sans stack (interface) + system mono (badges, chips, status, code). No webfont yet — the full identity pass bundles one later.
- **Radius:** 8 / 12 / 16 by role. **Motion:** 150ms ease, `prefers-reduced-motion` honored.
- **Layout:** mobile-first; bottom navigation under 900px; collapsible left sidebar above it (250px ⇄ 68px icon rail).
- **Signature elements:** graph-paper background, numbered step chips (red-pen circles), mono `SOON` pills, dashed placeholder borders for "not built yet" content.
- **Dark mode:** night-grid variant (`#14161a` bg, same grid at 4.5% white, accent `#ff7a55`). Light is the default; toggle is instant and persisted without FOUC.

## Rejected directions (recorded, not shipped)

1. **"Chalk Slate"** — dark-first chalkboard look with chalk-white strokes. Rejected: the user's standing preference is **default light with dark support**, and a dark-first design inverts that; its slate tones also drift back toward the limits-video navy we must not repeat.
2. **"Terminal Mint"** — light terminal, mono-led typography, mint prompt-green. Rejected: mono-led reads "developer tool", and mint-green sits too close to the Ledger & Ink / AgencyOS green family already used on matjari-web.

## Anti-repetition ledger

- ❌ Ledger & Ink (matjari-web): warm paper `#f3f0e9` + ledger-green `#0e5c4a` + right dark rail — **do not reuse**.
- ❌ AgencyOS paper-and-ink + green accent + dark nav rail — **do not clone**.
- ❌ Limits videos: dark navy. ❌ JS videos: ivory + `#f7df1e` yellow editorial.
- ✅ Algo Basics: Graph Paper — distinct ancestor, palette, layout signature.

If a future direction is requested, propose **three new distinct options** (different
ancestor, palette, type voice, radius and layout) and let the human pick; record the
rejects here again.
