---
name: root-cause-debugging
description: Use for any Vaalytics bug, crash, wrong number, stuck state, test failure or "it doesn't work" report — Rust host, WebView2/React, IPC, SQLite, Client.txt tracking, hotkeys/overlay, market or trade data. Reproduce, gather evidence from logs/DB/CDP, find the actual cause, fix it there, prove it with a regression test.
---

# Root-cause debugging (Vaalytics)

Complements `superpowers:systematic-debugging`; this skill adds where the evidence lives in Vaalytics. No fix before a hypothesis is confirmed by evidence.

## 1. Pin down the symptom

Write one sentence: *expected X, observed Y, under conditions Z* (game PoE 1/PoE 2, league, game running or not, dev or installed build, version from `package.json`).

## 2. Gather evidence (pick what applies)

| Layer | Where to look |
|---|---|
| Rust host | Logs: `%LOCALAPPDATA%\app.vaalytics.desktop\logs\` (rotating 2 MB × 3). `AppError` details are logged there (`command failed: …`), the UI only gets the short public message. |
| Database | `%APPDATA%\app.vaalytics.desktop\vaalytics.db` (WAL). Inspect a **copy** (sqlite3 backup API), never the live file. `PRAGMA user_version` = schema version. |
| Dev runs from the Claude app | MSIX virtualization: `%APPDATA%` writes from a packaged parent land in `%LOCALAPPDATA%\Packages\…\LocalCache\Roaming`. Always run dev builds with `VAALYTICS_DATA_DIR=<qa folder>` (docs/development/setup.md). "database disk image is malformed" in dev has been this before. |
| Frontend | Real webview over CDP: `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9333 --remote-allow-origins=http://127.0.0.1" npm run app:dev`, then `node scripts/cdp.mjs shot.png "<js returning a value>"` to read state/console and screenshot. Dev only — never ship the flag. |
| IPC | Compare the TS wrapper (`src/core/ipc/commands.ts`) with the Rust signature (`commands.rs`): param names (camelCase), serde shapes, `async` vs sync (sync commands block the main thread; sync window creation deadlocks). |
| Client.txt pipeline | `session/reader.rs` (offset, file identity, truncation/replacement), `session/tracker.rs` status/error strings, `session/log_format.rs` parse of the exact line. Reproduce with a temp `Client.txt` in a Rust test (see existing tests in `tracker.rs`, `decks/mod.rs`). |
| Hotkeys / overlay | `OverlayStatus` (`overlay_status`, event `overlay:status`); keys register only while the game window is foreground (`overlay::on_foreground`). |
| Market | `market_fetches` row: `fetchedAt`, `expiresAt`, `etag`, `lastError`; `NORMALIZER_VERSION`; live canary `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored live_` (network). |
| Trade | Rate-limit state in `trade/ratelimit.rs`; `X-Rate-Limit-*` headers. Don't hammer the API to reproduce — pace ≥12 s per search (a 30-searches/5-min burst caused a 30-minute IP ban). |
| Performance-looking bugs | Settings → Diagnostics (host + WebView2 CPU/memory); `scripts/perf-measure.mjs`. |

Copy exact error text; don't paraphrase it.

## 3. Reproduce minimally

- Prefer a failing unit test (Vitest `*.test.ts`, Rust `#[cfg(test)]`) that shows the bug without the game running.
- If it needs the real app, write the exact reproduction steps and the data folder used.
- If you cannot reproduce, say so and list what evidence would distinguish the hypotheses — don't guess-fix.

## 4. Hypothesise → test → narrow

- One hypothesis at a time, each with a check that could falsify it (log line, DB query, added `log::debug!`, unit test).
- Trace data backwards from the wrong output to the first place it's wrong. Fix there, not where it's displayed.
- Watch for the usual suspects here: game mix-ups (missing `game` filter / wrong `GameId`), league mix-ups (history vs current), unit mix-ups (PoE 1 chaos vs PoE 2 exalted base unit), stale cache (expiry/ETag), offsets not on line boundaries, sync command blocking, events emitted before the listener mounts, React effects missing cleanup.

## 5. Fix at the cause

- Smallest change that removes the cause. No catch-and-ignore, no `unwrap_or_default()` that hides bad data, no UI-side clamp of a wrong number, no retry loop around a logic error.
- Unknown values stay unknown (never 0); errors surface honestly (CLAUDE.md "no fake data").
- Temporary diagnostics: remove them or downgrade to `debug` before finishing.

## 6. Prove it

1. The regression test fails before the fix and passes after (show both runs).
2. `npm run check:all` (and `npm run check:rust` if only Rust changed) — quote the real summary.
3. If it was user-visible, verify in the real app and say how.

## 7. Report

Symptom → root cause (file:line) → why it happened → fix → evidence (test names/output) → what remains unverified.
