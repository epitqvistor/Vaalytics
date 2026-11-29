---
name: poe-data-integrity
description: Use whenever Vaalytics code parses, stores, caches, converts, values or displays Path of Exile data — item text, Client.txt events, poe.ninja market data, official Trade listings, RePoE/game data, Update Center datasets, deck/loot/session valuations. Enforces game isolation, provenance, honest unknowns, source etiquette (rate limits, cache headers, User-Agent) and safe updates.
---

# PoE data integrity (Vaalytics)

Wrong data presented confidently is the worst bug this app can have. Every value must be real, attributable, correctly scoped and honestly labelled.

## 1. Scope every datum

- **Game:** PoE 1 and PoE 2 never share prices, item definitions, currencies, settings, caches or history (ADR 0002). Every game-scoped row has `game` + CHECK; every Rust fn takes `GameId`; queries always filter by game.
- **League:** part of every market query and history row. Historical league data is never mixed into current-league views. League names come from data (`usePatch(game)`, market league list), never hard-coded.
- **Patch:** branch on `usePatch(game).definition?.mechanics`; e.g. PoE 1 3.30 has no Scarabs (Threads).
- **Unit:** store in the game's base unit — PoE 1 **chaos**, PoE 2 **exalted** (+ divine). Convert only with rates from the same response. Bump `NORMALIZER_VERSION` whenever normalization output changes.

## 2. Provenance and honesty

- Five kinds (`DataKind`): market (live) · historical · estimate (calculated, never shown as confirmed) · user · game data. Show it with `ProvenanceTag`; live screens show `<FreshnessBar>` (source, age, last error).
- **Unknown stays unknown.** Missing price → "no price", never 0, never an average of neighbours. ROI only with a known cost. Low-confidence entries (< 5 listings) are marked/hidden by default.
- **Never invent** prices, listings, sellers, drop rates, endpoints or item data. Sample data only with `<SampleDataNotice />` and `sample_seller_NN`.
- **Never price rares/uniques from a name alone.** Captured loot is "captured", not "all loot"; copy location ≠ drop location.
- Finished Deck Intelligence sessions keep their original valuation; uncertain/duplicate reads are never auto-confirmed.

## 3. Parsing

- **Item text:** per-game parsers in `src/games/<id>/parser` on the shared core `src/shared/item-parser`. Every new format or edge case gets a fixture copied from real game output (no hand-invented item text). Unrecognized lines are reported, not dropped silently.
- **Client.txt:** only through `session::reader` (offset on line boundaries, file identity, truncation/replacement handling, lossy UTF-8, 64 KB line cap) and `session::log_format`. Never a second watcher/poller. Lines in other languages or unexpected formats are counted as parse misses, not guessed. Timestamps via `session/localtime.rs`.
- **Clipboard:** read only right after the price-check hotkey, or (Loot Journal) right after an OS clipboard-change notification while a PoE 2 window is foreground. Non-item text is discarded immediately, never stored or logged.
- **Game data:** mods/bases from RePoE via Rust `crafting_data`; versioned datasets (cards, leagues, campaign…) through the Update Center. Don't hard-code tables that a source provides.

## 4. External sources — etiquette is a correctness requirement

- All network calls from Rust: market via `MarketEngine` (`src-tauri/src/market`), listings via `TradeService` (`src-tauri/src/trade`), datasets via Update Center (`src-tauri/src/updates`). The frontend never fetches.
- **poe.ninja:** respect `Cache-Control: max-age` (clamped 5 min–6 h), ETag/`If-None-Match`, spaced requests (≥ 0.5 s, ≤ 3 in flight), `Retry-After` on 429, interest-driven refresh only. Endpoints are undocumented — the `live_` tests are the canary.
- **pathofexile.com Trade:** honour `X-Rate-Limit-*` / `Retry-After` through `trade/ratelimit.rs`; never send without the user's contact in the User-Agent; never bypass the limiter. Research scripts: ≥ 12 s per search (30 searches/5 min earned a 30-minute IP ban).
- Never scrape behind login, never handle the user's session cookies in the frontend, never ask for passwords.

## 5. Caching and updates

- Cache-first reads return stored data with `fetchedAt`/`expiresAt`/`lastError`; stale data stays visible **with** a warning.
- Update Center: check never installs; only validated, review-free updates from established sources auto-apply; diffs are validated (`updates/validate.rs`) before replacing data; failed validation keeps the old dataset. Patch notes are information only.
- Campaign data updates follow `/campaign-update` (`.claude/commands/campaign-update.md`): dry run first, never auto-edit book rewards.
- Deck sessions are backed up as JSON (`decks/backup.rs`) after every change.

## 6. Tests to add with any data change

- Normalizer/parser fixtures mirroring real payloads (both games where relevant).
- Isolation: a query for PoE 1 never returns PoE 2 rows (store tests).
- Unit tests for conversions, rounding and "unknown" paths (no silent zeros).
- Live canary (`cargo test --manifest-path src-tauri/Cargo.toml -- --ignored live_`) after touching endpoints.

## Review checklist

- [ ] Every query filters by `game` (and `league` for market/history).
- [ ] No hard-coded league names, prices, endpoints or rates.
- [ ] Unknowns render as unknown; estimates are labelled estimates.
- [ ] Source, age and errors are visible for live data.
- [ ] Requests go through the existing Rust services with their limiter/cache.
- [ ] Fixtures come from real game/source output.
