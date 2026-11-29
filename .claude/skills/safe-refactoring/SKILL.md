---
name: safe-refactoring
description: Use when restructuring, renaming, moving, splitting or deduplicating existing Vaalytics code (Rust or TypeScript) without changing behaviour. Pins behaviour with tests first, changes in small verified steps, traces every caller (IPC, events, settings keys, DB), and never silently drops functionality.
---

# Safe refactoring (Vaalytics)

A refactor changes structure, not behaviour. If behaviour must change too, do it in a separate, explicitly described step.

## 0. Decide whether to refactor at all

- Is there a concrete reason (bug-prone duplication, blocking a feature, measured cost)? "Looks old" is not one.
- Prefer the smallest change that achieves the goal. No rewrites of working modules without the user's approval — ask first for anything that replaces a service, changes a public IPC contract, changes a DB schema, or touches more than one module's ownership.

## 1. Map the blast radius before editing

For every symbol you will touch, find all users:

```
rg -n "\bSymbolName\b" src src-tauri/src
rg -n "command_name" src/core/ipc/commands.ts src-tauri/src/commands.rs src-tauri/src/lib.rs
```

Check the non-obvious couplings in this codebase:

- **IPC contract**: TS wrapper in `src/core/ipc/commands.ts` ↔ `#[tauri::command]` in `commands.rs` ↔ `generate_handler!`. Argument names are camelCase on the TS side; renaming a Rust param silently breaks the call.
- **Events**: string names such as `session:updated`, `market:updated`, `overlay:status` — `rg` both the `emit` and the `listen` sides.
- **Settings keys** stored in SQLite (`app_settings`, `game_settings`) — renaming a key loses users' saved values unless you migrate it.
- **DB**: column/table names in SQL strings; shipped migrations are immutable.
- **Serde shapes**: field renames change JSON the frontend reads (`#[serde(rename_all = "camelCase")]`).
- **Backups / exports**: Deck Intelligence JSON backups (`decks/backup.rs`) and session exports must keep reading old files.
- **Lazy sections**: `src/app/sections.ts` dynamic imports and the module registry.

List what you found before the first edit.

## 2. Pin behaviour

- Run the relevant tests first and record the result (`npm test -- <path>`, `cargo test --manifest-path src-tauri/Cargo.toml <filter>`).
- If the code has no test covering what you're moving, add a characterization test that asserts the current output (including edge cases and error messages) **before** refactoring. Parsers: use real fixtures already under `src/games/<id>/parser` / Rust test fixtures.

## 3. Change in small, reversible steps

1. One mechanical move per step (extract fn, move file, rename). Keep the old export as a re-export temporarily if many callers exist.
2. After each step: `npm run typecheck` and/or `npm run check:rust`, plus the pinned tests.
3. Don't mix formatting churn, dependency upgrades or "while I'm here" fixes into the refactor diff.
4. Never delete code you can't prove unused (`rg` for dynamic uses: string command names, event names, registry ids, `sections.ts` imports).

## 4. Verify

- `npm run check:all` (typecheck + vitest + cargo test) — paste the actual summary lines.
- For UI-affecting refactors, open the affected screens in the real app (see `release-verification` skill: CDP QA with `VAALYTICS_DATA_DIR`).
- Diff review: `git diff --stat` — every touched file should be explainable by the refactor's goal.

## 5. Report honestly

State: what moved, what callers were updated, which tests prove equivalence, anything you couldn't verify (e.g. "game-running path not exercised"). If any functionality was removed, say so explicitly and why — never silently.

## Red flags — stop and ask

- A test had to be changed to pass (other than import paths) → you probably changed behaviour.
- You're about to edit a shipped migration, a settings key, or a public event name.
- The refactor is growing past the module you started in.
