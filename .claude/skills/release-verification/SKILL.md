---
name: release-verification
description: Use after a milestone, before claiming a change works, before committing a release, and when bumping the Vaalytics version or building the NSIS installer. Runs the real checks (typecheck, Vitest, cargo test/check, build), verifies in the real app, checks versions/changelog/migrations/docs, and reports only what was actually observed.
---

# Release verification (Vaalytics)

Iron rule: **never state that something works, passes or builds unless you ran it in this session and saw the output.** Quote the summary lines. If a step was skipped or couldn't run, say so plainly.

## Level 1 — every meaningful change

```powershell
npm run check:all        # tsc (app + tests + vite config) + vitest + cargo test
```
Rust-only changes also: `npm run check:rust`. Report counts (tests passed/failed/ignored) from the real output. A failing or flaky test is reported, not hidden, re-run silently or deleted.

Also check:
- `git status` / `git diff --stat` — only intended files changed; no stray debug code, `.only`, `console.log`, `dbg!`.
- Architecture guards still green: `src/games/isolation.test.ts`, `src/core/modules/registry.test.ts`, icon grid test, `engine.test.ts` (crafting).
- Endpoint changes: `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored live_` (network; pace trade requests).
- Parser changes: fixtures added for every new format (`src/games/<id>/parser`).

## Level 2 — user-visible changes

Run the real app with a QA data folder (never the real DB from a dev run — see docs/development/setup.md, MSIX virtualization):

```powershell
$env:VAALYTICS_DATA_DIR="$env:TEMP\vaalytics-qa"; npm run app:dev
```
Exercise the changed flow in **both games where applicable**, plus loading/empty/error states. Use CDP screenshots (`scripts/cdp.mjs`) as evidence. If the flow needs the game running (hotkeys, Client.txt, clipboard capture), say it wasn't exercised unless it actually was.

## Level 3 — release

1. **Version** bumped identically in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` (and `Cargo.lock` updated by cargo).
2. **Changelog** entry in `src/core/app/changelog.ts`; clear `unreleased` on the released entry.
3. **Migrations** appended only; schema upgrade from the previous release's DB works (open a copy of an older DB with the new build).
4. **Docs** updated: module spec(s), `docs/modules/README.md`, ADR for significant decisions, CLAUDE.md if a rule changed.
5. **Dependencies**: no unexplained additions in `package.json`/`Cargo.toml`; `npm ls --depth=0` clean; lockfiles committed.
6. **Security config**: `capabilities/main.json` still scoped to `main`, no `remote` URLs; no CDP flag or `VAALYTICS_DATA_DIR` default baked into release code.
7. **Build**: `npm run app:build` → `src-tauri/target/release/bundle/nsis/Vaalytics_<version>_x64-setup.exe`. Record size.
8. **Install test** (when releasing): silent install `/S`, app starts, opens the existing database, idle CPU near zero, silent uninstall keeps user data (procedure in docs/development/release.md).
9. **Honesty in notes**: the installer is **unsigned** (SmartScreen warning) and there is **no self-updater** — never claim otherwise.

## Report template

```
Verified (ran, output seen):
- npm run check:all — tsc ok; vitest N passed; cargo test N passed, M ignored
- <app flow> in PoE 1 / PoE 2 — screenshot <path>
Not verified:
- <what, and why (needs game running / no network / not requested)>
Risks / follow-ups:
- …
```

Use `superpowers:verification-before-completion` discipline: evidence before assertions.
