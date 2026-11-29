---
name: performance-engineering
description: Use when Vaalytics feels slow, uses too much CPU/RAM (host or WebView2), leaks memory, janks while scrolling/animating, starts slowly, or when adding background threads, large lists, charts or heavy IPC reads. Measure first with Diagnostics / perf-measure.mjs / CDP, fix the measured bottleneck, re-measure.
---

# Performance engineering (Vaalytics)

Rule from CLAUDE.md: **measure before optimizing**. Every claim of improvement needs before/after numbers from the same build type and conditions.

## 1. Measure

| Question | Tool |
|---|---|
| Idle CPU / RAM, host vs WebView2 | Settings → Diagnostics (on-demand sampling, `diagnostics.rs`) |
| Startup, idle, IPC medians, module first-visit, nav-round leak check | `PERF_DIR=<folder> node scripts/perf-measure.mjs <exe> <label> [navRounds] [idleSecs]` (setup in docs/development/setup.md — `npx tauri build --debug --no-bundle`, copy the exe, use a **copy** of a data folder, alternate A/B/A/B, compare medians) |
| React renders, long tasks, heap | CDP against the real webview (`scripts/cdp.mjs`): `performance.now()` around actions, `performance.getEntriesByType('longtask')`, heap after forced GC, DOM node count |
| Rust hot paths | timing logs (`log::debug!` with `Instant`), unit benchmarks in tests |

Reference measurements exist in `docs/reports/optimization-2026-11-23.md` — compare against them, don't re-learn them (e.g. lazy-loading `App` was measured slower and reverted).

Debug-build CPU is higher than release; compare like with like.

## 2. Known budgets and rules in this codebase

- **No polling while idle.** Background work runs only while relevant: Session tracker's cheap process check (default 5 s) and Client.txt reads every 2 s *only while the game runs*; Deck Intelligence's log thread only while a deck session runs; market background tick refreshes only resources viewed in the last 2 h *and* expired. New loops must have a start/stop condition and park (Condvar) instead of spin/sleep-poll.
- **Event-driven over polling.** Foreground changes come from `SetWinEventHook`, clipboard from OS notifications — never add timers that check these.
- **Keep the main thread free.** Commands that read many rows, wait on the shared DB connection or enumerate processes are `async`.
- **Lists > ~100 rows are virtualized** (`VirtualRows`). Charts are pure SVG with no animation loop.
- **Motion:** transform/opacity only, 150–250 ms. The only loop is `src/app/Atmosphere.tsx` (stepped 3 fps, paused when hidden, off with reduced motion). Measured: 60 fps loop 20–40 % WebView2 CPU vs stepped ~1 % — never add masks, filters, blend modes, blur or per-frame re-raster to that layer or elsewhere.
- **Sections lazy-load** via `React.lazy` in `src/app/sections.ts`; helper windows are lazy; `App` stays in the entry chunk.
- **Refresh only while visible:** data hooks subscribe on mount, unsubscribe on unmount; no fetch on an invisible tab.

## 3. Common causes to check

React / WebView2:
- Effects without cleanup (`listen()` unlisten, intervals, `AbortController`) → leaks across navigation rounds.
- Context values recreated every render → whole-subtree re-renders; unstable props into memoized children.
- Derived data recomputed on each render over large arrays → `useMemo` keyed correctly, or move to Rust.
- State updates per event in a burst → batch/debounce (the tracker already debounces `session:updated`; do the same).
- Layout thrash (read layout → write style in a loop), large DOM, unvirtualized tables.
- Images without dimensions; CSS animating `width/height/top/left/box-shadow/filter`.

Rust host:
- Holding the DB `Mutex` across slow work (network, file reads) → serializes everything; prepare data outside, write in one transaction.
- Per-row inserts outside a transaction; missing indexes on `(game, league, …)` lookups.
- Re-reading whole files instead of `session::reader::read_from` with an offset.
- Unbounded caches/vectors; history not pruned (price history is pruned after 120 days — keep similar bounds).
- Threads woken too often; busy loops; blocking calls inside async runtime tasks.

Use `vercel-react-best-practices` for React-specific patterns, but ignore its Next.js/server sections — this is a client-only Vite app in WebView2.

## 4. Fix and verify

1. Fix the single biggest measured cost first; one change per measurement.
2. Re-run the same measurement; report before/after medians and the conditions.
3. `npm run check:all`; check that behaviour is unchanged (freshness, events, reduced-motion paths).
4. If the result is significant, add it to `docs/reports/` or the module doc so it isn't re-litigated.

Never claim "faster" or "fixed the leak" without the numbers.
