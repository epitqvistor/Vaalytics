/**
 * Vaalytics release notes, bundled with the app (no network: the release repo is
 * private and there is no self-updater). Written from the release commits/tags.
 * Add an entry with every version bump (docs/development/release.md); keep the
 * newest first. `unreleased` marks changes on main that have no version yet.
 */
export interface ChangelogEntry {
  version: string;
  /** ISO date of the release (or of the last change while unreleased). */
  date: string;
  title: string;
  changes: string[];
  unreleased?: boolean;
}

export const CHANGELOG: readonly ChangelogEntry[] = [
  {
    version: "0.25.5",
    date: "2026-12-11",
    title: "Path of Exile 2 1.0: market categories and empty leagues",
    changes: [
      "PoE 2 market categories follow poe.ninja's 1.0 menu: Omens, Catalysts, Liquid Emotions and Abyssal Bones (renamed), plus the new Unique Relics and Precursor Tablets. Unique Relics are priced in the Loot Journal.",
      "When poe.ninja publishes no prices for a league (PoE 2 Standard since 1.0, or a league that has just started) the tracker says so instead of reporting unexpected data, and keeps the last saved prices.",
      "The league picker marks leagues poe.ninja lists without pricing them.",
    ],
  },
  {
    version: "0.25.4",
    date: "2026-12-08",
    title: "Campaign Intelligence: ready for the Path of Exile 2 1.0 client",
    changes: [
      "Recognises the 1.0 game client. Path of Exile 2 1.0 removes the Interludes, so with a 1.0 client they are no longer recommended, planned or listed as missed; progress you already have is kept.",
      "A banner explains what the 0.5.5 campaign data doesn't cover yet: Acts 5 and 6, and where the Interlude rewards moved. Full 1.0 campaign data follows once guides and real 1.0 logs exist.",
    ],
  },
  {
    version: "0.25.3",
    date: "2026-12-08",
    title: "Campaign Intelligence: campaign data cross-checked with POE2WAY",
    changes: [
      "PoE 2 campaign data checked against the POE2WAY Act Guide (0.5 league): every permanent reward it lists matches; The Rust King, Zalmarath, the Molten Vault and Rakkar are now confirmed by two sources.",
      "New details: the full wording of Rakiata's Lesson on Whakapanu Island, the Reforging Bench from the Molten Vault, the Silver Coin to Navali for Yama's points, and Ignagduk's spear to Servi as a separate charm choice.",
      "Where guides still disagree the entry stays marked as a conflict; Dreadnought Vanguard is marked as possibly removed.",
    ],
  },
  {
    version: "0.25.0",
    date: "2026-11-26",
    title: "Mercenary Intelligence: value a Mercenary Warrant for sale",
    changes: [
      "New PoE 1 module (Economy → Mercenary Intelligence): paste a warrant (or press the Price Checker hotkey on it) to read its family, skills and the supports bound to each skill, with a status on every field you can correct.",
      "Asking range, suggested list price and quick-sale target from comparable listings on the official Trade site, with the comparison level, number of asks, freshness and confidence — or an honest \"insufficient data\".",
      "Every factor links to its evidence; a Research tab shows all 37 families, their skill pools and supports, the rules and controlled with/without comparisons.",
    ],
  },
  {
    version: "0.24.0",
    date: "2026-11-26",
    title: "Show Vaalytics over the game with Insert",
    changes: [
      "Press Insert in Path of Exile (Windowed or Windowed Fullscreen) to bring Vaalytics to the front on the game's monitor; press it again to minimise it and return to the game.",
      "The key works only while a Path of Exile or Vaalytics window is focused, so other apps keep their Insert. Change or turn it off in Settings → General → Show over the game.",
      "Exclusive Fullscreen can't show any window over the game — use Windowed Fullscreen.",
    ],
  },
  {
    version: "0.21.1",
    date: "2026-11-26",
    title: "Smoother navigation, new background",
    changes: [
      "Switching sections no longer shows a loading spinner: section code is loaded in the background ahead of time.",
      "New minimal background across the whole window: Vaal stonework with a soft light slowly drifting over it.",
    ],
  },
  {
    version: "0.21.0",
    date: "2026-11-26",
    title: "New look: Vaal / Obsidian",
    changes: [
      "Complete visual redesign: solid dark surfaces, aged-bronze accents, calmer controls and one type scale.",
      "Dashboard: key prices in one strip, price trend with period change, low and high, gainers and decliners side by side.",
      "Charts with precise axes, date labels that fit the width and a clear hover readout.",
      "Better contrast for secondary text; numbers aligned with tabular figures everywhere.",
      "Subtle animated background (off with Settings → Reduce motion) and this What's new panel.",
    ],
  },
  {
    version: "0.20.2",
    date: "2026-11-26",
    title: "Map Lab and Farming Lab removed",
    changes: ["The PoE 1 Map Lab and Farming Lab modules were removed. Stored data is left untouched."],
  },
  {
    version: "0.20.1",
    date: "2026-11-26",
    title: "Game selection artwork",
    changes: ["Illustrated PoE 1 and PoE 2 artwork on the game selection screen and in the sidebar."],
  },
  {
    version: "0.20.0",
    date: "2026-11-26",
    title: "Update Center",
    changes: [
      "Central, versioned game-data synchronisation for both games: check, review before and after, partial apply, rollback.",
      "Sync history, source health, league profiles and official patch-notes analysis.",
      "Deck Intelligence reads its Divination Card list from the Update Center.",
    ],
  },
  {
    version: "0.19.0",
    date: "2026-11-26",
    title: "Deck Intelligence (PoE 1)",
    changes: [
      "Stacked Deck opening sessions from Client.txt and one-shot ground screenshots read with Windows OCR.",
      "Review queue, duplicate protection, history with original valuations, statistics and card collection.",
      "Client.txt import and CSV / JSON export.",
    ],
  },
  {
    version: "0.18.1",
    date: "2026-11-25",
    title: "Divination cards priced from poe.ninja",
    changes: ["Cards show the poe.ninja price per card, full set and copied stack; Trade is searched only on request."],
  },
  {
    version: "0.18.0",
    date: "2026-11-25",
    title: "Ultimatum Checker (PoE 1)",
    changes: [
      "Check an Inscribed Ultimatum with the price-check hotkey: modifier ratings, risk verdict and trial planner.",
      "Sacrifice and reward valued from poe.ninja with a break-even rate; open the search on Trade.",
    ],
  },
  {
    version: "0.17.0",
    date: "2026-11-25",
    title: "Price Check rework",
    changes: [
      "Transparent valuation: every listing gets a verdict, outliers are excluded, confidence comes with reasons.",
      "Local weapon and armour stats, Quick / Advanced / Base type modes, more pseudo totals.",
      "Compact item summary and listing rows; copy price or whisper.",
    ],
  },
];

/** Compares dotted versions numerically ("0.20.10" > "0.20.9"). */
export function compareVersions(a: string, b: string): number {
  const pa = a.split(".").map(Number);
  const pb = b.split(".").map(Number);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const d = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (d !== 0) return d;
  }
  return 0;
}

/**
 * Entries relevant to the running build: everything released up to `appVersion`,
 * plus unreleased entries (they describe changes already in this build).
 * A released entry newer than the build is never shown.
 */
export function changelogFor(appVersion: string, entries: readonly ChangelogEntry[] = CHANGELOG): ChangelogEntry[] {
  return entries.filter((e) => e.unreleased || compareVersions(e.version, appVersion) <= 0);
}
