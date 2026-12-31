use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::ggg_client::rate_limiter::RateLimitSnapshot;
use crate::parser::{ItemRarity, ModifierKind, ParsedItem};

use super::archetypes::{
    is_attribute_mod, is_caster_weapon_class, is_chaos_res_mod, is_dead_or_filler_mod,
    is_elemental_res_mod, is_jewel_class, is_non_gear_endgame_class, rare_mod_priority_score,
    score_tablet_mod, score_waystone_mod, ItemArchetype,
};
use super::base_advisor::BaseAlertTier;
use super::currency_rates::CurrencyRates;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyItemEntry {
    pub name: String,
    pub category: String,
    pub exalted_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EconomySnapshot {
    pub league: String,
    pub updated_at: Option<String>,
    /// Lowercase item name/base -> Exalted price per unit
    pub unit_prices_exalted: HashMap<String, f64>,
    #[serde(default)]
    pub items: Vec<EconomyItemEntry>,
}

impl EconomySnapshot {
    pub fn load_from_dir(cache_dir: &Path, league: &str) -> Self {
        let safe_league: String = league
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let path = cache_dir.join(format!("economy_snapshot_{safe_league}.json"));
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(parsed) = serde_json::from_str::<EconomySnapshot>(&raw) {
                return parsed;
            }
        }
        Self {
            league: league.to_string(),
            updated_at: None,
            unit_prices_exalted: HashMap::new(),
            items: Vec::new(),
        }
    }

    pub fn save_to_dir(&self, cache_dir: &Path) -> Result<(), std::io::Error> {
        std::fs::create_dir_all(cache_dir)?;
        let safe_league: String = self
            .league
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let path = cache_dir.join(format!("economy_snapshot_{safe_league}.json"));
        let json = serde_json::to_string(&self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, json)
    }

    pub fn is_fresh(&self, max_age_secs: i64) -> bool {
        let Some(ref ts) = self.updated_at else {
            return false;
        };
        let Ok(dt) = chrono::DateTime::parse_from_rfc3339(ts) else {
            return false;
        };
        let age = chrono::Utc::now().signed_duration_since(dt).num_seconds();
        age >= 0 && age < max_age_secs && !self.unit_prices_exalted.is_empty()
    }

    pub fn lookup_price(&self, name: &str) -> Option<f64> {
        self.unit_prices_exalted
            .get(&name.trim().to_ascii_lowercase())
            .copied()
    }

    /// Fetches public bulk prices (currency, runes, omens, essences, uniques) from poe2scout.
    /// Zero cookies, honest User-Agent, gracefully ignores individual category failures.
    pub async fn fetch_from_poe2scout(
        http: &Client,
        league: &str,
        user_agent: Option<&str>,
    ) -> Self {
        let league_enc = urlencoding::encode(league.trim());
        let endpoints: [(&str, String); 13] = [
            ("Currency", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Currency")),
            ("Runes & Soul Cores", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Runes")),
            ("Ritual & Omens", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Ritual")),
            ("Essences", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Essences")),
            ("Ultimatum", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Ultimatum")),
            ("Fragments", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Fragments")),
            ("Breach", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Breach")),
            ("Delirium", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Delirium")),
            ("Expedition", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Expedition")),
            ("Unique Accessories", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Uniques/ByCategory?category=accessory")),
            ("Unique Armour", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Uniques/ByCategory?category=armour")),
            ("Unique Weapons", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Uniques/ByCategory?category=weapon")),
            ("Unique Jewels", format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Uniques/ByCategory?category=jewel")),
        ];

        let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(4));
        let mut join_set = tokio::task::JoinSet::new();
        let ua_owned = user_agent.map(|s| s.to_string());

        for (category, url) in endpoints {
            let client = http.clone();
            let sem = std::sync::Arc::clone(&semaphore);
            let ua = ua_owned.clone();
            let cat_owned = category.to_string();
            join_set.spawn(async move {
                let _permit = sem.acquire_owned().await.ok()?;
                let mut req = client.get(&url);
                if let Some(ua) = ua.as_deref() {
                    req = req.header(reqwest::header::USER_AGENT, ua);
                }
                let resp = req.send().await.ok()?;
                if !resp.status().is_success() {
                    return None;
                }
                let body = resp.json::<serde_json::Value>().await.ok()?;
                let mut items: Vec<&serde_json::Value> = Vec::new();
                super::currency_rates::collect_item_objects(&body, &mut items);
                let mut local_prices: Vec<(String, f64)> = Vec::new();
                let mut local_entries: Vec<EconomyItemEntry> = Vec::new();
                for entry in items {
                    let Some(p) = super::currency_rates::extract_exalted_price(entry) else {
                        continue;
                    };
                    let display_name = super::currency_rates::get_str_ci(entry, &["text", "name"])
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty());
                    if let Some(ref dname) = display_name {
                        local_entries.push(EconomyItemEntry {
                            name: dname.clone(),
                            category: cat_owned.clone(),
                            exalted_value: (p * 100.0).round() / 100.0,
                        });
                    }
                    for key_field in [["text"], ["name"]] {
                        if let Some(name) = super::currency_rates::get_str_ci(entry, &key_field) {
                            let k = name.trim().to_ascii_lowercase();
                            if !k.is_empty() {
                                local_prices.push((k, p));
                            }
                        }
                    }
                }
                Some((local_prices, local_entries))
            });
        }

        let mut prices = HashMap::new();
        let mut dedup_entries: HashMap<(String, String), EconomyItemEntry> = HashMap::new();
        while let Some(res) = join_set.join_next().await {
            if let Ok(Some((local_prices, local_entries))) = res {
                for (k, p) in local_prices {
                    prices.insert(k, p);
                }
                for entry in local_entries {
                    let key = (entry.category.clone(), entry.name.to_ascii_lowercase());
                    dedup_entries.insert(key, entry);
                }
            }
        }

        let mut sorted_items: Vec<EconomyItemEntry> = dedup_entries.into_values().collect();
        sorted_items.sort_by(|a, b| {
            b.exalted_value
                .partial_cmp(&a.exalted_value)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.cmp(&b.name))
        });

        Self {
            league: league.to_string(),
            updated_at: if prices.is_empty() {
                None
            } else {
                Some(chrono::Utc::now().to_rfc3339())
            },
            unit_prices_exalted: prices,
            items: sorted_items,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum StashItemStatus {
    InstantPriced,
    NeedsTradeCheck,
    HighValueAlert,
    Unpriced,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StashValuedItem {
    pub listing_id: String,
    pub stash_name: String,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub icon: Option<String>,
    pub stack_size: u32,
    pub listed_price_label: Option<String>,
    pub estimated_unit_exalted: Option<f64>,
    pub estimated_total_exalted: Option<f64>,
    pub estimated_total_label: Option<String>,
    pub status: StashItemStatus,
    pub potential_score: u8,
    pub badge: Option<String>,
    pub valuation_note: String,
    pub parsed_item: ParsedItem,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StashValuationResponse {
    pub account_name: String,
    pub league: String,
    pub total_indexed_in_account: u64,
    pub scanned_count: usize,
    pub available_tabs: Vec<String>,
    pub total_estimated_exalted: f64,
    pub total_estimated_label: String,
    pub instant_priced_count: usize,
    pub action_needed_count: usize,
    pub high_value_alerts_count: usize,
    pub cached: bool,
    pub economy_snapshot_loaded: bool,
    pub items: Vec<StashValuedItem>,
    pub rate_limit: RateLimitSnapshot,
}

/// Offline scoring for endgame Waystones, Precursor Tablets, and Trial Keys (0 network calls).
pub fn score_endgame_item_offline(
    item: &ParsedItem,
) -> Option<(u8, StashItemStatus, Option<String>, String)> {
    match item.item_class.trim().to_ascii_lowercase().as_str() {
        "waystones" => {
            let tier = item.waystone_tier.unwrap_or(1);
            let is_delirious = item
                .modifiers
                .iter()
                .any(|m| m.normalized_text.to_ascii_lowercase().contains("delirious"));
            let reward_mods = item
                .modifiers
                .iter()
                .filter(|m| score_waystone_mod(m) >= 80)
                .count();

            if tier >= 16 || (tier >= 15 && is_delirious) {
                let badge = if is_delirious {
                    "Delirious Endgame Map"
                } else {
                    "T16 Endgame Waystone"
                };
                Some((
                    90,
                    StashItemStatus::HighValueAlert,
                    Some(badge.to_string()),
                    "High-demand T16 / Delirious Waystone — Price Check!".to_string(),
                ))
            } else if tier == 15 && reward_mods >= 2 {
                Some((
                    74,
                    StashItemStatus::NeedsTradeCheck,
                    Some("Juiced T15 Waystone".to_string()),
                    "T15 Waystone with strong reward rolls — Price Check.".to_string(),
                ))
            } else if tier == 15 {
                Some((
                    56,
                    StashItemStatus::NeedsTradeCheck,
                    Some("T15 Waystone".to_string()),
                    "Endgame T15 sustain Waystone.".to_string(),
                ))
            } else if tier == 14 {
                Some((
                    42,
                    StashItemStatus::Unpriced,
                    None,
                    "T14 progression Waystone — low single-map trade demand.".to_string(),
                ))
            } else {
                Some((
                    18,
                    StashItemStatus::Unpriced,
                    None,
                    "Low-tier Waystone (T1–T13) — use or 3-to-1 Reforge.".to_string(),
                ))
            }
        }
        "tablets" => {
            let best_mod = item
                .modifiers
                .iter()
                .map(score_tablet_mod)
                .max()
                .unwrap_or(0);
            let reward_count = item
                .modifiers
                .iter()
                .filter(|m| score_tablet_mod(m) > 0)
                .count();

            if best_mod >= 88 && reward_count >= 2 {
                Some((
                    86,
                    StashItemStatus::HighValueAlert,
                    Some("Juiced Precursor Tablet".to_string()),
                    "High-demand 2-mod Precursor Tablet — Price Check!".to_string(),
                ))
            } else if reward_count >= 1 {
                Some((
                    70,
                    StashItemStatus::NeedsTradeCheck,
                    Some("Precursor Tablet".to_string()),
                    "Endgame Tower Tablet — check live price.".to_string(),
                ))
            } else {
                Some((
                    52,
                    StashItemStatus::NeedsTradeCheck,
                    Some("Clean Precursor Tablet".to_string()),
                    "Base Precursor Tablet — check base floor.".to_string(),
                ))
            }
        }
        "trial coins" | "inscribed ultimatum" => {
            let ilvl = item.item_level.unwrap_or(0);
            if ilvl >= 75 {
                Some((
                    68,
                    StashItemStatus::NeedsTradeCheck,
                    Some("Endgame Trial Key (iLvl 75+)".to_string()),
                    "Ascendancy / high-level Trial Key — check market floor.".to_string(),
                ))
            } else {
                Some((
                    20,
                    StashItemStatus::Unpriced,
                    None,
                    "Low-level Trial Key (< iLvl 75) — low trade demand.".to_string(),
                ))
            }
        }
        _ => None,
    }
}

/// Offline potential score (0..100) for a Rare item in a dump tab so players can
/// separate vendor trash from the Top Rares worth checking on Trade2.
pub fn score_rare_offline(item: &ParsedItem) -> (u8, Vec<String>) {
    let cls_lower = item.item_class.to_ascii_lowercase();
    let is_jewel = is_jewel_class(&item.item_class);
    let is_focus = cls_lower.contains("foci") || cls_lower.contains("focus");
    let is_caster = is_caster_weapon_class(&item.item_class) || is_focus;
    let is_belt = cls_lower.contains("belt");

    // 1. Rare Jewels: 0 DPS, 0 local defences, no T1/T2 tier tags — score purely on mod synergy.
    if is_jewel {
        let mut high_synergy = 0usize;
        let mut decent = 0usize;
        for m in &item.modifiers {
            if m.kind == ModifierKind::Rune || is_dead_or_filler_mod(&m.normalized_text) {
                continue;
            }
            let p = rare_mod_priority_score(m, true, false);
            if p >= 80 {
                high_synergy += 1;
            } else if p >= 45 {
                decent += 1;
            }
        }
        return if high_synergy >= 4 {
            (94, vec!["4× Synergistic Jewel Mods".to_string()])
        } else if high_synergy == 3 {
            let s = if decent >= 1 { 82 } else { 76 };
            (s, vec!["3× Synergistic Jewel Mods".to_string()])
        } else if high_synergy == 2 && decent >= 1 {
            let s = if decent >= 2 { 68 } else { 62 };
            (s, vec!["Multi-Mod Rare Jewel".to_string()])
        } else {
            let s = (18 + (high_synergy as i32 * 12) + (decent as i32 * 6)).min(42) as u8;
            (s, Vec::new())
        };
    }

    let mut score: i32 = 15;
    let mut reasons: Vec<String> = Vec::new();

    if let Some(dps) = item.weapon.total_dps {
        if dps >= 500.0 {
            score += 45;
            reasons.push(format!("High DPS ({dps:.0})"));
        } else if dps >= 320.0 {
            score += 28;
            reasons.push(format!("Solid DPS ({dps:.0})"));
        }
    }

    if let Some(es) = item.defences.energy_shield {
        if es >= 450 {
            score += 40;
            reasons.push(format!("High ES ({es})"));
        } else if es >= 250 {
            score += 22;
            reasons.push(format!("Good ES ({es})"));
        }
    }
    if let Some(ev) = item.defences.evasion {
        if ev >= 1100 {
            score += 32;
            reasons.push(format!("High Evasion ({ev})"));
        }
    }
    if let Some(ar) = item.defences.armour {
        if ar >= 1100 {
            score += 30;
            reasons.push(format!("High Armour ({ar})"));
        }
    }
    if let Some(sp) = item.defences.spirit {
        if sp >= 50 {
            score += if is_caster { 32 } else { 28 };
            reasons.push(format!("+{sp} Spirit"));
        } else if is_caster && sp >= 30 {
            score += 20;
            reasons.push(format!("+{sp} Spirit"));
        }
    }

    let mut t1_count = 0usize;
    let mut t2_count = 0usize;
    let mut high_priority_mod_count = 0usize;
    let mut scarce_mod_count = 0usize;
    let mut sum_ele_res = 0.0f64;
    let mut sum_chaos_res = 0.0f64;
    let mut sum_attributes = 0.0f64;
    let mut scored_flat_attack = false;
    let mut scored_mana = false;
    let mut scored_charm_slots = false;
    let mut extra_priority_bonus = 0i32;

    for m in &item.modifiers {
        if m.kind == ModifierKind::Rune {
            continue;
        }
        let norm = m.normalized_text.to_ascii_lowercase();
        let val = m.primary_value.unwrap_or(0.0);
        let mod_priority = rare_mod_priority_score(m, false, is_caster);
        if mod_priority >= 75 {
            high_priority_mod_count += 1;
        }
        if super::affix_db::spawn_weight_multiplier(&m.normalized_text, m.primary_value) >= 1.35 {
            scarce_mod_count += 1;
        }

        if let Some(ele) = is_elemental_res_mod(m) {
            sum_ele_res += ele;
        }
        if let Some(ch) = is_chaos_res_mod(m) {
            sum_chaos_res += ch;
        }
        if let Some(attr) = is_attribute_mod(m) {
            sum_attributes += attr;
        }

        let mut already_scored = false;

        if norm.contains("to level of all") || norm.contains("to level of ") {
            if let Some(v) = m.primary_value {
                if v >= 3.0 {
                    score += 48;
                    reasons.push(format!("+{v:.0} Skill Levels"));
                    already_scored = true;
                } else if v >= 2.0 {
                    score += 35;
                    reasons.push(format!("+{v:.0} Skill Levels"));
                    already_scored = true;
                } else if v >= 1.0 {
                    score += 18;
                    reasons.push("+1 Skill Level".to_string());
                    already_scored = true;
                }
            }
        } else if norm.contains("increased movement speed") {
            if let Some(v) = m.primary_value {
                if v >= 30.0 {
                    score += 32;
                    reasons.push(format!("{v:.0}% Movement Speed"));
                    already_scored = true;
                } else if v >= 25.0 {
                    score += 15;
                    already_scored = true;
                }
            }
        } else if norm.contains("increased rarity of items found") {
            if let Some(v) = m.primary_value {
                if v >= 25.0 {
                    score += 22;
                    reasons.push(format!("+{v:.0}% Rarity"));
                    already_scored = true;
                }
            }
        } else if norm.contains("to maximum life") {
            if let Some(v) = m.primary_value {
                if v >= 95.0 {
                    score += 16;
                    already_scored = true;
                }
            }
        } else if is_belt && !scored_charm_slots && norm.contains("charm slot") && val >= 2.0 {
            score += 24;
            reasons.push("2+ Charm Slots".to_string());
            scored_charm_slots = true;
            already_scored = true;
        } else if !scored_flat_attack
            && norm.contains("adds # to #")
            && norm.contains("damage to attacks")
            && val >= 16.0
        {
            score += 18;
            reasons.push("High Flat Attack Dmg".to_string());
            scored_flat_attack = true;
            already_scored = true;
        } else if !scored_mana && norm.contains("to maximum mana") && val >= 120.0 {
            score += if is_caster { 15 } else { 16 };
            reasons.push("High Mana".to_string());
            scored_mana = true;
            already_scored = true;
        } else if is_caster {
            if norm.contains("increased spell damage") {
                if val >= 85.0 {
                    score += 26;
                    reasons.push(format!("{val:.0}% Spell Damage"));
                    already_scored = true;
                } else if val >= 55.0 {
                    score += 16;
                    reasons.push(format!("{val:.0}% Spell Damage"));
                    already_scored = true;
                }
            } else if norm.contains("damage as extra") {
                if val >= 22.0 {
                    score += 24;
                    reasons.push(format!("{val:.0}% Dmg as Extra"));
                    already_scored = true;
                } else if val >= 15.0 {
                    score += 15;
                    reasons.push(format!("{val:.0}% Dmg as Extra"));
                    already_scored = true;
                }
            } else if norm.contains("increased cast speed") {
                if val >= 20.0 {
                    score += 22;
                    reasons.push(format!("{val:.0}% Cast Speed"));
                    already_scored = true;
                } else if val >= 14.0 {
                    score += 14;
                    reasons.push(format!("{val:.0}% Cast Speed"));
                    already_scored = true;
                }
            } else if (norm.contains("critical hit chance for spells")
                || norm.contains("critical damage bonus"))
                && val >= 25.0
            {
                score += 16;
                reasons.push("Spell Crit Roll".to_string());
                already_scored = true;
            }
        }

        if is_elemental_res_mod(m).is_some()
            || is_chaos_res_mod(m).is_some()
            || is_attribute_mod(m).is_some()
        {
            already_scored = true;
        }

        if !already_scored && mod_priority >= 80 && extra_priority_bonus < 32 {
            let add = 16;
            score += add;
            extra_priority_bonus += add;
        }

        if matches!(m.tier, Some(1)) {
            t1_count += 1;
        } else if matches!(m.tier, Some(2)) {
            t2_count += 1;
        }
    }

    let total_ele = item
        .valuation
        .as_ref()
        .map(|v| v.smart_filters.total_elemental_res)
        .unwrap_or(sum_ele_res);
    let total_chaos = item
        .valuation
        .as_ref()
        .map(|v| v.smart_filters.total_chaos_res)
        .unwrap_or(sum_chaos_res);
    let total_attrs = item
        .valuation
        .as_ref()
        .map(|v| v.smart_filters.total_attributes)
        .unwrap_or(sum_attributes);

    if total_ele >= 85.0 {
        score += 26;
        reasons.push(format!("{total_ele:.0}% Total Ele Res"));
    } else if total_ele >= 60.0 {
        score += 14;
        reasons.push(format!("{total_ele:.0}% Ele Res"));
    }
    if total_chaos >= 20.0 {
        score += 18;
        reasons.push(format!("+{total_chaos:.0}% Chaos Res"));
    }
    if total_attrs >= 75.0 {
        score += 28;
        reasons.push(format!("+{total_attrs:.0} Total Attributes"));
    } else if total_attrs >= 45.0 {
        score += 16;
        reasons.push(format!("+{total_attrs:.0} Attributes"));
    }

    if t1_count >= 2 {
        score += 20;
        reasons.push(format!("{t1_count}× T1 mods"));
    } else if t1_count == 1 && t2_count >= 2 {
        score += 14;
    } else if t1_count == 0 && t2_count == 0 {
        if high_priority_mod_count >= 4 {
            score += 22;
            reasons.push("4+ High-Demand Rolls".to_string());
        } else if high_priority_mod_count == 3 {
            score += 14;
        }
    }

    if scarce_mod_count >= 2 {
        let bonus = match scarce_mod_count {
            2 => 6,
            3 => 10,
            _ => 14,
        };
        score += bonus;
        reasons.push(format!("{scarce_mod_count}× Scarce Affixes"));
    }

    (score.clamp(0, 100) as u8, reasons)
}

fn currency_name_to_exalted(name: &str, rates: &CurrencyRates) -> Option<f64> {
    rates.price_by_exact_name(name)
}

pub struct RawStashEntry {
    pub listing_id: String,
    pub stash_name: String,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub icon: Option<String>,
    pub stack_size: u32,
    pub listed_price_label: Option<String>,
    pub parsed_item: ParsedItem,
}

/// Evaluates an entire batch of fetched public stash items offline in <5ms (0 extra GGG queries).
#[allow(clippy::too_many_arguments)]
pub fn evaluate_stash_entries(
    account_name: String,
    league: String,
    total_indexed_in_account: u64,
    cached: bool,
    entries: Vec<RawStashEntry>,
    rates: &CurrencyRates,
    snapshot: &EconomySnapshot,
    rate_limit: RateLimitSnapshot,
) -> StashValuationResponse {
    let mut tab_set: BTreeSet<String> = BTreeSet::new();
    let mut valued_items: Vec<StashValuedItem> = Vec::with_capacity(entries.len());

    let mut total_estimated_exalted = 0.0;
    let mut instant_priced_count = 0usize;
    let mut action_needed_count = 0usize;
    let mut high_value_alerts_count = 0usize;

    for entry in entries {
        tab_set.insert(entry.stash_name.clone());
        let mut item = entry.parsed_item;
        let stack = entry.stack_size.max(1);

        // Refresh craft potential with live economy rates & snapshot (0 network calls).
        let live_craft = super::craft_advisor::analyze_craft_potential_with_economy(
            &item,
            Some(rates),
            Some(snapshot),
        );
        if let Some(ref mut val) = item.valuation {
            val.craft_potential = live_craft;
        }

        let mut est_unit: Option<f64> = None;
        let mut status = StashItemStatus::Unpriced;
        let mut potential_score: u8 = 20;
        let mut badge: Option<String> = None;
        let note;

        let endgame_score = score_endgame_item_offline(&item);
        if let Some((sc, st, bdg, nt)) = endgame_score {
            potential_score = sc;
            status = st;
            badge = bdg;
            note = nt;
        } else {
            match item.rarity {
                ItemRarity::Currency | ItemRarity::Gem => {
                    let lookup_key = if !item.base_type.is_empty() {
                        &item.base_type
                    } else {
                        &item.name
                    };
                    est_unit = snapshot
                        .lookup_price(lookup_key)
                        .or_else(|| currency_name_to_exalted(lookup_key, rates));
                    if let Some(u) = est_unit {
                        status = StashItemStatus::InstantPriced;
                        potential_score = if u * stack as f64 >= 20.0 { 85 } else { 50 };
                        note = if stack > 1 {
                            format!(
                                "{stack}× @ {} each (bulk economy snapshot)",
                                rates.format_exalted(u)
                            )
                        } else {
                            "Priced from economy snapshot".to_string()
                        };
                    } else {
                        note = "Not in bulk snapshot — click Price Check for live Trade2 price."
                            .to_string();
                    }
                }
                ItemRarity::Unique => {
                    let corr_jackpot = item
                        .valuation
                        .as_ref()
                        .and_then(|v| v.corruption_potential.as_ref())
                        .map(|c| !c.already_hit_jackpots.is_empty())
                        .unwrap_or(false);
                    let is_variant_unique = item
                        .valuation
                        .as_ref()
                        .map(|v| v.archetype == ItemArchetype::UniqueVariant)
                        .unwrap_or(false);

                    est_unit = snapshot.lookup_price(&item.name);

                    if corr_jackpot {
                        status = StashItemStatus::HighValueAlert;
                        potential_score = 96;
                        badge = Some("Corrupted Jackpot!".to_string());
                        note = item
                            .valuation
                            .as_ref()
                            .and_then(|v| v.corruption_potential.as_ref())
                            .map(|c| c.already_hit_jackpots.join(" · "))
                            .unwrap_or_else(|| "Vaal Jackpot detected — Price Check!".to_string());
                    } else if is_variant_unique {
                        est_unit = None;
                        status = StashItemStatus::HighValueAlert;
                        potential_score = 92;
                        badge = Some("Boss Variant Unique!".to_string());
                        note = "Value depends 100% on rolled variant mods — Auto-Price exact stats (never trust base floor).".to_string();
                    } else if let Some(u) = est_unit {
                        status = StashItemStatus::InstantPriced;
                        potential_score = if u >= 50.0 { 90 } else if u >= 10.0 { 70 } else { 40 };
                        if item.flags.corrupted {
                            badge = Some("Corrupted Unique".to_string());
                        }
                        note = "Clean Unique floor from economy snapshot".to_string();
                    } else {
                        status = StashItemStatus::NeedsTradeCheck;
                        potential_score = 55;
                        note = "Unique not in snapshot — click Price Check for live Trade2 price."
                            .to_string();
                    }
                }
                ItemRarity::Normal | ItemRarity::Magic => {
                    let craft_pot = item
                        .valuation
                        .as_ref()
                        .and_then(|v| v.craft_potential.as_ref())
                        .filter(|c| c.has_hidden_potential);

                    if let Some(cp) = craft_pot {
                        potential_score = cp.score.max(76);
                        badge = Some(cp.primary_badge.clone());
                        status = StashItemStatus::NeedsTradeCheck;
                        note = cp
                            .signals
                            .first()
                            .map(|s| s.headline.clone())
                            .unwrap_or_else(|| "High-potential Magic crafting starter.".to_string());
                    } else if let Some(bp) = item
                        .valuation
                        .as_ref()
                        .and_then(|v| v.base_potential.as_ref())
                    {
                        potential_score = bp.score;
                        badge = Some(bp.badge.clone());
                        if matches!(
                            bp.tier,
                            BaseAlertTier::ChaseChanceBase | BaseAlertTier::ExceptionalBase
                        ) {
                            status = StashItemStatus::HighValueAlert;
                            note = bp
                                .highlights
                                .first()
                                .cloned()
                                .unwrap_or_else(|| "High-value crafting/Chance base.".to_string());
                        } else if bp.tier == BaseAlertTier::EndgameCraftingBase {
                            status = StashItemStatus::NeedsTradeCheck;
                            note = bp
                                .highlights
                                .first()
                                .cloned()
                                .unwrap_or_else(|| "Endgame white crafting base.".to_string());
                        } else {
                            status = StashItemStatus::Unpriced;
                            note = bp
                                .highlights
                                .first()
                                .cloned()
                                .unwrap_or_else(|| "Standard base.".to_string());
                        }
                    } else if (item.modifiers.is_empty()
                        || is_non_gear_endgame_class(&item.item_class))
                        && est_unit.is_none()
                    {
                        if let Some(u) = snapshot
                            .lookup_price(&item.base_type)
                            .or_else(|| snapshot.lookup_price(&item.name))
                        {
                            est_unit = Some(u);
                            status = StashItemStatus::InstantPriced;
                            potential_score = if u * stack as f64 >= 20.0 { 85 } else { 55 };
                            note = "Priced from endgame bulk economy snapshot".to_string();
                        } else {
                            note = "Standard base — low craft value.".to_string();
                        }
                    } else {
                        note = "Standard base — low craft value.".to_string();
                    }
                }
                ItemRarity::Rare => {
                    let is_exceptional = item
                        .valuation
                        .as_ref()
                        .and_then(|v| v.base_potential.as_ref())
                        .map(|b| b.is_exceptional_sockets || b.is_exceptional_quality)
                        .unwrap_or(false);
                    let craft_pot = item
                        .valuation
                        .as_ref()
                        .and_then(|v| v.craft_potential.as_ref())
                        .filter(|c| c.has_hidden_potential);
                    let (rare_score, reasons) = score_rare_offline(&item);
                    let craft_score = craft_pot.map(|c| c.score).unwrap_or(0);
                    potential_score = if is_exceptional {
                        rare_score.max(90)
                    } else {
                        rare_score.max(craft_score)
                    };

                    if is_exceptional {
                        status = StashItemStatus::HighValueAlert;
                        badge = Some("Exceptional Rare".to_string());
                        note = if reasons.is_empty() {
                            "Drop-only Exceptional quality/sockets — Price Check!".to_string()
                        } else {
                            reasons.join(" · ")
                        };
                    } else if rare_score >= 88 {
                        status = StashItemStatus::HighValueAlert;
                        badge = Some(format!("Jackpot Rare ({rare_score}/100)"));
                        note = if reasons.is_empty() {
                            "Top-tier Rare detected — Price Check!".to_string()
                        } else {
                            reasons.join(" · ")
                        };
                    } else if let Some(cp) = craft_pot.filter(|c| c.score >= 80) {
                        status = StashItemStatus::HighValueAlert;
                        badge = Some(format!("Craft Potential! ({})", cp.primary_badge));
                        note = cp
                            .signals
                            .first()
                            .map(|s| s.headline.clone())
                            .unwrap_or_else(|| "Sleeper craftable Rare — check finished value!".to_string());
                    } else if rare_score >= 60 {
                        status = StashItemStatus::NeedsTradeCheck;
                        badge = Some(format!("Top Rare ({rare_score}/100)"));
                        note = if reasons.is_empty() {
                            "High-tier affixes detected — click Price Check.".to_string()
                        } else {
                            reasons.join(" · ")
                        };
                    } else if let Some(cp) = craft_pot.filter(|c| c.score >= 70) {
                        status = StashItemStatus::NeedsTradeCheck;
                        badge = Some(cp.primary_badge.clone());
                        note = cp
                            .signals
                            .first()
                            .map(|s| s.headline.clone())
                            .unwrap_or_else(|| "Craft potential detected — inspect before vendoring.".to_string());
                    } else {
                        status = StashItemStatus::Unpriced;
                        note = if reasons.is_empty() {
                            "Low offline affix score (likely low value).".to_string()
                        } else {
                            reasons.join(" · ")
                        };
                    }
                }
                _ => {
                    if (item.modifiers.is_empty()
                        || is_non_gear_endgame_class(&item.item_class))
                        && item
                            .valuation
                            .as_ref()
                            .and_then(|v| v.base_potential.as_ref())
                            .is_none()
                    {
                        if let Some(u) = snapshot
                            .lookup_price(&item.base_type)
                            .or_else(|| snapshot.lookup_price(&item.name))
                        {
                            est_unit = Some(u);
                            status = StashItemStatus::InstantPriced;
                            potential_score = if u * stack as f64 >= 20.0 { 85 } else { 55 };
                            note = "Priced from endgame bulk economy snapshot".to_string();
                        } else {
                            note = "Click Price Check to inspect.".to_string();
                        }
                    } else {
                        note = "Click Price Check to inspect.".to_string();
                    }
                }
            }
        }

        let est_total = est_unit.map(|u| ((u * stack as f64) * 100.0).round() / 100.0);
        let est_total_label = est_total.map(|t| rates.format_exalted(t));

        if let Some(t) = est_total {
            total_estimated_exalted += t;
        }
        match status {
            StashItemStatus::InstantPriced => instant_priced_count += 1,
            StashItemStatus::HighValueAlert => {
                high_value_alerts_count += 1;
                action_needed_count += 1;
            }
            StashItemStatus::NeedsTradeCheck => action_needed_count += 1,
            StashItemStatus::Unpriced => {}
        }

        valued_items.push(StashValuedItem {
            listing_id: entry.listing_id,
            stash_name: entry.stash_name,
            x: entry.x,
            y: entry.y,
            w: entry.w,
            h: entry.h,
            icon: entry.icon,
            stack_size: stack,
            listed_price_label: entry.listed_price_label,
            estimated_unit_exalted: est_unit,
            estimated_total_exalted: est_total,
            estimated_total_label: est_total_label,
            status,
            potential_score,
            badge,
            valuation_note: note,
            parsed_item: item,
        });
    }

    // Sort: HighValueAlert first, then highest estimated Exalted value, then highest offline potential score
    valued_items.sort_by(|a, b| {
        let rank = |s: &StashItemStatus| match s {
            StashItemStatus::HighValueAlert => 0,
            StashItemStatus::InstantPriced => 1,
            StashItemStatus::NeedsTradeCheck => 2,
            StashItemStatus::Unpriced => 3,
        };
        rank(&a.status)
            .cmp(&rank(&b.status))
            .then_with(|| {
                b.estimated_total_exalted
                    .unwrap_or(0.0)
                    .partial_cmp(&a.estimated_total_exalted.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| b.potential_score.cmp(&a.potential_score))
    });

    total_estimated_exalted = (total_estimated_exalted * 100.0).round() / 100.0;

    StashValuationResponse {
        account_name,
        league,
        total_indexed_in_account,
        scanned_count: valued_items.len(),
        available_tabs: tab_set.into_iter().collect(),
        total_estimated_exalted,
        total_estimated_label: rates.format_exalted(total_estimated_exalted),
        instant_priced_count,
        action_needed_count,
        high_value_alerts_count,
        cached,
        economy_snapshot_loaded: !snapshot.unit_prices_exalted.is_empty(),
        items: valued_items,
        rate_limit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ggg_client::stat_matcher::StatDictionary;
    use crate::parser::parse_poe2_item;

    #[test]
    fn evaluates_mixed_stash_with_currency_chance_base_and_top_rare() {
        let rates = CurrencyRates::default();
        let mut snap = EconomySnapshot::default();
        snap.unit_prices_exalted
            .insert("divine orb".to_string(), 100.0);

        let dict = StatDictionary::default();

        let mut white_stellar = parse_poe2_item(
            "Item Class: Amulets\nRarity: Normal\nStellar Amulet\n--------\nItem Level: 70",
        )
        .unwrap();
        crate::valuation::analyze_item(&mut white_stellar, &dict);

        let mut currency_div = parse_poe2_item(
            "Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------\nStack Size: 2/10",
        )
        .unwrap();
        crate::valuation::analyze_item(&mut currency_div, &dict);

        let entries = vec![
            RawStashEntry {
                listing_id: "1".to_string(),
                stash_name: "Dump".to_string(),
                x: 0,
                y: 0,
                w: 1,
                h: 1,
                icon: None,
                stack_size: 1,
                listed_price_label: Some("999 Divine".to_string()),
                parsed_item: white_stellar,
            },
            RawStashEntry {
                listing_id: "2".to_string(),
                stash_name: "Dump".to_string(),
                x: 1,
                y: 0,
                w: 1,
                h: 1,
                icon: None,
                stack_size: 2,
                listed_price_label: Some("999 Divine".to_string()),
                parsed_item: currency_div,
            },
        ];

        let res = evaluate_stash_entries(
            "Player#1234".to_string(),
            "Standard".to_string(),
            2,
            false,
            entries,
            &rates,
            &snap,
            crate::ggg_client::rate_limiter::DynamicRateLimiter::default().snapshot(),
        );

        assert_eq!(res.scanned_count, 2);
        assert_eq!(res.high_value_alerts_count, 1);
        assert_eq!(res.instant_priced_count, 1);
        assert_eq!(res.total_estimated_exalted, 200.0);
        assert_eq!(res.items[0].status, StashItemStatus::HighValueAlert);
        assert_eq!(res.items[1].estimated_total_exalted, Some(200.0));
    }

    #[test]
    fn scores_rare_jewels_by_synergy_and_rejects_dead_jewel() {
        let god_jewel = parse_poe2_item(
            "Item Class: Jewels\nRarity: Rare\nApocalypse Heart\nSapphire\n--------\nItem Level: 80\n--------\n15% increased Maximum Energy Shield\n22% increased Critical Damage Bonus\n10% increased Cast Speed\n12% increased Lightning Damage",
        )
        .unwrap();
        let (s4, r4) = score_rare_offline(&god_jewel);
        assert!(s4 >= 92, "expected >= 92 for 4-mod jewel, got {s4} ({r4:?})");
        assert!(r4.iter().any(|r| r.contains("4× Synergistic Jewel Mods")));

        let three_mod_jewel = parse_poe2_item(
            "Item Class: Jewels\nRarity: Rare\nVortex Shard\nEmerald\n--------\nItem Level: 79\n--------\n12% increased Attack Speed\n18% increased Critical Hit Chance\n10% increased Damage",
        )
        .unwrap();
        let (s3, r3) = score_rare_offline(&three_mod_jewel);
        assert!(s3 >= 75, "expected >= 75 for 3-mod jewel, got {s3} ({r3:?})");

        let dead_jewel = parse_poe2_item(
            "Item Class: Jewels\nRarity: Rare\nDull Pebble\nRuby\n--------\nItem Level: 60\n--------\n10% increased Charm Effect Duration\n5% increased Light Radius",
        )
        .unwrap();
        let (sd, _) = score_rare_offline(&dead_jewel);
        assert!(sd < 45, "expected < 45 for dead jewel, got {sd}");
    }

    #[test]
    fn scores_caster_wand_without_attack_dps() {
        let wand = parse_poe2_item(
            "Item Class: Wands\nRarity: Rare\nStorm Branch\nAttuned Wand\n--------\nItem Level: 81\n--------\n+3 to Level of all Lightning Spell Skills\n92% increased Spell Damage\n22% increased Cast Speed",
        )
        .unwrap();
        let (score, reasons) = score_rare_offline(&wand);
        assert!(score >= 75, "expected >= 75 for caster wand, got {score} ({reasons:?})");
    }

    #[test]
    fn scores_plain_ctrl_c_rare_ring_without_tier_tags() {
        let ring = parse_poe2_item(
            "Item Class: Rings\nRarity: Rare\nDoom Band\nRuby Ring\n--------\nItem Level: 80\n--------\n+28% to Fire Resistance (implicit)\n--------\n+102 to maximum Life\n+28 to all Attributes\nAdds 18 to 32 Lightning Damage to Attacks\n+38% to Cold Resistance",
        )
        .unwrap();
        let (score, reasons) = score_rare_offline(&ring);
        assert!(score >= 60, "expected >= 60 for strong plain Ctrl+C ring, got {score} ({reasons:?})");
    }

    #[test]
    fn variant_unique_never_gets_instant_floor_in_stash_evaluator() {
        let rates = CurrencyRates::default();
        let mut snap = EconomySnapshot::default();
        snap.unit_prices_exalted
            .insert("against the darkness".to_string(), 2.0);
        let dict = StatDictionary::default();

        let mut atd = parse_poe2_item(
            "Item Class: Jewels\nRarity: Unique\nAgainst the Darkness\nTime-Lost Diamond\n--------\nItem Level: 82\n--------\nSmall Passive Skills in Radius also grant 4% increased Spirit",
        )
        .unwrap();
        crate::valuation::analyze_item(&mut atd, &dict);

        let entries = vec![RawStashEntry {
            listing_id: "atd_1".to_string(),
            stash_name: "Uniques".to_string(),
            x: 0,
            y: 0,
            w: 1,
            h: 1,
            icon: None,
            stack_size: 1,
            listed_price_label: None,
            parsed_item: atd,
        }];

        let res = evaluate_stash_entries(
            "Player#1234".to_string(),
            "Standard".to_string(),
            1,
            false,
            entries,
            &rates,
            &snap,
            crate::ggg_client::rate_limiter::DynamicRateLimiter::default().snapshot(),
        );

        assert_eq!(res.scanned_count, 1);
        assert_eq!(res.instant_priced_count, 0);
        assert_eq!(res.high_value_alerts_count, 1);
        assert_eq!(res.items[0].status, StashItemStatus::HighValueAlert);
        assert_eq!(res.items[0].estimated_total_exalted, None);
    }
}
