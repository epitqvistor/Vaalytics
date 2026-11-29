---
name: desktop-ui-quality
description: Use when building or changing any Vaalytics screen, component, table, chart, dialog, overlay or animation, and when reviewing UI. Enforces the "Vaal / Obsidian instrument" design system — tokens, typography, density, motion presets, accessibility and honest data states — and rejects generic AI-dashboard aesthetics.
---

# Desktop UI quality (Vaalytics)

The project's own design system wins over any generic design skill (frontend-design, ui-ux-pro-max, web-design-guidelines). Use those for craft and accessibility checks, never to introduce gradients, glass, glow, neon, oversized headings or decorative cards.

Source of truth, in order:
1. `src/styles/index.css` (`@theme` tokens) — actual values.
2. `docs/modules/design-system.md` → section **"Vaal / Obsidian instrument" redesign (0.21)** — current. The later "Principles / Tokens / Typography / Surfaces" tables in that file describe the superseded 0.6 look (orange accent, glass blur); where they disagree, 0.21 and `index.css` win.
3. Dev builds: Settings → Design system (live gallery of every component).

## Build rules

- **Components:** compose from `@/shared/components` (`Button`, `IconButton` with `label`, `Input`, `Select`, `Switch`, `SegmentedControl`, `Panel`, `PageHeader`, `Modal`, `Table/Th/Tr/Td/ItemCell`, `Stat/StatTile`, `EmptyState`, `Skeleton`, `Badge`, `Kbd`, `ErrorBoundary`). Icons only via `<Icon name>` from `@/shared/icons` (20 px grid, 1.5 px stroke). If something is missing, add it to the shared library with a gallery entry — not a one-off in a module.
- **Tokens only:** `bg-bg-2`, `bg-surface`, `bg-elevated`, `text-fg-muted`, `border-line`, `text-accent`… Never raw hex, never arbitrary colour values in components.
- **Surfaces:** solid layered stone (`panel`, `bg-surface`, `bg-elevated`; `well` for recessed fields). Shadows only under floating layers. No blur, glass, glow, gradients (the background layer in `Atmosphere.tsx` is the only exception).
- **Bronze `accent`** only for: primary action, active/current state, selected data point, chart line. Not headings, not ordinary borders, not every icon.
- **Vaal marks** are a closed set: `vaal-lintel`, `vaal-step`, `vaal-rule`. Add no ornaments.
- **Typography:** Segoe UI Variable. Page title 20 px semibold; panel title 13 px semibold; headline figures 24 px display; labels 12 px sentence case `fg-muted` (no tracked-uppercase micro-labels). Every number uses `tabular`. Cascadia Mono only for code/regex.
- **Density & geometry:** 13 px base; controls 28/32 px; table rows 36 (dense 32), header 32; panel header 40, padding 16; grid gap 16; page padding 28 × 20; pages use `max-w-page`; radii 2–4 (6 only for floating).
- **Tables:** numeric columns right-aligned + tabular, `Th sort/onSort` → `aria-sort`; hairline separators; virtualize > ~100 rows.
- **Motion:** only presets from `@/shared/design/motion` — no ad-hoc durations/easings. 150–250 ms, transform/opacity only, colour transitions 120 ms, no hover lift/press scale, no looping animation. `MotionConfig reducedMotion="user"` is global; respect Settings → Reduce motion.
- **Change indicators:** sign + arrow, never colour alone (`ChangeText`).

## Honest states (non-negotiable)

Every data view has: loading (`EmptyState loading` / `Skeleton`), error (`EmptyState icon="error"` with the real reason), empty, and stale. Live data shows `<FreshnessBar>`; every number can show its kind via `ProvenanceTag` (market · historical · estimate · user · game data). Sample data renders `<SampleDataNotice />` and sellers are `sample_seller_NN`. No buttons or nav for features that don't work.

## Anti-patterns to reject ("generic AI dashboard")

KPI-card grids with icons in coloured circles; gradient hero headers; glassmorphism; neon or purple accents; emoji in UI; giant numbers with tiny context; everything in rounded cards; centred marketing layouts; drop shadows on every panel; spinners for sub-200 ms work; skeletons that don't match the final layout; uppercase tracked labels; placeholder "Lorem"/fake charts.

## Interaction & accessibility

- Keyboard: every action reachable; visible focus ring (`copper`); Esc closes modals/popovers; focus is trapped in modals and restored after.
- `IconButton` always has `label`; decorative icons `aria-hidden`.
- Text contrast ≥ 4.5:1 (`fg-subtle` is metadata only).
- Hit targets ≥ 28 px; no hover-only affordances for essential actions.
- Desktop window: content reflows from ~1100 px wide to ultrawide; no horizontal page scroll.

## Verify visually — required

Type checks don't prove UI. Look at it in the real app (WebView2), not just Vite in a browser:

```
# PowerShell, dev only; QA data folder so the real DB is untouched
$env:VAALYTICS_DATA_DIR="$env:TEMP\vaalytics-qa"; $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9333 --remote-allow-origins=http://127.0.0.1"; npm run app:dev
node scripts/cdp.mjs shot.png "<js that navigates; returns a value>"
```

Check both games (PoE 1 and PoE 2 themes), loading/empty/error states, reduced motion, and a narrow + wide window. Playwright CLI (`playwright-cli` skill) can drive the Vite page at `http://localhost:1420` for layout checks, but Tauri IPC is unavailable there — final QA happens in the real app.
