use serde::{Deserialize, Serialize};

use crate::parser::{ItemRarity, ModifierKind, ParsedItem, ParsedModifier};

use super::base_advisor::standard_max_sockets;
use super::currency_rates::CurrencyRates;
use super::stash_valuator::EconomySnapshot;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CraftSignalKind {
    FinishBeforeSelling,
    FracturedCoreBase,
    OpenSlotSynergy,
    SinistralOmenTarget, // Strong Suffixes, clean/reroll Prefixes
    DextralOmenTarget,   // Strong Prefixes, clean/reroll Suffixes
    GreaterEssenceMagic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinishedStatProjection {
    pub current_total_dps: Option<f64>,
    pub finished_total_dps: Option<f64>,
    pub finished_physical_dps: Option<f64>,
    pub current_ar: Option<u32>,
    pub finished_ar: Option<u32>,
    pub current_ev: Option<u32>,
    pub finished_ev: Option<u32>,
    pub current_es: Option<u32>,
    pub finished_es: Option<u32>,
    pub gain_pct: f64,
    pub target_sockets: usize,
    pub estimated_polish_cost_note: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum CraftActionTier {
    #[default]
    DoItYourselfCheap,
    SellAsCraftingBase,
    HighBudgetOmenCraft,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftSignal {
    pub kind: CraftSignalKind,
    pub action_tier: CraftActionTier,
    pub cost_note: String,
    pub badge: String,
    pub headline: String,
    pub detail: String,
    /// Optional 1-click search preset unlocked by this signal:
    /// "finished_stats" | "fractured_only" | "prefixes_only" | "suffixes_only"
    pub preset_action: Option<String>,
    #[serde(default)]
    pub estimated_cost_exalted: Option<f64>,
    #[serde(default)]
    pub estimated_cost_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftPotentialReport {
    pub has_hidden_potential: bool,
    pub score: u8,
    pub primary_badge: String,
    pub signals: Vec<CraftSignal>,
    pub finished_projection: Option<FinishedStatProjection>,
}

fn is_exact_breakpoint_mod(m: &ParsedModifier) -> bool {
    let norm = m.normalized_text.to_ascii_lowercase();
    if norm.contains("charm slot") {
        return m.primary_value.unwrap_or(0.0) >= 2.0;
    }
    norm.contains("to level of all")
        || norm.contains("to level of ")
        || norm.contains("additional arrow")
        || norm.contains("additional projectile")
        || norm.contains("increased movement speed")
}

fn is_strong_affix(m: &ParsedModifier) -> bool {
    if super::archetypes::is_dead_or_filler_mod(&m.normalized_text) {
        return false;
    }
    if is_exact_breakpoint_mod(m) || m.is_over_rolled {
        return true;
    }
    if matches!(m.tier, Some(1 | 2)) {
        return true;
    }
    if let Some(pct) = m.roll_percentile {
        if pct >= 0.85 && m.tier.map(|t| t <= 3).unwrap_or(true) {
            return true;
        }
    }
    false
}

fn is_weak_affix(m: &ParsedModifier) -> bool {
    matches!(m.tier, Some(t) if t >= 5)
}

fn is_body_armour(item_class: &str) -> bool {
    item_class.to_ascii_lowercase().contains("body armour")
}

fn is_armour_defence_slot(item_class: &str) -> bool {
    let cls = item_class.to_ascii_lowercase();
    cls.contains("body armour")
        || cls.contains("helmet")
        || cls.contains("glove")
        || cls.contains("boot")
        || cls.contains("shield")
        || cls.contains("buckler")
        || cls.contains("foci")
        || cls.contains("focus")
}

fn is_martial_weapon(item_class: &str) -> bool {
    let cls = item_class.trim().to_ascii_lowercase();
    if cls == "wands" || cls == "staves" || cls == "sceptres" {
        return false;
    }
    cls.contains("bow")
        || cls.contains("sword")
        || cls.contains("axe")
        || cls.contains("mace")
        || cls.contains("quartersta")
        || cls.contains("warsta")
        || cls.contains("spear")
        || cls.contains("flail")
        || cls.contains("claw")
        || cls.contains("dagger")
}

/// Sums local `% increased Physical Damage` on a weapon, separating non-rune affixes and rune mods.
fn sum_local_phys_inc(item: &ParsedItem) -> (f64, f64) {
    let mut affix_inc = 0.0;
    let mut rune_inc = 0.0;
    for m in &item.modifiers {
        let norm = m.normalized_text.to_ascii_lowercase();
        if norm.contains("#% increased physical damage") {
            let val = m.primary_value.unwrap_or(0.0);
            if m.kind == ModifierKind::Rune {
                rune_inc += val;
            } else {
                affix_inc += val;
            }
        }
    }
    (affix_inc, rune_inc)
}

/// Sums local `% increased <Defence>` on an armour/off-hand item, separating non-rune affixes and rune mods.
fn sum_local_defence_inc(item: &ParsedItem, keyword: &str) -> (f64, f64) {
    let mut affix_inc = 0.0;
    let mut rune_inc = 0.0;
    for m in &item.modifiers {
        let norm = m.normalized_text.to_ascii_lowercase();
        if norm.contains("increased")
            && norm.contains(keyword)
            && !norm.contains("recharge rate")
            && !norm.contains("armour break")
            && !norm.contains("if you have been hit")
            && !norm.contains("from equipped shield")
            && !norm.contains("faster start")
        {
            let val = m.primary_value.unwrap_or(0.0);
            if m.kind == ModifierKind::Rune {
                rune_inc += val;
            } else {
                affix_inc += val;
            }
        }
    }
    (affix_inc, rune_inc)
}

/// Exact PoE 2 formula:
/// - Quality (+20%) is a SEPARATE MULTIPLIER on base stats.
/// - Iron Runes (+20% local per socket) are ADDITIVE with local % increased affixes.
fn project_poe2_stat(
    current: f64,
    current_quality: f64,
    affix_inc: f64,
    rune_inc: f64,
    target_sockets: usize,
) -> f64 {
    let q_target = current_quality.max(20.0);
    let q_mult = (1.0 + q_target / 100.0) / (1.0 + current_quality / 100.0);
    let target_rune_inc = (target_sockets as f64) * 20.0;
    let cur_inc_pool = 1.0 + (affix_inc + rune_inc) / 100.0;
    let target_inc_pool = 1.0 + (affix_inc + target_rune_inc.max(rune_inc)) / 100.0;
    let inc_mult = if cur_inc_pool > 0.0 {
        target_inc_pool / cur_inc_pool
    } else {
        1.0
    };
    current * q_mult * inc_mult
}

/// Computes finished (+20% Quality + full standard Iron Runes) projections for uncorrupted gear.
pub fn compute_finished_projection(item: &ParsedItem) -> Option<FinishedStatProjection> {
    if item.flags.corrupted
        || item.flags.mirrored
        || matches!(item.rarity, ItemRarity::Unique | ItemRarity::Currency | ItemRarity::Gem | ItemRarity::Quest)
    {
        return None;
    }

    let std_max = standard_max_sockets(&item.item_class, &item.name, &item.base_type);
    let target_sockets = item.sockets_count.max(std_max);
    let current_q = item.quality.unwrap_or(0).max(0) as f64;

    if is_martial_weapon(&item.item_class) {
        let current_total = item.weapon.total_dps?;
        let current_pdps = item.weapon.physical_dps.unwrap_or(0.0);
        if current_pdps <= 0.0 {
            return None;
        }
        let (affix_inc, rune_inc) = sum_local_phys_inc(item);
        let projected_pdps = project_poe2_stat(current_pdps, current_q, affix_inc, rune_inc, target_sockets);
        let non_phys = (current_total - current_pdps).max(0.0);
        let projected_total = projected_pdps + non_phys;
        let gain_pct = if current_total > 0.0 {
            ((projected_total - current_total) / current_total) * 100.0
        } else {
            0.0
        };

        if gain_pct < 5.0 {
            return None;
        }

        let mut cost_parts = Vec::new();
        if current_q < 20.0 {
            cost_parts.push(format!("Whetstones to +20% Q (from +{current_q:.0}%)"));
        }
        if item.sockets_count < target_sockets {
            cost_parts.push(format!(
                "Artificer's Orb ({} → {} sockets)",
                item.sockets_count, target_sockets
            ));
        }
        if rune_inc < (target_sockets as f64) * 20.0 {
            cost_parts.push(format!("{target_sockets}× Iron Rune"));
        }

        return Some(FinishedStatProjection {
            current_total_dps: Some((current_total * 10.0).round() / 10.0),
            finished_total_dps: Some((projected_total * 10.0).round() / 10.0),
            finished_physical_dps: Some((projected_pdps * 10.0).round() / 10.0),
            current_ar: None,
            finished_ar: None,
            current_ev: None,
            finished_ev: None,
            current_es: None,
            finished_es: None,
            gain_pct: (gain_pct * 10.0).round() / 10.0,
            target_sockets,
            estimated_polish_cost_note: cost_parts.join(" + "),
        });
    }

    if is_armour_defence_slot(&item.item_class) {
        let mut cur_ar = item.defences.armour;
        let mut fin_ar = None;
        let mut cur_ev = item.defences.evasion;
        let mut fin_ev = None;
        let mut cur_es = item.defences.energy_shield;
        let mut fin_es = None;
        let mut max_gain_pct = 0.0f64;
        let mut max_rune_inc = 0.0f64;

        if let Some(ar) = cur_ar.filter(|&v| v > 0) {
            let (affix_inc, rune_inc) = sum_local_defence_inc(item, "armour");
            max_rune_inc = max_rune_inc.max(rune_inc);
            let p = project_poe2_stat(ar as f64, current_q, affix_inc, rune_inc, target_sockets);
            let g = (p - ar as f64) / (ar as f64) * 100.0;
            max_gain_pct = max_gain_pct.max(g);
            fin_ar = Some(p.round() as u32);
        } else {
            cur_ar = None;
        }
        if let Some(ev) = cur_ev.filter(|&v| v > 0) {
            let (affix_inc, rune_inc) = sum_local_defence_inc(item, "evasion");
            max_rune_inc = max_rune_inc.max(rune_inc);
            let p = project_poe2_stat(ev as f64, current_q, affix_inc, rune_inc, target_sockets);
            let g = (p - ev as f64) / (ev as f64) * 100.0;
            max_gain_pct = max_gain_pct.max(g);
            fin_ev = Some(p.round() as u32);
        } else {
            cur_ev = None;
        }
        if let Some(es) = cur_es.filter(|&v| v > 0) {
            let (affix_inc, rune_inc) = sum_local_defence_inc(item, "energy shield");
            max_rune_inc = max_rune_inc.max(rune_inc);
            let p = project_poe2_stat(es as f64, current_q, affix_inc, rune_inc, target_sockets);
            let g = (p - es as f64) / (es as f64) * 100.0;
            max_gain_pct = max_gain_pct.max(g);
            fin_es = Some(p.round() as u32);
        } else {
            cur_es = None;
        }

        if max_gain_pct < 5.0 || (fin_ar.is_none() && fin_ev.is_none() && fin_es.is_none()) {
            return None;
        }

        let mut cost_parts = Vec::new();
        if current_q < 20.0 {
            cost_parts.push(format!("Armourer's Scraps to +20% Q (from +{current_q:.0}%)"));
        }
        if item.sockets_count < target_sockets {
            cost_parts.push(format!(
                "Artificer's Orb ({} → {} sockets)",
                item.sockets_count, target_sockets
            ));
        }
        if max_rune_inc < (target_sockets as f64) * 20.0 {
            cost_parts.push(format!("{target_sockets}× Iron Rune"));
        }

        return Some(FinishedStatProjection {
            current_total_dps: None,
            finished_total_dps: None,
            finished_physical_dps: None,
            current_ar: cur_ar,
            finished_ar: fin_ar,
            current_ev: cur_ev,
            finished_ev: fin_ev,
            current_es: cur_es,
            finished_es: fin_es,
            gain_pct: (max_gain_pct * 10.0).round() / 10.0,
            target_sockets,
            estimated_polish_cost_note: cost_parts.join(" + "),
        });
    }

    None
}

fn suggest_greater_essence_candidates(item: &ParsedItem) -> (&'static str, &'static [&'static str]) {
    let cls = item.item_class.to_ascii_lowercase();
    if cls.contains("boot") {
        (
            "Greater Essence of Speed / Electricity / Resistance",
            &["Greater Essence of Speed", "Greater Essence of Electricity"],
        )
    } else if cls.contains("wand") || cls.contains("staff") || cls.contains("sceptre") {
        (
            "Greater Essence of Sorcery / Electricity / Cold / Fire",
            &["Greater Essence of Sorcery", "Greater Essence of Electricity"],
        )
    } else if cls.contains("body armour")
        || cls.contains("helmet")
        || cls.contains("shield")
        || cls.contains("focus")
        || cls.contains("foci")
    {
        (
            "Greater Essence of Enhancement / the Body / the Mind",
            &[
                "Greater Essence of Enhancement",
                "Greater Essence of the Body",
                "Greater Essence of the Mind",
            ],
        )
    } else if is_martial_weapon(&item.item_class) {
        (
            "Greater Essence of Torment / Electricity / Flames",
            &["Greater Essence of Torment", "Greater Essence of Electricity"],
        )
    } else {
        (
            "Greater Essence matching your target build stat",
            &[
                "Greater Essence of the Mind",
                "Greater Essence of the Body",
                "Greater Essence of Electricity",
            ],
        )
    }
}

fn lookup_live_currency_cost(
    name: &str,
    rates: Option<&CurrencyRates>,
    snapshot: Option<&EconomySnapshot>,
    fallback_ex: f64,
) -> (f64, bool) {
    if let Some(p) = snapshot
        .and_then(|s| s.lookup_price(name))
        .filter(|v| v.is_finite() && *v > 0.0)
    {
        return (p, true);
    }
    if let Some(r) = rates {
        let matched = match name.trim().to_ascii_lowercase().as_str() {
            "exalted orb" => Some(1.0),
            "divine orb" => Some(r.divine_to_exalted),
            "chaos orb" => Some(r.chaos_to_exalted),
            "orb of annulment" => Some(r.annul_to_exalted),
            "artificer's orb" => Some(r.artificer_to_exalted),
            "gemcutter's prism" => Some(r.gcp_to_exalted),
            "regal orb" => Some(r.regal_to_exalted),
            "orb of alchemy" => Some(r.alchemy_to_exalted),
            "vaal orb" => Some(r.vaal_to_exalted),
            "orb of chance" => Some(r.chance_to_exalted),
            _ => None,
        };
        if let Some(p) = matched.filter(|v| v.is_finite() && *v > 0.0) {
            return (p, false);
        }
    }
    (fallback_ex, false)
}

fn lookup_min_live_snapshot_price(
    candidates: &[&str],
    snapshot: Option<&EconomySnapshot>,
) -> Option<(&'static str, f64)> {
    let snap = snapshot?;
    let mut best: Option<(&'static str, f64)> = None;
    for &name in candidates {
        // Note: candidates slice holds &'static str only when called with literals;
        // find price cleanly.
        if let Some(p) = snap.lookup_price(name).filter(|v| v.is_finite() && *v > 0.0) {
            let static_key: &'static str = match name {
                "Greater Essence of Speed" => "Greater Essence of Speed",
                "Greater Essence of Electricity" => "Greater Essence of Electricity",
                "Greater Essence of Sorcery" => "Greater Essence of Sorcery",
                "Greater Essence of Enhancement" => "Greater Essence of Enhancement",
                "Greater Essence of the Body" => "Greater Essence of the Body",
                "Greater Essence of Torment" => "Greater Essence of Torment",
                "Greater Essence of the Mind" => "Greater Essence of the Mind",
                "Omen of Sinistral Erasure" => "Omen of Sinistral Erasure",
                "Omen of Sinistral Annulment" => "Omen of Sinistral Annulment",
                "Omen of Dextral Erasure" => "Omen of Dextral Erasure",
                "Omen of Dextral Annulment" => "Omen of Dextral Annulment",
                _ => "Currency",
            };
            if best.map(|(_, bp)| p < bp).unwrap_or(true) {
                best = Some((static_key, p));
            }
        }
    }
    best
}

fn round_ex(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

/// Evaluates all 5 hidden craft & value-unlock signals on a PoE 2 item (100% offline, 0 network calls).
pub fn analyze_craft_potential(item: &ParsedItem) -> Option<CraftPotentialReport> {
    analyze_craft_potential_with_economy(item, None, None)
}

/// Evaluates all 5 hidden craft & value-unlock signals using optional cached live economy rates & snapshot
/// (100% offline, 0 network calls).
pub fn analyze_craft_potential_with_economy(
    item: &ParsedItem,
    rates: Option<&CurrencyRates>,
    snapshot: Option<&EconomySnapshot>,
) -> Option<CraftPotentialReport> {
    if matches!(
        item.rarity,
        ItemRarity::Unique | ItemRarity::Currency | ItemRarity::Gem | ItemRarity::Quest | ItemRarity::Normal
    ) || super::archetypes::is_non_gear_endgame_class(&item.item_class)
    {
        return None;
    }

    let default_rates = CurrencyRates::default();
    let fmt_rates = rates.unwrap_or(&default_rates);

    let mut signals: Vec<CraftSignal> = Vec::new();
    let mut score: u8 = 0;

    // 1. "Finish Before Selling" (+20% Quality + Iron Runes projection)
    let mut finished_projection = compute_finished_projection(item);
    if let Some(ref mut proj) = finished_projection {
        let is_body = is_body_armour(&item.item_class);
        let meets_endgame_threshold = if let Some(dps) = proj.finished_total_dps {
            dps >= 280.0
        } else {
            proj.finished_es.map(|v| if is_body { v >= 460 } else { v >= 200 }).unwrap_or(false)
                || proj.finished_ev.map(|v| if is_body { v >= 900 } else { v >= 420 }).unwrap_or(false)
                || proj.finished_ar.map(|v| if is_body { v >= 900 } else { v >= 420 }).unwrap_or(false)
        };

        if proj.gain_pct >= 18.0 && meets_endgame_threshold {
            score = score.max(82);
            let missing_sockets = proj.target_sockets.saturating_sub(item.sockets_count);
            let (artificer_price, art_live) =
                lookup_live_currency_cost("Artificer's Orb", rates, snapshot, 0.5);
            let (rune_price, rune_live) =
                lookup_live_currency_cost("Iron Rune", rates, snapshot, 0.5);

            let current_rune_inc = if is_martial_weapon(&item.item_class) {
                sum_local_phys_inc(item).1
            } else {
                let (_, r_ar) = sum_local_defence_inc(item, "armour");
                let (_, r_ev) = sum_local_defence_inc(item, "evasion");
                let (_, r_es) = sum_local_defence_inc(item, "energy shield");
                r_ar.max(r_ev).max(r_es)
            };
            let target_rune_inc = (proj.target_sockets as f64) * 20.0;
            let missing_runes = if current_rune_inc < target_rune_inc {
                ((target_rune_inc - current_rune_inc) / 20.0).ceil() as usize
            } else {
                0
            }
            .min(proj.target_sockets);

            let quality_cost = if item.quality.unwrap_or(0) < 20 { 0.2 } else { 0.0 };
            let total_cost = round_ex(
                (missing_sockets as f64 * artificer_price)
                    + (missing_runes as f64 * rune_price)
                    + quality_cost,
            )
            .max(0.2);
            let cost_label = fmt_rates.format_exalted(total_cost);
            let live_tag = if art_live || rune_live { " live" } else { "" };

            if !proj.estimated_polish_cost_note.is_empty() {
                proj.estimated_polish_cost_note = format!(
                    "{} (~{cost_label}{live_tag})",
                    proj.estimated_polish_cost_note
                );
            }

            let headline = if let (Some(c), Some(f)) = (proj.current_total_dps, proj.finished_total_dps) {
                format!("DPS: {c:.0} → {f:.0} (+{:.0}%)", proj.gain_pct)
            } else if let (Some(c), Some(f)) = (proj.current_es, proj.finished_es) {
                format!("Energy Shield: {c} → {f} (+{:.0}%)", proj.gain_pct)
            } else if let (Some(c), Some(f)) = (proj.current_ev, proj.finished_ev) {
                format!("Evasion: {c} → {f} (+{:.0}%)", proj.gain_pct)
            } else if let (Some(c), Some(f)) = (proj.current_ar, proj.finished_ar) {
                format!("Armour: {c} → {f} (+{:.0}%)", proj.gain_pct)
            } else {
                format!("+{:.0}% stat jump with finish polish", proj.gain_pct)
            };

            signals.push(CraftSignal {
                kind: CraftSignalKind::FinishBeforeSelling,
                action_tier: CraftActionTier::DoItYourselfCheap,
                cost_note: format!(
                    "Cheap polish (~{cost_label}{live_tag}: Scraps/Whetstones + Artificer + Iron Runes) — finish before listing."
                ),
                badge: "Finish Before Selling".to_string(),
                headline,
                detail: format!(
                    "Uncorrupted item jumps into a higher buyer filter bracket with {}. Check finished price before listing cheap!",
                    proj.estimated_polish_cost_note
                ),
                preset_action: Some("finished_stats".to_string()),
                estimated_cost_exalted: Some(total_cost),
                estimated_cost_label: Some(cost_label),
            });
        }
    }

    // 2. Fractured T1/T2 or Breakpoint Base Protection
    let strong_fractured: Vec<&ParsedModifier> = item
        .modifiers
        .iter()
        .filter(|m| m.is_fractured && is_strong_affix(m))
        .collect();
    if !strong_fractured.is_empty() && !item.flags.corrupted && !item.flags.mirrored {
        score = score.max(90);
        let first = strong_fractured[0];
        let tier_tag = first
            .tier
            .map(|t| format!("T{t} "))
            .unwrap_or_default();
        signals.push(CraftSignal {
            kind: CraftSignalKind::FracturedCoreBase,
            action_tier: CraftActionTier::SellAsCraftingBase,
            cost_note: "List directly as a Fractured crafting base (price isolated fractured stat).".to_string(),
            badge: "Fractured Core Base".to_string(),
            headline: format!("Locked {tier_tag}{}", first.text),
            detail: "Chaos Orbs cannot remove a Fractured mod. Even with weak surrounding affixes, this sells as a high-value crafting base — isolate the fractured stat before pricing.".to_string(),
            preset_action: Some("fractured_only".to_string()),
            estimated_cost_exalted: None,
            estimated_cost_label: None,
        });
    }

    // 3. Greater Essence Magic Starter (clean high-iLvl Magic with T1/T2/Breakpoint)
    if item.rarity == ItemRarity::Magic && !item.flags.corrupted && !item.flags.mirrored {
        let ilvl_ok = item.item_level.unwrap_or(0) >= 78;
        let has_strong = item.modifiers.iter().any(|m| m.kind != ModifierKind::Implicit && is_strong_affix(m));
        if ilvl_ok && has_strong {
            score = score.max(76);
            let strong_mod = item
                .modifiers
                .iter()
                .find(|m| m.kind != ModifierKind::Implicit && is_strong_affix(m))
                .map(|m| m.text.as_str())
                .unwrap_or("Top-tier affix");
            let (essence_desc, candidates) = suggest_greater_essence_candidates(item);
            let (essence_cost, is_live) = match lookup_min_live_snapshot_price(candidates, snapshot) {
                Some((_, p)) => (round_ex(p), true),
                None => (5.0, false),
            };
            let fmt_cost = fmt_rates.format_exalted(essence_cost);
            let (action_tier, cost_note) = if essence_cost > 25.0 {
                (
                    CraftActionTier::SellAsCraftingBase,
                    format!(
                        "Recommended Greater Essence costs ~{fmt_cost}{} — sell clean Magic base directly unless crafting high-end gear.",
                        if is_live { " live" } else { "" }
                    ),
                )
            } else {
                (
                    CraftActionTier::DoItYourselfCheap,
                    format!(
                        "Deterministic 3rd mod (~{fmt_cost}{} for 1 Greater Essence).",
                        if is_live { " live" } else { "" }
                    ),
                )
            };

            signals.push(CraftSignal {
                kind: CraftSignalKind::GreaterEssenceMagic,
                action_tier,
                cost_note,
                badge: "Greater Essence Starter".to_string(),
                headline: format!("iLvl {} Magic Base · {}", item.item_level.unwrap_or(0), strong_mod),
                detail: format!(
                    "Uncorrupted high-iLvl Magic item with a core affix. Upgrade with {essence_desc} to guarantee a strong 3rd mod."
                ),
                preset_action: None,
                estimated_cost_exalted: Some(essence_cost),
                estimated_cost_label: Some(fmt_cost),
            });
        }
    }

    // 4 & 5. Rare-only Open-Slot Synergy & Sinistral/Dextral Omen Split
    if item.rarity == ItemRarity::Rare && !item.flags.corrupted && !item.flags.mirrored {
        let open_p = item.open_prefixes.unwrap_or(0);
        let open_s = item.open_suffixes.unwrap_or(0);
        let total_open = open_p + open_s;

        let prefixes: Vec<&ParsedModifier> = item
            .modifiers
            .iter()
            .filter(|m| m.kind == ModifierKind::Prefix)
            .collect();
        let suffixes: Vec<&ParsedModifier> = item
            .modifiers
            .iter()
            .filter(|m| m.kind == ModifierKind::Suffix)
            .collect();

        let strong_p = prefixes.iter().filter(|m| is_strong_affix(m)).count();
        let strong_s = suffixes.iter().filter(|m| is_strong_affix(m)).count();
        let weak_p = prefixes.iter().filter(|m| is_weak_affix(m)).count();
        let weak_s = suffixes.iter().filter(|m| is_weak_affix(m)).count();

        // Missing complementary flat / % prefix synergy
        let has_flat_es = prefixes.iter().any(|m| {
            let n = m.normalized_text.to_ascii_lowercase();
            n.contains("to maximum energy shield") && is_strong_affix(m)
        });
        let has_inc_es = prefixes.iter().any(|m| {
            let n = m.normalized_text.to_ascii_lowercase();
            n.contains("increased energy shield")
        });
        let has_flat_phys = prefixes.iter().any(|m| {
            let n = m.normalized_text.to_ascii_lowercase();
            n.contains("adds # to # physical damage") && is_strong_affix(m)
        });
        let has_inc_phys = prefixes.iter().any(|m| {
            let n = m.normalized_text.to_ascii_lowercase();
            n.contains("increased physical damage")
        });

        let missing_synergy = if open_p > 0 && has_flat_es && !has_inc_es {
            Some("Has strong Flat ES + open Prefix (missing % increased ES)")
        } else if open_p > 0 && has_inc_es && !has_flat_es && prefixes.iter().any(|m| m.normalized_text.to_ascii_lowercase().contains("increased energy shield") && is_strong_affix(m)) {
            Some("Has strong % ES + open Prefix (missing Flat maximum ES)")
        } else if open_p > 0 && has_flat_phys && !has_inc_phys {
            Some("Has strong Flat Phys + open Prefix (missing % increased Physical Damage)")
        } else if open_p > 0 && has_inc_phys && !has_flat_phys && prefixes.iter().any(|m| m.normalized_text.to_ascii_lowercase().contains("increased physical damage") && is_strong_affix(m)) {
            Some("Has strong % Phys + open Prefix (missing Flat Physical Damage)")
        } else {
            None
        };

        if let Some(syn_text) = missing_synergy {
            score = score.max(78);
            signals.push(CraftSignal {
                kind: CraftSignalKind::OpenSlotSynergy,
                action_tier: CraftActionTier::SellAsCraftingBase,
                cost_note: "High crafter demand as a clean open-slot base (or low-cost 1.0 Exalted slam).".to_string(),
                badge: "Open-Slot Synergy".to_string(),
                headline: syn_text.to_string(),
                detail: "Unfinished base with an open Prefix for a huge multiplier jump via Exalted Orb / Omen crafting.".to_string(),
                preset_action: None,
                estimated_cost_exalted: Some(1.0),
                estimated_cost_label: Some("1.0 Exalted".to_string()),
            });
        } else if total_open >= 2 && (strong_p + strong_s) >= 2 && item.item_level.unwrap_or(0) >= 75 {
            score = score.max(72);
            signals.push(CraftSignal {
                kind: CraftSignalKind::OpenSlotSynergy,
                action_tier: CraftActionTier::SellAsCraftingBase,
                cost_note: "High crafter demand as a clean open-slot base (or low-cost 1.0 Exalted slam).".to_string(),
                badge: format!("{total_open} Open Slots · {} Strong Affixes", strong_p + strong_s),
                headline: format!("Clean unfinished Rare ({open_p}P / {open_s}S open)"),
                detail: "Not bricked with 6/6 filler mods — buyers pay a premium for clean crafting space on T1/T2 rolls.".to_string(),
                preset_action: None,
                estimated_cost_exalted: Some(1.0),
                estimated_cost_label: Some("1.0 Exalted".to_string()),
            });
        }

        let omen_ilvl_ok = item.item_level.map(|lvl| lvl >= 78).unwrap_or(true);
        let strong_s_has_anchor = suffixes
            .iter()
            .any(|m| is_strong_affix(m) && (matches!(m.tier, Some(1)) || is_exact_breakpoint_mod(m)));
        let strong_p_has_anchor = prefixes
            .iter()
            .any(|m| is_strong_affix(m) && (matches!(m.tier, Some(1)) || is_exact_breakpoint_mod(m)));

        // Sinistral Omen (3 strong Suffixes, or 2 with a T1/breakpoint anchor, 0 weak Suffixes, >=2 weak Prefixes)
        if omen_ilvl_ok
            && weak_s == 0
            && weak_p >= 2
            && (strong_s >= 3 || (strong_s >= 2 && strong_s_has_anchor))
        {
            score = score.max(80);
            let (omen_cost, orb_name) = match lookup_min_live_snapshot_price(
                &["Omen of Sinistral Erasure", "Omen of Sinistral Annulment"],
                snapshot,
            ) {
                Some(("Omen of Sinistral Annulment", p)) => (p, "Orb of Annulment"),
                Some((_, p)) => (p, "Chaos Orb"),
                None => (120.0, "Chaos Orb"),
            };
            let (orb_cost, _) = lookup_live_currency_cost(orb_name, rates, snapshot, 2.0);
            let total_omen_cost = round_ex(omen_cost + orb_cost);
            let fmt_cost = fmt_rates.format_exalted(total_omen_cost);

            signals.push(CraftSignal {
                kind: CraftSignalKind::SinistralOmenTarget,
                action_tier: CraftActionTier::HighBudgetOmenCraft,
                cost_note: format!("High Omen cost (~{fmt_cost}) — list as a crafting base unless crafting high-end gear."),
                badge: "Sinistral Omen Split".to_string(),
                headline: format!("{strong_s} Strong Suffixes · {weak_p} Weak Prefixes"),
                detail: "Prime Ritual Omen candidate: use Sinistral Erasure / Annulment to target ONLY the weak Prefixes while preserving the finished Suffix half.".to_string(),
                preset_action: Some("suffixes_only".to_string()),
                estimated_cost_exalted: Some(total_omen_cost),
                estimated_cost_label: Some(fmt_cost),
            });
        }

        // Dextral Omen (3 strong Prefixes, or 2 with a T1/breakpoint anchor, 0 weak Prefixes, >=2 weak Suffixes)
        if omen_ilvl_ok
            && weak_p == 0
            && weak_s >= 2
            && (strong_p >= 3 || (strong_p >= 2 && strong_p_has_anchor))
        {
            score = score.max(80);
            let (omen_cost, orb_name) = match lookup_min_live_snapshot_price(
                &["Omen of Dextral Erasure", "Omen of Dextral Annulment"],
                snapshot,
            ) {
                Some(("Omen of Dextral Annulment", p)) => (p, "Orb of Annulment"),
                Some((_, p)) => (p, "Chaos Orb"),
                None => (120.0, "Chaos Orb"),
            };
            let (orb_cost, _) = lookup_live_currency_cost(orb_name, rates, snapshot, 2.0);
            let total_omen_cost = round_ex(omen_cost + orb_cost);
            let fmt_cost = fmt_rates.format_exalted(total_omen_cost);

            signals.push(CraftSignal {
                kind: CraftSignalKind::DextralOmenTarget,
                action_tier: CraftActionTier::HighBudgetOmenCraft,
                cost_note: format!("High Omen cost (~{fmt_cost}) — list as a crafting base unless crafting high-end gear."),
                badge: "Dextral Omen Split".to_string(),
                headline: format!("{strong_p} Strong Prefixes · {weak_s} Weak Suffixes"),
                detail: "Prime Ritual Omen candidate: use Dextral Erasure / Annulment to target ONLY the weak Suffixes while preserving the finished Prefix half.".to_string(),
                preset_action: Some("prefixes_only".to_string()),
                estimated_cost_exalted: Some(total_omen_cost),
                estimated_cost_label: Some(fmt_cost),
            });
        }
    }

    if signals.is_empty() && finished_projection.is_none() {
        return None;
    }

    let has_hidden_potential = !signals.is_empty();
    let primary_badge = signals
        .first()
        .map(|s| s.badge.clone())
        .unwrap_or_else(|| "Polish Projection Available".to_string());

    Some(CraftPotentialReport {
        has_hidden_potential,
        score,
        primary_badge,
        signals,
        finished_projection,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_poe2_item;

    #[test]
    fn projects_poe2_multiplicative_quality_and_additive_iron_runes_on_chest() {
        // 0% Q, 0S Body Armour with 340 ES and +100% increased ES affix:
        // Quality multiplier = 1.20 / 1.00 = 1.20
        // Iron Rune additive pool = (1 + 1.40) / (1 + 1.00) = 2.40 / 2.00 = 1.20
        // Finished ES = 340 * 1.20 * 1.20 = 489.6 -> 490 ES (+44.0%)!
        let raw = r#"Item Class: Body Armours
Rarity: Rare
Astral Shroud
Expert Robe
--------
Energy Shield: 340 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Unassailable" (Tier: 1) — Defences, Energy Shield }
+112(95-120) to maximum Energy Shield
{ Prefix Modifier "Invincible" (Tier: 2) — Defences, Energy Shield }
100(85-105)% increased Energy Shield"#;

        let item = parse_poe2_item(raw).expect("valid chest");
        let report = analyze_craft_potential(&item).expect("should detect finish potential");
        assert!(report.has_hidden_potential);
        let proj = report.finished_projection.expect("projection present");
        assert_eq!(proj.current_es, Some(340));
        assert_eq!(proj.finished_es, Some(490));
        assert!(proj.gain_pct >= 43.0 && proj.gain_pct <= 45.0);
        assert!(report
            .signals
            .iter()
            .any(|s| s.kind == CraftSignalKind::FinishBeforeSelling));
        assert!(report
            .signals
            .iter()
            .any(|s| s.kind == CraftSignalKind::OpenSlotSynergy));
    }

    #[test]
    fn detects_fractured_t1_and_sinistral_omen_split() {
        let raw = r#"Item Class: Boots
Rarity: Rare
Tempest Tread
Expert Greaves
--------
Armour: 240 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Bumpy" (Tier: 7) }
+14(10-18) to Armour
{ Prefix Modifier "Tiny" (Tier: 8) }
+12(10-18) to maximum Life
{ Suffix Modifier "of the Cheetah" (Tier: 1) }
35% increased Movement Speed (fractured)
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance
{ Suffix Modifier "of the Volcano" (Tier: 2) }
+38(35-40)% to Fire Resistance"#;

        let item = parse_poe2_item(raw).expect("valid boots");
        let report = analyze_craft_potential(&item).expect("should detect craft signals");
        assert!(report
            .signals
            .iter()
            .any(|s| s.kind == CraftSignalKind::FracturedCoreBase));
        assert!(report
            .signals
            .iter()
            .any(|s| s.kind == CraftSignalKind::SinistralOmenTarget));
    }

    #[test]
    fn detects_open_slot_missing_synergy_and_magic_greater_essence_starter() {
        let rare_raw = r#"Item Class: Body Armours
Rarity: Rare
Pure Aegis
Expert Robe
--------
Quality: +20% (augmented)
Energy Shield: 360 (augmented)
--------
Sockets: S S
--------
Item Level: 81
--------
{ Prefix Modifier "Unassailable" (Tier: 1) }
+115(95-120) to maximum Energy Shield
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+42(41-45)% to Cold Resistance"#;
        let rare = parse_poe2_item(rare_raw).expect("valid rare");
        let r_rep = analyze_craft_potential(&rare).expect("should detect synergy");
        assert!(r_rep
            .signals
            .iter()
            .any(|s| s.kind == CraftSignalKind::OpenSlotSynergy));

        let magic_raw = r#"Item Class: Wands
Rarity: Magic
Sparking Attuned Wand
--------
Item Level: 82
--------
{ Prefix Modifier "Tempestuous" (Tier: 1) }
+4 to Level of all Lightning Spell Skills"#;
        let magic = parse_poe2_item(magic_raw).expect("valid magic wand");
        let m_rep = analyze_craft_potential(&magic).expect("should detect magic starter");
        assert!(m_rep
            .signals
            .iter()
            .any(|s| s.kind == CraftSignalKind::GreaterEssenceMagic));
    }

    #[test]
    fn spirit_bind_dead_t1_mods_do_not_trigger_craft_potential() {
        let raw = r#"Rarity: Rare
Spirit Bind
Long Belt
--------
Item Level: 79
--------
Has 1 Charm Slot (implicit)
--------
{ Prefix Modifier "Vigorous" (Tier: 1) }
25.5 Life Regeneration per second
{ Suffix Modifier "of Expulsion" (Tier: 1) }
Minions have 24% increased Area of Effect"#;
        let belt = parse_poe2_item(raw).expect("valid belt");
        assert_eq!(belt.item_class, "Belts");
        assert!(analyze_craft_potential(&belt).is_none());
    }

    #[test]
    fn enforces_cost_aware_action_tiers_and_tightened_omen_rule() {
        // Low iLvl 70 with 2 T2 suffixes & 2 weak prefixes should NOT trigger Sinistral Omen
        let low_ilvl_raw = r#"Item Class: Boots
Rarity: Rare
Budget Step
Iron Greaves
--------
Armour: 120
--------
Item Level: 70
--------
{ Prefix Modifier "Bumpy" (Tier: 7) }
+14(10-18) to Armour
{ Prefix Modifier "Tiny" (Tier: 8) }
+12(10-18) to maximum Life
{ Suffix Modifier "of the Glacier" (Tier: 2) }
+38(35-40)% to Cold Resistance
{ Suffix Modifier "of the Volcano" (Tier: 2) }
+38(35-40)% to Fire Resistance"#;
        let low_boots = parse_poe2_item(low_ilvl_raw).expect("valid low boots");
        let low_rep = analyze_craft_potential(&low_boots);
        assert!(low_rep
            .map(|r| !r.signals.iter().any(|s| s.kind == CraftSignalKind::SinistralOmenTarget))
            .unwrap_or(true));

        // High iLvl 82 with 2 T2 suffixes (NO T1/breakpoint anchor) should NOT trigger Sinistral Omen
        let no_anchor_raw = low_ilvl_raw.replace("Item Level: 70", "Item Level: 82");
        let no_anchor = parse_poe2_item(&no_anchor_raw).expect("valid no-anchor boots");
        let na_rep = analyze_craft_potential(&no_anchor);
        assert!(na_rep
            .map(|r| !r.signals.iter().any(|s| s.kind == CraftSignalKind::SinistralOmenTarget))
            .unwrap_or(true));

        // High iLvl 82 with 1 T1 + 1 T2 suffix & 2 weak prefixes SHOULD trigger HighBudgetOmenCraft
        let anchored_raw = r#"Item Class: Boots
Rarity: Rare
Omen Target
Expert Greaves
--------
Armour: 240
--------
Item Level: 82
--------
{ Prefix Modifier "Bumpy" (Tier: 7) }
+14(10-18) to Armour
{ Prefix Modifier "Tiny" (Tier: 8) }
+12(10-18) to maximum Life
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance
{ Suffix Modifier "of the Volcano" (Tier: 2) }
+38(35-40)% to Fire Resistance"#;
        let anchored = parse_poe2_item(anchored_raw).expect("valid anchored boots");
        let a_rep = analyze_craft_potential(&anchored).expect("should detect omen target");
        let omen_sig = a_rep
            .signals
            .iter()
            .find(|s| s.kind == CraftSignalKind::SinistralOmenTarget)
            .expect("SinistralOmenTarget present");
        assert_eq!(omen_sig.action_tier, CraftActionTier::HighBudgetOmenCraft);
        assert!(!omen_sig.cost_note.is_empty());
    }

    #[test]
    fn uses_live_economy_costs_and_gates_expensive_greater_essences() {
        let rates = CurrencyRates {
            chaos_to_exalted: 3.0,
            ..Default::default()
        };
        let mut snap = EconomySnapshot::default();
        snap.unit_prices_exalted
            .insert("artificer's orb".to_string(), 0.8);
        snap.unit_prices_exalted
            .insert("iron rune".to_string(), 0.6);

        // 0% Q, 0S Body Armour -> 2 missing sockets * 0.8 + 2 runes * 0.6 + 0.2 quality = 3.0 Ex
        let chest_raw = r#"Item Class: Body Armours
Rarity: Rare
Astral Shroud
Expert Robe
--------
Energy Shield: 340 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Unassailable" (Tier: 1) }
+112(95-120) to maximum Energy Shield
{ Prefix Modifier "Invincible" (Tier: 2) }
100(85-105)% increased Energy Shield"#;
        let chest = parse_poe2_item(chest_raw).expect("valid chest");
        let rep = analyze_craft_potential_with_economy(&chest, Some(&rates), Some(&snap))
            .expect("craft report");
        let finish_sig = rep
            .signals
            .iter()
            .find(|s| s.kind == CraftSignalKind::FinishBeforeSelling)
            .expect("FinishBeforeSelling present");
        assert_eq!(finish_sig.estimated_cost_exalted, Some(3.0));
        assert!(finish_sig.estimated_cost_label.as_deref().unwrap().contains("3.0 Exalted"));
        assert!(finish_sig.cost_note.contains("live"));

        // Magic wand with EXPENSIVE Greater Essence (40.0 Ex > 25.0 Ex gate) -> SellAsCraftingBase
        let magic_raw = r#"Item Class: Wands
Rarity: Magic
Sparking Attuned Wand
--------
Item Level: 82
--------
{ Prefix Modifier "Tempestuous" (Tier: 1) }
+4 to Level of all Lightning Spell Skills"#;
        let wand = parse_poe2_item(magic_raw).expect("valid wand");

        let mut expensive_snap = EconomySnapshot::default();
        expensive_snap
            .unit_prices_exalted
            .insert("greater essence of sorcery".to_string(), 40.0);
        let exp_rep = analyze_craft_potential_with_economy(&wand, Some(&rates), Some(&expensive_snap))
            .expect("exp report");
        let exp_sig = exp_rep
            .signals
            .iter()
            .find(|s| s.kind == CraftSignalKind::GreaterEssenceMagic)
            .unwrap();
        assert_eq!(exp_sig.action_tier, CraftActionTier::SellAsCraftingBase);
        assert_eq!(exp_sig.estimated_cost_exalted, Some(40.0));

        // Magic wand with CHEAP Greater Essence (4.0 Ex <= 25.0 Ex gate) -> DoItYourselfCheap
        let mut cheap_snap = EconomySnapshot::default();
        cheap_snap
            .unit_prices_exalted
            .insert("greater essence of sorcery".to_string(), 4.0);
        let cheap_rep = analyze_craft_potential_with_economy(&wand, Some(&rates), Some(&cheap_snap))
            .expect("cheap report");
        let cheap_sig = cheap_rep
            .signals
            .iter()
            .find(|s| s.kind == CraftSignalKind::GreaterEssenceMagic)
            .unwrap();
        assert_eq!(cheap_sig.action_tier, CraftActionTier::DoItYourselfCheap);
        assert_eq!(cheap_sig.estimated_cost_exalted, Some(4.0));
    }
}
