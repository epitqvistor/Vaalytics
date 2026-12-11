//! Converts poe.ninja payloads into `NormalizedItem`s expressed in the game's
//! base unit. Conversion uses only the rates reported in the same response.
//! Lines that cannot be priced are counted and skipped, never invented.

use super::catalog::ICON_CDN;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Bump when normalization output changes, so cached rows are re-derived
/// (stored ETags are dropped once and the next fetch is a full download).
pub const NORMALIZER_VERSION: i64 = 5;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NormalizedItem {
    pub item_id: String,
    pub name: String,
    pub variant: Option<String>,
    pub icon: Option<String>,
    pub value: f64,
    pub divine_value: Option<f64>,
    pub change_7d: Option<f64>,
    pub sparkline: Vec<Option<f64>>,
    pub volume_value: Option<f64>,
    pub listings: Option<i64>,
    /// Base type of unique items (stash endpoints); None for exchange categories.
    #[serde(default)]
    pub base_type: Option<String>,
}

#[derive(Debug, Default)]
pub struct Normalized {
    pub items: Vec<NormalizedItem>,
    /// Lines skipped because they lacked a value or metadata.
    pub skipped: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum NormalizeError {
    #[error("unexpected response format: {0}")]
    Format(#[from] serde_json::Error),
    #[error("source did not report a rate for '{0}'")]
    MissingRate(String),
    /// A well-formed but empty overview: poe.ninja publishes no prices for this
    /// league/category (a league that just started, or one it no longer indexes,
    /// e.g. PoE 2 Standard after the 1.0 launch). Not a format change.
    #[error("no prices published for this league")]
    NoData,
}

// ---------- league index ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct League {
    pub name: String,
    pub display_name: String,
    pub hardcore: bool,
    pub indexed: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IndexState {
    economy_leagues: Vec<RawLeague>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLeague {
    name: String,
    display_name: Option<String>,
    hardcore: Option<bool>,
    indexed: Option<bool>,
    #[serde(default)]
    is_private: bool,
}

pub fn parse_leagues(body: &[u8]) -> Result<Vec<League>, NormalizeError> {
    let state: IndexState = serde_json::from_slice(body)?;
    Ok(state
        .economy_leagues
        .into_iter()
        .filter(|l| !l.is_private)
        .map(|l| {
            let lower = l.name.to_ascii_lowercase();
            League {
                hardcore: l.hardcore.unwrap_or(lower.contains("hardcore") || lower.starts_with("hc ")),
                indexed: l.indexed.unwrap_or(true),
                display_name: l.display_name.unwrap_or_else(|| l.name.clone()),
                name: l.name,
            }
        })
        .collect())
}

// ---------- shared ----------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sparkline {
    total_change: Option<f64>,
    #[serde(default)]
    data: Vec<Option<f64>>,
}

fn icon_url(raw: Option<String>) -> Option<String> {
    let raw = raw?;
    if raw.starts_with('/') {
        Some(format!("{ICON_CDN}{raw}"))
    } else if raw.starts_with(&format!("{ICON_CDN}/")) {
        Some(raw)
    } else {
        None // never load images from unexpected hosts
    }
}

fn finite(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite())
}

/// 7-day change as a ratio. Reported only when the source has at least two data
/// points; otherwise poe.ninja's `totalChange: 0` would read as "no movement".
fn trend(s: Option<Sparkline>) -> (Option<f64>, Vec<Option<f64>>) {
    let Some(s) = s else { return (None, Vec::new()) };
    let points = s.data.iter().filter(|v| v.is_some_and(f64::is_finite)).count();
    let change = if points >= 2 { finite(s.total_change).map(|c| c / 100.0) } else { None };
    (change, s.data)
}

// ---------- exchange ----------

#[derive(Deserialize)]
struct ExchangeResponse {
    core: Core,
    lines: Vec<ExLine>,
    items: Vec<ExItem>,
}

#[derive(Deserialize)]
struct Core {
    primary: String,
    #[serde(default)]
    rates: HashMap<String, f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExLine {
    id: String,
    primary_value: Option<f64>,
    volume_primary_value: Option<f64>,
    sparkline: Option<Sparkline>,
}

#[derive(Deserialize)]
struct ExItem {
    id: String,
    name: String,
    image: Option<String>,
}

pub fn normalize_exchange(body: &[u8], base_unit: &str) -> Result<Normalized, NormalizeError> {
    let resp: ExchangeResponse = serde_json::from_slice(body)?;
    if resp.lines.is_empty() {
        return Err(NormalizeError::NoData);
    }
    let rate = |unit: &str| -> Option<f64> {
        if unit == resp.core.primary {
            Some(1.0)
        } else {
            resp.core.rates.get(unit).copied().filter(|r| r.is_finite() && *r > 0.0)
        }
    };
    let to_base = rate(base_unit).ok_or_else(|| NormalizeError::MissingRate(base_unit.to_string()))?;
    let to_divine = rate("divine");

    let meta: HashMap<String, ExItem> = resp.items.into_iter().map(|i| (i.id.clone(), i)).collect();
    let mut out = Normalized::default();
    for line in resp.lines {
        let (Some(pv), Some(item)) = (finite(line.primary_value), meta.get(&line.id)) else {
            out.skipped += 1;
            continue;
        };
        let (change, spark) = trend(line.sparkline);
        out.items.push(NormalizedItem {
            item_id: line.id.clone(),
            name: item.name.clone(),
            variant: None,
            icon: icon_url(item.image.clone()),
            value: pv * to_base,
            divine_value: to_divine.map(|r| pv * r),
            change_7d: change,
            sparkline: spark,
            volume_value: finite(line.volume_primary_value).map(|v| v * to_base),
            listings: None,
            base_type: None,
        });
    }
    Ok(out)
}

// ---------- stash item overview (PoE 1) ----------

#[derive(Deserialize)]
struct StashResponse {
    lines: Vec<StashLine>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StashLine {
    name: String,
    variant: Option<String>,
    icon: Option<String>,
    details_id: Option<String>,
    chaos_value: Option<f64>,
    exalted_value: Option<f64>,
    divine_value: Option<f64>,
    spark_line: Option<Sparkline>,
    listing_count: Option<i64>,
    /// Linked sockets; distinguishes otherwise identical unique rows (5L/6L).
    links: Option<u8>,
    base_type: Option<String>,
}

/// PoE 2 stash overview: `core` (primary currency + rates, like the exchange
/// endpoint) and lines priced in `primaryValue` (verified 2026-11-17, e.g.
/// `{"core":{"primary":"divine","rates":{"exalted":552.2,…}},"lines":[{"name":"Prism of Belief",
/// "baseType":"Diamond","primaryValue":0.00181,"listingCount":10000,"corrupted":true,…}]}`).
#[derive(Deserialize)]
struct StashV2Response {
    core: Core,
    lines: Vec<StashV2Line>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StashV2Line {
    name: String,
    base_type: Option<String>,
    icon: Option<String>,
    details_id: Option<String>,
    primary_value: Option<f64>,
    listing_count: Option<i64>,
    spark_line: Option<Sparkline>,
    #[serde(default)]
    corrupted: bool,
    variant: Option<String>,
}

#[derive(Deserialize)]
struct StashPeek {
    core: Option<serde::de::IgnoredAny>,
}

fn normalize_stash_v2(resp: StashV2Response, base_unit: &str) -> Result<Normalized, NormalizeError> {
    if resp.lines.is_empty() {
        return Err(NormalizeError::NoData);
    }
    let rate = |unit: &str| -> Option<f64> {
        if unit == resp.core.primary {
            Some(1.0)
        } else {
            resp.core.rates.get(unit).copied().filter(|r| r.is_finite() && *r > 0.0)
        }
    };
    let to_base = rate(base_unit).ok_or_else(|| NormalizeError::MissingRate(base_unit.to_string()))?;
    let to_divine = rate("divine");
    let mut out = Normalized::default();
    for line in resp.lines {
        let (Some(pv), Some(id)) = (finite(line.primary_value), line.details_id) else {
            out.skipped += 1;
            continue;
        };
        let (change, spark) = trend(line.spark_line);
        let parts: Vec<String> = line.corrupted.then(|| "Corrupted".to_string()).into_iter().chain(line.variant.filter(|v| !v.is_empty())).collect();
        out.items.push(NormalizedItem {
            item_id: id,
            name: line.name,
            variant: (!parts.is_empty()).then(|| parts.join(" · ")),
            icon: icon_url(line.icon),
            value: pv * to_base,
            divine_value: to_divine.map(|r| pv * r),
            change_7d: change,
            sparkline: spark,
            volume_value: None,
            listings: line.listing_count,
            base_type: line.base_type.filter(|b| !b.is_empty()),
        });
    }
    Ok(out)
}

pub fn normalize_stash(body: &[u8], base_unit: &str) -> Result<Normalized, NormalizeError> {
    if serde_json::from_slice::<StashPeek>(body)?.core.is_some() {
        return normalize_stash_v2(serde_json::from_slice(body)?, base_unit);
    }
    let resp: StashResponse = serde_json::from_slice(body)?;
    if resp.lines.is_empty() {
        return Err(NormalizeError::NoData);
    }
    let mut out = Normalized::default();
    for line in resp.lines {
        let base = match base_unit {
            "chaos" => finite(line.chaos_value),
            "exalted" => finite(line.exalted_value),
            other => return Err(NormalizeError::MissingRate(other.to_string())),
        };
        let (Some(value), Some(id)) = (base, line.details_id) else {
            out.skipped += 1;
            continue;
        };
        let (change, spark) = trend(line.spark_line);
        out.items.push(NormalizedItem {
            item_id: id,
            name: line.name,
            variant: {
                let parts: Vec<String> = line
                    .links
                    .filter(|l| *l > 0)
                    .map(|l| format!("{l}L"))
                    .into_iter()
                    .chain(line.variant.filter(|v| !v.is_empty()))
                    .collect();
                (!parts.is_empty()).then(|| parts.join(" · "))
            },
            icon: icon_url(line.icon),
            value,
            divine_value: finite(line.divine_value),
            change_7d: change,
            sparkline: spark,
            volume_value: None,
            listings: line.listing_count,
            base_type: line.base_type.filter(|b| !b.is_empty()),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Shapes mirror real responses captured during research (trimmed).
    const POE2_EXCHANGE: &str = r#"{
      "core": {"items": [], "rates": {"exalted": 547.6, "chaos": 7.22}, "primary": "divine", "secondary": "chaos"},
      "lines": [
        {"id": "exalted", "primaryValue": 0.001826, "volumePrimaryValue": 39.67, "maxVolumeCurrency": "divine", "maxVolumeRate": 547.6,
         "sparkline": {"totalChange": -1.03, "data": [-1.19, 1.62, 0.39, 2.07, 0.72, -0.5, -1.03]}},
        {"id": "divine", "primaryValue": 1, "sparkline": {"totalChange": 0, "data": []}},
        {"id": "orphan", "primaryValue": 2},
        {"id": "alch"}
      ],
      "items": [
        {"id": "exalted", "name": "Exalted Orb", "image": "/gen/image/abc/CurrencyAddModToRare.png", "category": "Currency"},
        {"id": "divine", "name": "Divine Orb", "image": "https://evil.example/x.png", "category": "Currency"},
        {"id": "alch", "name": "Orb of Alchemy", "category": "Currency"}
      ]
    }"#;

    #[test]
    fn exchange_converts_primary_to_base_unit() {
        let n = normalize_exchange(POE2_EXCHANGE.as_bytes(), "exalted").unwrap();
        assert_eq!(n.items.len(), 2);
        assert_eq!(n.skipped, 2, "orphan line without item + line without value");
        let ex = &n.items[0];
        assert_eq!(ex.name, "Exalted Orb");
        assert!((ex.value - 0.001826 * 547.6).abs() < 1e-9);
        assert_eq!(ex.divine_value, Some(0.001826));
        assert_eq!(ex.change_7d, Some(-0.0103));
        assert_eq!(ex.icon.as_deref(), Some("https://web.poecdn.com/gen/image/abc/CurrencyAddModToRare.png"));
        let div = &n.items[1];
        assert!((div.value - 547.6).abs() < 1e-9);
        assert_eq!(div.change_7d, None, "no data points means unknown change, not 0 %");
        assert_eq!(div.icon, None, "foreign image hosts are dropped");
    }

    #[test]
    fn exchange_errors_without_base_rate() {
        let body = r#"{"core":{"primary":"divine","rates":{}},"lines":[{"id":"x","primaryValue":1}],"items":[]}"#;
        assert!(matches!(normalize_exchange(body.as_bytes(), "exalted"), Err(NormalizeError::MissingRate(_))));
        // base == primary needs no rate
        assert!(normalize_exchange(body.as_bytes(), "divine").is_ok());
    }

    /// poe.ninja's answer for a league it publishes no prices for (verified
    /// 2026-12-11: PoE 2 Standard and the new 1.0 league right after launch).
    #[test]
    fn empty_overviews_are_no_data_not_a_format_error() {
        let ex = r#"{"core":{"items":[],"rates":{},"primary":"chaos","secondary":"divine"},"lines":[],"items":[]}"#;
        assert!(matches!(normalize_exchange(ex.as_bytes(), "exalted"), Err(NormalizeError::NoData)));
        assert!(matches!(normalize_stash(br#"{"lines":[]}"#, "exalted"), Err(NormalizeError::NoData)));
        let v2 = r#"{"core":{"primary":"divine","rates":{}},"lines":[]}"#;
        assert!(matches!(normalize_stash(v2.as_bytes(), "exalted"), Err(NormalizeError::NoData)));
    }

    #[test]
    fn stash_uses_base_value_and_details_id() {
        let body = r#"{"lines":[
          {"id":135642,"name":"Nightmare Map","icon":"https://web.poecdn.com/gen/image/x/NightmareMapSymbol.png","variant":"Gen-24",
           "sparkLine":{"totalChange":70,"data":[null,null,0,60,70]},"chaosValue":68,"exaltedValue":100.1,"divineValue":0.46,
           "count":399,"detailsId":"nightmare-map-t0-gen-24","listingCount":3972},
          {"id":1,"name":"No price","detailsId":"np"},
          {"id":2,"name":"Replica Farrul's Fur","baseType":"Sleek Coat","links":6,"chaosValue":2852,"detailsId":"replica-farruls-fur-6l","listingCount":8}
        ]}"#;
        let n = normalize_stash(body.as_bytes(), "chaos").unwrap();
        assert_eq!(n.items.len(), 2);
        assert_eq!(n.skipped, 1);
        assert_eq!(n.items[1].variant.as_deref(), Some("6L"));
        assert_eq!(n.items[1].base_type.as_deref(), Some("Sleek Coat"));
        assert_eq!(n.items[0].base_type, None);
        let m = &n.items[0];
        assert_eq!(m.item_id, "nightmare-map-t0-gen-24");
        assert_eq!(m.value, 68.0);
        assert_eq!(m.listings, Some(3972));
        assert_eq!(m.sparkline, vec![None, None, Some(0.0), Some(60.0), Some(70.0)]);
    }

    #[test]
    fn poe2_stash_format_uses_primary_value_and_rates() {
        // Sanitized from the PoE 2 UniqueJewels overview (2026-11-17).
        let body = r#"{"core":{"items":[{"id":"divine"}],"rates":{"exalted":552.2,"chaos":10.4},"primary":"divine","secondary":"chaos"},
          "lines":[
            {"id":1,"itemId":"Prism of Belief Diamond","detailsId":"prism-of-belief-diamond","name":"Prism of Belief","baseType":"Diamond",
             "icon":"https://web.poecdn.com/gen/image/x/Prism.png","category":"[Jewel]","primaryValue":0.00181,"listingCount":10000,"corrupted":true,
             "sparkLine":{"totalChange":1.5,"data":[null,0,1.5]}},
            {"id":2,"detailsId":"heart-of-the-well-diamond","name":"Heart of the Well","baseType":"Diamond","primaryValue":0.09611,"listingCount":10000,"corrupted":false},
            {"id":3,"detailsId":"no-price","name":"No Price","baseType":"Ruby"}
          ]}"#;
        let n = normalize_stash(body.as_bytes(), "exalted").unwrap();
        assert_eq!((n.items.len(), n.skipped), (2, 1));
        let p = &n.items[0];
        assert_eq!((p.item_id.as_str(), p.name.as_str(), p.base_type.as_deref(), p.variant.as_deref()), ("prism-of-belief-diamond", "Prism of Belief", Some("Diamond"), Some("Corrupted")));
        assert!((p.value - 0.00181 * 552.2).abs() < 1e-9);
        assert_eq!((p.divine_value, p.listings), (Some(0.00181), Some(10000)));
        assert_eq!(n.items[1].variant, None);
        let no_rate = br#"{"core":{"primary":"divine","rates":{}},"lines":[{"name":"X","detailsId":"x","primaryValue":1}]}"#;
        assert!(matches!(normalize_stash(no_rate, "exalted"), Err(NormalizeError::MissingRate(_))));
    }

    #[test]
    fn parses_leagues_and_drops_private() {
        let body = r#"{"economyLeagues":[
          {"name":"Runes of Aldur","url":"runesofaldur","displayName":"Runes of Aldur","hardcore":false,"indexed":true,"isPrivate":false},
          {"name":"Hardcore Covens","url":"covenshc","displayName":"Hardcore Covens","isPrivate":false},
          {"name":"Secret","displayName":"Secret","isPrivate":true}
        ]}"#;
        let l = parse_leagues(body.as_bytes()).unwrap();
        assert_eq!(l.len(), 2);
        assert!(!l[0].hardcore && l[0].indexed);
        assert!(l[1].hardcore, "inferred from name when the flag is absent");
    }

    #[test]
    fn rejects_garbage() {
        assert!(normalize_exchange(b"<html>", "chaos").is_err());
    }
}
