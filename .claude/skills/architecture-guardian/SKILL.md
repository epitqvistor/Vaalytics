---
name: architecture-guardian
description: Use before adding a module, service, IPC command, DB table, background thread or cross-module dependency in Vaalytics, and when reviewing a change for structure. Enforces game isolation, the module registry, reuse of existing services (Client.txt reader, MarketEngine, TradeService, Update Center) and the Rust/React boundary.
---

# Architecture guardian (Vaalytics)

Goal: every change fits the existing architecture instead of growing a parallel one. Audit first, then design, then code.

## 1. Audit before you design

Read, in this order, only what the change touches:

1. `CLAUDE.md` (rules) → `docs/architecture/overview.md` → `docs/architecture/modules.md` (reusable services table + module checklist).
2. The module's spec in `docs/modules/<module>.md` and any ADR in `docs/decisions/`.
3. The existing code path end to end: React view → hook → `src/core/ipc/commands.ts` wrapper → `src-tauri/src/commands.rs` → service module → store/DB.

Write down (in your reply or plan) what already exists that the change can reuse. If you can't name the existing service for a need, search before creating one:

```
rg -n "<concept>" src src-tauri/src docs
```

## 2. Reuse map — never duplicate these

| Need | Existing owner | Never |
|---|---|---|
| Read Client.txt | `src-tauri/src/session/reader.rs` (`probe`, `read_from`, `last_client_start`; offset + file identity, truncation/replacement) | open your own `File`, add a `notify` watcher, or a second polling loop |
| Find Client.txt | `session/discover.rs` + the paths the user chose in settings | hard-code install paths |
| Parse log lines | `session/log_format.rs` (`LogEvent`) | regex the raw line again in another module |
| React to PoE 2 log events | the Session Intelligence tracker (`session/tracker.rs`) calling hooks such as `campaign::CampaignHook::on_event` | start another thread that tails the same file |
| PoE 1 log on demand | `campaign/sync.rs` (same reader, parser, hook); Deck Intelligence's thread runs only while a deck session runs | an always-on PoE 1 tail |
| Market prices / history | Rust `MarketEngine` (`src-tauri/src/market`) via `useMarketOverview(s)` / `useMarketHistory` | `fetch()` from React, a second poe.ninja client |
| Live listings | `TradeService` (`src-tauri/src/trade`, GGG rate limiter, contact User-Agent) | a second HTTP client to pathofexile.com |
| Versioned game data | Update Center (`src-tauri/src/updates`, register in `updates/registry.rs`, read with `useDatasetChanged`) | fetch a dataset from inside a module |
| Mod data | Rust `crafting_data` (RePoE) | hard-coded mod tables |
| Patch / league rules | `usePatch(game)` / `patchFor` (`src/core/game-data`) | `if (league === "…")` |
| Hotkeys | `overlay::on_foreground` (single registration routine) | `register()` calls anywhere else |
| Provenance / freshness | `ProvenanceTag`, `FreshnessBar` (`src/core/provenance`) | ad-hoc "updated x ago" text |
| UI primitives | `@/shared/components`, `<Icon>`, motion presets | new one-off buttons, tables, durations |

If the existing service is missing a capability, **extend it** (new method, new hook callback, new event) and keep one owner. Write the reason in the PR/commit if you deliberately don't reuse.

## 3. Hard boundaries

- **Game isolation (ADR 0002).** `src/games/poe1` and `src/games/poe2` never import each other; `src/shared` and `src/core` never import a game. `src/games/isolation.test.ts` enforces this — keep it green, don't weaken it. Every game-scoped table has `game` with a CHECK constraint; every game-scoped Rust fn takes `GameId`. Game-only features guard with `require_poe1` / `require_poe2`-style checks.
- **Privileged work in Rust.** Network, filesystem, clipboard, hotkeys, DB live in `src-tauri`. React calls Rust only through typed wrappers in `src/core/ipc/commands.ts`; add the wrapper, the `#[tauri::command]` in `commands.rs` and the `generate_handler!` entry together.
- **Commands that may block are `async`** (DB-heavy reads, process lists, window creation — sync window creation deadlocks on Windows).
- **Capabilities.** `src-tauri/capabilities/main.json` is scoped to the `main` window. Never add `remote` URLs; browser tabs are child webviews of `main` and would inherit them.
- **Errors.** Rust returns `AppResult<T>`; `AppError` serializes to a short public message, details go to the log. No `unwrap()`/`expect()` on runtime data in non-test code.
- **DB.** New migration file in `src-tauri/migrations/` + entry in `MIGRATIONS` (`db.rs`). Never edit a shipped migration.
- **Modules.** Registry `src/core/modules/registry.ts`, views in `src/app/sections.ts` (lazy), docs from `docs/modules/_template.md`. Unbuilt = `planned` with an honest plan, no sample numbers.
- **No idle work.** Background threads sleep/park when their feature isn't active (game not running, view not visible, session not started).

## 4. Design checklist (answer before coding)

1. Which existing module owns this? Which services will it reuse?
2. Is it game-scoped? Where does `GameId` enter, and how is the other game kept out?
3. What runs in Rust vs React? Which new IPC commands/events, with which types?
4. Does it add a background loop? What starts/stops it? Can it piggyback on an existing one?
5. Data kind of every displayed number (market / historical / estimate / user / game data) and its provenance.
6. DB changes → new migration; settings keys → `[A-Za-z0-9._-]`, ≤128 chars.
7. Tests: pure logic in `*.test.ts` / Rust `#[cfg(test)]`; which existing tests guard the boundary.
8. Docs + ADR: significant decisions get `docs/decisions/NNNN-*.md`.

If the honest answer is "this needs a new architecture" (new process model, replacing a service, cross-cutting rewrite), **stop and ask the user** with the trade-offs before writing code.

## 5. Review checklist (for diffs)

- [ ] No new import between `games/poe1` ↔ `games/poe2`, or from `shared`/`core` into `games`.
- [ ] No frontend `fetch` to external hosts; no new HTTP client beside `market/http.rs` / `trade/`.
- [ ] No new Client.txt open/watch/poll outside `session::reader` callers that already exist.
- [ ] New commands registered in all three places; blocking ones are `async`.
- [ ] Migrations appended, none edited; `game` column + CHECK on game-scoped tables.
- [ ] No hard-coded league names, prices, endpoints or sample data without `<SampleDataNotice />`.
- [ ] Spec/doc updated; registry + sections updated for module changes.
