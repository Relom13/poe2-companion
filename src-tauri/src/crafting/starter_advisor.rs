use std::collections::HashSet;

use crate::parser::{ItemRarity, ModifierKind, ParsedItem, ParsedModifier};
use crate::valuation::archetypes::is_dead_or_filler_mod;
use crate::valuation::base_advisor::standard_max_sockets;
use crate::valuation::{CurrencyRates, EconomySnapshot};

use super::mod_pool::{
    classify_item_pool, desecrated_bone_for_class, estimate_existing_mod_ilvl,
    match_modifier_to_group, ItemPoolClass, ModGroupDef,
};
use super::models::{
    ModSide, StarterModScore, StarterUpgradeOption, StarterUpgradeReport, StarterUpgradeVerdict,
};
use super::route_solver::{
    group_weight_for_ilvl, group_weight_with_floor, open_pool_weights_with_floor, resolve_material,
};

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Parses the first numeric lower bound from a tier's `roll_range` string (e.g. "41-45%", "+100-119", "35%").
fn parse_first_number(s: &str) -> Option<f64> {
    let mut buf = String::new();
    let mut started = false;
    for ch in s.chars() {
        if ch.is_ascii_digit() || (ch == '.' && started) {
            started = true;
            buf.push(ch);
        } else if started {
            break;
        }
    }
    if buf.is_empty() {
        None
    } else {
        buf.parse::<f64>().ok()
    }
}

/// Infers an approximate tier when an item was copied with plain `Ctrl+C` (without `{ Tier: X }` lines).
fn infer_effective_tier(m: &ParsedModifier, group: Option<&ModGroupDef>) -> Option<u32> {
    if let Some(t) = m.tier {
        return Some(t);
    }
    let val = m.primary_value?;
    if let Some(g) = group {
        let mut sorted_tiers: Vec<_> = g
            .tiers
            .iter()
            .filter_map(|t| parse_first_number(&t.roll_range).map(|lb| (t.tier, lb)))
            .collect();
        // Sort by tier ascending (T1 first, highest lower-bound first)
        sorted_tiers.sort_by_key(|(tier, _)| *tier);
        for (tier, lb) in &sorted_tiers {
            if val + 1e-6 >= *lb {
                return Some(*tier);
            }
        }
        if let Some((last_tier, _)) = sorted_tiers.last() {
            return Some(last_tier.saturating_add(1));
        }
    }
    None
}

fn is_high_impact_breakpoint(m: &ParsedModifier) -> bool {
    let n = m.normalized_text.to_ascii_lowercase();
    if n.contains("charm slot") {
        return m.primary_value.unwrap_or(0.0) >= 2.0;
    }
    if n.contains("increased movement speed") {
        return m.primary_value.map(|v| v >= 25.0).unwrap_or(true);
    }
    n.contains("to level of all")
        || n.contains("to level of ")
        || n.contains("additional arrow")
        || n.contains("additional projectile")
        || (n.contains("to spirit") && m.primary_value.map(|v| v >= 35.0).unwrap_or(true))
}

fn conflicts_with_focus(group_id: Option<&str>, norm_text: &str, build_focus: &str) -> bool {
    if build_focus == "es_ci" {
        if let Some(gid) = group_id {
            if matches!(
                gid,
                "max_life"
                    | "chaos_res"
                    | "life_regen"
                    | "hybrid_es_life"
                    | "life_leech"
                    | "life_on_kill"
            ) {
                return true;
            }
        }
        let n = norm_text.to_ascii_lowercase();
        if n.contains("to maximum life") || n.contains("life regenerated") {
            return true;
        }
    }
    false
}

fn focus_alignment_bonus(group: Option<&ModGroupDef>, build_focus: &str) -> i32 {
    let Some(g) = group else {
        return 0;
    };
    match build_focus {
        "es_ci"
            if g.tags
                .iter()
                .any(|t| t == "energy_shield" || t == "spirit")
                || g.id == "intelligence" =>
        {
            12
        }
        "life" if g.id == "max_life" || g.id == "chaos_res" => 12,
        "phys_attack"
            if g.tags
                .iter()
                .any(|t| t == "physical" || t == "attack" || t == "critical") =>
        {
            10
        }
        "ele_attack"
            if g.tags.iter().any(|t| t == "elemental")
                || g.id == "attack_speed"
                || g.id.contains("crit") =>
        {
            10
        }
        "spellcaster"
            if g.tags
                .iter()
                .any(|t| t == "caster" || t == "mana" || t == "spirit")
                || g.id == "plus_spell_skills" =>
        {
            12
        }
        "minions" if g.tags.iter().any(|t| t == "minion" || t == "spirit") => 14,
        _ => 0,
    }
}

fn evaluate_single_mod(
    m: &ParsedModifier,
    pool: &[ModGroupDef],
    build_focus: &str,
) -> (StarterModScore, Option<String>) {
    let matched = match_modifier_to_group(m, pool);
    let side = match m.kind {
        ModifierKind::Prefix => Some(ModSide::Prefix),
        ModifierKind::Suffix => Some(ModSide::Suffix),
        ModifierKind::Desecrated => {
            if m.tags.iter().any(|t| t == "suffix") {
                Some(ModSide::Suffix)
            } else {
                Some(ModSide::Prefix)
            }
        }
        _ => matched.map(|g| g.side),
    };
    let eff_tier = infer_effective_tier(m, matched);
    let gid = matched.map(|g| g.id.clone());

    if is_dead_or_filler_mod(&m.normalized_text) {
        return (
            StarterModScore {
                mod_id: m.id.clone(),
                text: m.text.clone(),
                side,
                tier: eff_tier,
                quality_score: 10,
                role: "dead".to_string(),
                note: "Dead/filler stat — wastes an affix slot if preserved.".to_string(),
            },
            gid,
        );
    }

    if conflicts_with_focus(gid.as_deref(), &m.normalized_text, build_focus) {
        return (
            StarterModScore {
                mod_id: m.id.clone(),
                text: m.text.clone(),
                side,
                tier: eff_tier,
                quality_score: 14,
                role: "dead".to_string(),
                note: format!(
                    "Conflicts with your '{}' build focus — better wiped than locked in.",
                    build_focus.to_uppercase()
                ),
            },
            gid,
        );
    }

    let base_des = matched.map(|g| g.base_desirability as i32).unwrap_or(72);
    let bonus = focus_alignment_bonus(matched, build_focus);
    let is_bp = is_high_impact_breakpoint(m);

    let mut raw_score: i32 = match eff_tier {
        Some(1) => (base_des + bonus + 12).clamp(82, 98),
        Some(2) => (base_des + bonus + 3).clamp(72, 91),
        Some(3) => (base_des + bonus - 14).clamp(52, 76),
        Some(4) => (base_des + bonus - 30).clamp(34, 56),
        Some(t) if t >= 5 => (base_des - 52 - ((t.saturating_sub(5) as i32) * 6)).clamp(10, 30),
        None => {
            if is_bp {
                86
            } else if let Some(pct) = m.roll_percentile {
                (50.0 + pct * 35.0).round() as i32
            } else {
                (base_des + bonus - 18).clamp(48, 72)
            }
        }
        _ => 50,
    };

    if is_bp && eff_tier.map(|t| t <= 3).unwrap_or(true) {
        raw_score = raw_score.max(85);
    }
    if m.is_fractured && raw_score >= 65 {
        raw_score = (raw_score + 6).min(99);
    }

    let score = raw_score.clamp(5, 99) as u8;
    let (role, note) = if score >= 84 {
        (
            "anchor",
            if m.is_fractured {
                "Locked Fractured anchor — permanently preserved across crafts."
            } else if is_bp {
                "High-impact breakpoint modifier — protect this line (do NOT wipe with Alchemy)."
            } else {
                "Top-tier anchor roll — high value to preserve when upgrading."
            },
        )
    } else if score >= 70 {
        (
            "strong",
            "Strong high-tier modifier — solid value driver worth keeping.",
        )
    } else if score >= 44 {
        (
            "usable",
            "Mid-tier usable stat — fine alongside an anchor, but replaceable on its own.",
        )
    } else {
        (
            "dead",
            "Low-tier roll — drags down Rare slot efficiency if kept.",
        )
    };

    (
        StarterModScore {
            mod_id: m.id.clone(),
            text: m.text.clone(),
            side,
            tier: eff_tier,
            quality_score: score,
            role: role.to_string(),
            note: note.to_string(),
        },
        gid,
    )
}

fn is_desirable_group_for_focus(g: &ModGroupDef, build_focus: &str) -> bool {
    if g.is_desecrated {
        return false;
    }
    if conflicts_with_focus(Some(g.id.as_str()), &g.stat_template, build_focus) {
        return false;
    }
    let eff_des = g.base_desirability as i32 + focus_alignment_bonus(Some(g), build_focus);
    eff_des >= 78
}

/// Computes `(p_good_prefix, p_good_suffix, p_good_combined)` for rolling a desirable T1–T3 modifier
/// from the remaining open pool at `ilvl` with optional `mod_level_floor`.
fn good_hit_probabilities(
    pool: &[ModGroupDef],
    occupied: &HashSet<String>,
    ilvl: u32,
    mod_level_floor: u32,
    build_focus: &str,
    allow_prefix: bool,
    allow_suffix: bool,
) -> (f64, f64, f64) {
    let (tot_p, tot_s) = open_pool_weights_with_floor(pool, occupied, ilvl, mod_level_floor, false);
    let mut good_p = 0u32;
    let mut good_s = 0u32;

    for g in pool {
        if g.is_desecrated || occupied.contains(&g.id) {
            continue;
        }
        if !is_desirable_group_for_focus(g, build_focus) {
            continue;
        }
        // Count T1–T3 tiers (strong/keeper rolls)
        let (w, _) = group_weight_with_floor(g, ilvl, Some(3), mod_level_floor);
        match g.side {
            ModSide::Prefix => good_p += w,
            ModSide::Suffix => good_s += w,
        }
    }

    let p_pref = if tot_p > 0 {
        (good_p as f64 / tot_p as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let p_suff = if tot_s > 0 {
        (good_s as f64 / tot_s as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let eff_tot_p = if allow_prefix { tot_p } else { 0 };
    let eff_tot_s = if allow_suffix { tot_s } else { 0 };
    let eff_good_p = if allow_prefix { good_p } else { 0 };
    let eff_good_s = if allow_suffix { good_s } else { 0 };
    let denom = eff_tot_p + eff_tot_s;
    let p_comb = if denom > 0 {
        ((eff_good_p + eff_good_s) as f64 / denom as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };

    (p_pref, p_suff, p_comb)
}

/// Computes the probability distribution `P(K strong T1-T3 mods)` for `K = 0..=4` when wiping an item
/// with Orb of Alchemy (modeled as 2 fresh Prefix draws + 2 fresh Suffix draws at `ilvl`).
fn alchemy_four_mod_good_distribution(
    pool: &[ModGroupDef],
    ilvl: u32,
    build_focus: &str,
) -> [f64; 5] {
    let empty = HashSet::new();
    let (pp, ps, _) = good_hit_probabilities(pool, &empty, ilvl, 0, build_focus, true, true);

    // Slight without-replacement boost on second draw of same side
    let pp2_if_miss = (pp * 1.05).min(0.95);
    let pp2_if_hit = (pp * 0.92).max(0.0);
    let pref_dist = [
        (1.0 - pp) * (1.0 - pp2_if_miss),
        pp * (1.0 - pp2_if_hit) + (1.0 - pp) * pp2_if_miss,
        pp * pp2_if_hit,
    ];

    let ps2_if_miss = (ps * 1.05).min(0.95);
    let ps2_if_hit = (ps * 0.92).max(0.0);
    let suff_dist = [
        (1.0 - ps) * (1.0 - ps2_if_miss),
        ps * (1.0 - ps2_if_hit) + (1.0 - ps) * ps2_if_miss,
        ps * ps2_if_hit,
    ];

    let mut out = [0.0f64; 5];
    for (ip, &vp) in pref_dist.iter().enumerate() {
        for (is, &vs) in suff_dist.iter().enumerate() {
            out[ip + is] += vp * vs;
        }
    }
    out
}

/// Finds the highest-priority missing synergy/build modifier that has a `greater_essence_name`,
/// returning `(essence_name, target_mod_label, hit_t1_t3_chance_pct, cost_exalted)`.
fn find_best_greater_essence_candidate(
    pool: &[ModGroupDef],
    occupied: &HashSet<String>,
    ilvl: u32,
    build_focus: &str,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Option<(String, String, f64, f64)> {
    let has_flat_es = occupied.contains("flat_es");
    let has_inc_es = occupied.contains("inc_es");
    let has_flat_phys = occupied.contains("flat_phys_dmg");
    let has_inc_phys = occupied.contains("inc_phys_dmg");

    let mut best: Option<(i32, String, String, f64, f64)> = None;

    for g in pool {
        if g.is_desecrated || occupied.contains(&g.id) {
            continue;
        }
        if conflicts_with_focus(Some(&g.id), &g.stat_template, build_focus) {
            continue;
        }
        let Some(ref g_ess) = g.greater_essence_name else {
            continue;
        };
        let (good_w, avail) = group_weight_for_ilvl(g, ilvl, Some(3));
        if good_w == 0 || avail == 0 {
            continue;
        }

        // Compute total weight of all open groups sharing this Greater Essence
        let mut tag_total_w = 0u32;
        let mut tag_good_w = 0u32;
        for other in pool {
            if other.is_desecrated || occupied.contains(&other.id) {
                continue;
            }
            let shares = other
                .greater_essence_name
                .as_deref()
                .map(|e| e.eq_ignore_ascii_case(g_ess))
                .unwrap_or(false)
                || other
                    .essence_name
                    .as_deref()
                    .map(|e| e.eq_ignore_ascii_case(g_ess))
                    .unwrap_or(false);
            if shares {
                let (w_all, _) = group_weight_for_ilvl(other, ilvl, None);
                tag_total_w += w_all;
                if is_desirable_group_for_focus(other, build_focus) {
                    let (w_top, _) = group_weight_for_ilvl(other, ilvl, Some(3));
                    tag_good_w += w_top;
                }
            }
        }
        if tag_total_w == 0 {
            continue;
        }

        let mut priority = g.base_desirability as i32 + focus_alignment_bonus(Some(g), build_focus);
        if (g.id == "inc_es" && has_flat_es)
            || (g.id == "flat_es" && has_inc_es)
            || (g.id == "inc_phys_dmg" && has_flat_phys)
            || (g.id == "flat_phys_dmg" && has_inc_phys)
            || g.id == "movement_speed"
            || g.id.starts_with("plus_")
        {
            priority += 24;
        }

        let hit_pct = round1(((tag_good_w.max(good_w) as f64) / (tag_total_w as f64) * 100.0).min(100.0));
        let cost = resolve_material(g_ess, 1.0, economy, rates).total_price_exalted;

        if best.as_ref().map(|b| priority > b.0).unwrap_or(true) {
            best = Some((priority, g_ess.clone(), g.label.clone(), hit_pct, cost));
        }
    }

    best.map(|(_, ess, label, pct, cost)| (ess, label, pct, cost))
}

fn pair_synergy_bonus(occupied: &HashSet<String>, scores: &[StarterModScore]) -> u8 {
    if scores.len() < 2 || scores.iter().any(|s| s.role == "dead") {
        return 0;
    }
    let pairs = [
        ("flat_es", "inc_es"),
        ("flat_phys_dmg", "inc_phys_dmg"),
        ("flat_evasion", "inc_evasion"),
        ("flat_armour", "inc_armour"),
        ("plus_spell_skills", "cast_speed"),
        ("plus_spell_skills", "spell_damage"),
        ("movement_speed", "max_life"),
        ("movement_speed", "flat_es"),
    ];
    for (a, b) in pairs {
        if occupied.contains(a) && occupied.contains(b) {
            return 10;
        }
    }
    if scores.iter().filter(|s| s.quality_score >= 72).count() >= 2 {
        return 6;
    }
    0
}

fn is_special_base(item: &ParsedItem) -> bool {
    let std_sockets = standard_max_sockets(&item.item_class, &item.name, &item.base_type);
    let over_sockets = std_sockets > 0 && item.sockets_count > std_sockets;
    let over_quality = item.quality.unwrap_or(0) > 20;
    let high_ilvl = item.item_level.unwrap_or(0) >= 82;
    over_sockets || over_quality || high_ilvl
}

/// Evaluates Magic (0–2 mods) items for **Augment / Regal / Greater Regal / Greater Essence vs Orb of Alchemy**
/// and Rare (1–2 mods) items for **Exalt / Desecrate vs Whittling / Chaos / Fresh Base**.
pub fn build_starter_upgrade_report(
    item: &ParsedItem,
    pool: &[ModGroupDef],
    occupied: &HashSet<String>,
    open_prefixes: u8,
    open_suffixes: u8,
    build_focus: &str,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Option<StarterUpgradeReport> {
    if pool.is_empty()
        || item.flags.corrupted
        || item.flags.mirrored
        || item.flags.unidentified
        || item.flags.sanitised
        || item.flags.sanctified
    {
        return None;
    }

    let class = classify_item_pool(item);
    if class == ItemPoolClass::Unknown {
        return None;
    }

    let explicit_mods: Vec<&ParsedModifier> = item
        .modifiers
        .iter()
        .filter(|m| {
            !matches!(
                m.kind,
                ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
            )
        })
        .collect();

    let is_magic_target = item.rarity == ItemRarity::Magic && explicit_mods.len() <= 2;
    let is_rare_two_mod = item.rarity == ItemRarity::Rare && (1..=2).contains(&explicit_mods.len());
    if !is_magic_target && !is_rare_two_mod {
        return None;
    }

    let ilvl = item.item_level.unwrap_or(82);
    let mut evaluated_mods = Vec::new();
    for m in &explicit_mods {
        let (scored, _) = evaluate_single_mod(m, pool, build_focus);
        evaluated_mods.push(scored);
    }

    let anchor_count = evaluated_mods.iter().filter(|m| m.role == "anchor").count();
    let strong_or_anchor_count = evaluated_mods
        .iter()
        .filter(|m| m.role == "anchor" || m.role == "strong")
        .count();
    let usable_or_better_count = evaluated_mods
        .iter()
        .filter(|m| m.role != "dead")
        .count();
    let dead_count = evaluated_mods.iter().filter(|m| m.role == "dead").count();

    let synergy_bonus = pair_synergy_bonus(occupied, &evaluated_mods);
    let retention_score: u8 = if evaluated_mods.is_empty() {
        0
    } else {
        let max_s = evaluated_mods
            .iter()
            .map(|m| m.quality_score as u16)
            .max()
            .unwrap_or(0);
        let avg_s = evaluated_mods
            .iter()
            .map(|m| m.quality_score as u16)
            .sum::<u16>()
            / (evaluated_mods.len() as u16);
        // Weighted toward the strongest anchor while penalizing dead slots
        let blended = ((max_s * 6 + avg_s * 4) / 10) + (synergy_bonus as u16);
        let dead_penalty = if evaluated_mods.len() == 2 && dead_count == 1 && anchor_count == 0 {
            12
        } else if dead_count == evaluated_mods.len() {
            18
        } else {
            0
        };
        blended.saturating_sub(dead_penalty).min(99) as u8
    };

    if item.rarity == ItemRarity::Magic {
        build_magic_decision(
            item,
            pool,
            occupied,
            ilvl,
            open_prefixes,
            open_suffixes,
            build_focus,
            evaluated_mods,
            retention_score,
            anchor_count,
            strong_or_anchor_count,
            usable_or_better_count,
            dead_count,
            economy,
            rates,
        )
    } else {
        build_rare_two_mod_decision(
            item,
            class,
            pool,
            occupied,
            ilvl,
            open_prefixes,
            open_suffixes,
            build_focus,
            evaluated_mods,
            retention_score,
            anchor_count,
            strong_or_anchor_count,
            dead_count,
            economy,
            rates,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn build_magic_decision(
    _item: &ParsedItem,
    pool: &[ModGroupDef],
    occupied: &HashSet<String>,
    ilvl: u32,
    open_prefixes: u8,
    open_suffixes: u8,
    build_focus: &str,
    evaluated_mods: Vec<StarterModScore>,
    retention_score: u8,
    anchor_count: usize,
    strong_or_anchor_count: usize,
    usable_or_better_count: usize,
    dead_count: usize,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Option<StarterUpgradeReport> {
    let mod_count = evaluated_mods.len();
    let item_stage = match mod_count {
        0 => "magic_0mod",
        1 => "magic_1mod",
        _ => "magic_2mod",
    }
    .to_string();

    // Costs
    let aug_cost = resolve_material("Orb of Augmentation", 1.0, economy, rates).total_price_exalted;
    let regal_cost = resolve_material("Regal Orb", 1.0, economy, rates).total_price_exalted;
    let g_regal_cost =
        resolve_material("Greater Regal Orb", 1.0, economy, rates).total_price_exalted;
    let p_regal_cost =
        resolve_material("Perfect Regal Orb", 1.0, economy, rates).total_price_exalted;
    let alch_cost = resolve_material("Orb of Alchemy", 1.0, economy, rates).total_price_exalted;
    let exalt_cost = resolve_material("Exalted Orb", 1.0, economy, rates).total_price_exalted;

    // Regal adds 1 modifier on Rare capacity (both sides open when upgrading from 0-2 mod Magic!)
    let (_, _, p_regal_good) =
        good_hit_probabilities(pool, occupied, ilvl, 0, build_focus, true, true);
    let (_, _, p_g_regal_good) =
        good_hit_probabilities(pool, occupied, ilvl, 35, build_focus, true, true);
    let (_, _, p_p_regal_good) =
        good_hit_probabilities(pool, occupied, ilvl, 50, build_focus, true, true);

    let regal_good_pct = round1(p_regal_good * 100.0);
    let g_regal_good_pct = round1(p_g_regal_good * 100.0);
    let p_regal_good_pct = round1(p_p_regal_good * 100.0);

    // Alchemy 4-mod distribution (wipes current mods -> 2P + 2S fresh Rare)
    let alch_dist = alchemy_four_mod_good_distribution(pool, ilvl, build_focus);
    let alch_at_least_1_good_pct = round1(alch_dist[1..].iter().sum::<f64>() * 100.0);
    let alch_at_least_2_good_pct = round1(alch_dist[2..].iter().sum::<f64>() * 100.0);

    // Probability Alchemy matches or exceeds the expected strong-mod count of keeping current mods
    let target_good_benchmark = if strong_or_anchor_count >= 2 {
        2usize
    } else if strong_or_anchor_count == 1 {
        // Keeping 1 strong mod + Regal gives 1 guaranteed strong mod + p_regal_good chance of 2!
        // For Alchemy to beat keeping an anchor, it needs >= 2 strong mods (or >= 1 if current mod is merely usable).
        2usize
    } else {
        1usize
    };
    let alchemy_beat_pct = round1(
        alch_dist[target_good_benchmark.min(4)..]
            .iter()
            .sum::<f64>()
            * 100.0,
    );

    let regal_plus_exalt = round2(regal_cost + exalt_cost);
    let four_mod_cost_comparison = Some(format!(
        "To reach 4-Mod Rare: Regal + Exalt ≈ {} (keeps current mods) vs Alchemy ≈ {} (wipes current mods)",
        rates.format_exalted(regal_plus_exalt),
        rates.format_exalted(alch_cost)
    ));

    let ess_candidate =
        find_best_greater_essence_candidate(pool, occupied, ilvl, build_focus, economy, rates);

    // Decide Verdict!
    let verdict = if mod_count == 0 {
        StarterUpgradeVerdict::AlchemyWipe
    } else if mod_count == 1 {
        let only = &evaluated_mods[0];
        if only.quality_score >= 52 {
            // Has 1 strong or decent mod and an open Magic slot: ALWAYS Augment first for ~0.01 Ex!
            StarterUpgradeVerdict::AugmentFirst
        } else {
            // Single weak/dead mod on Magic base: Orb of Alchemy wipes it and rolls 4 fresh mods!
            StarterUpgradeVerdict::AlchemyWipe
        }
    } else {
        // 2-mod Magic item: the core Regal vs Alchemy decision!
        let should_preserve = if anchor_count >= 1 {
            // At least 1 anchor (T1 / high T2 / +Skills / Move Speed / Spirit):
            // Never wipe an anchor with Alchemy!
            true
        } else if strong_or_anchor_count >= 2 {
            true
        } else if strong_or_anchor_count == 1 && dead_count == 0 {
            // 1 Strong + 1 Usable -> keep with Regal!
            true
        } else if strong_or_anchor_count == 1 && dead_count == 1 {
            // 1 Strong (not elite anchor) + 1 Dead: compare retention score vs Alchemy fresh 4-mod odds
            retention_score >= 62
        } else if usable_or_better_count == 2 && retention_score >= 58 {
            // Two solid T3 synergistic mods on budget/leveling craft: cheap Regal keeps coherent stats
            alch_at_least_2_good_pct < 28.0
        } else {
            // 2 weak/dead mods, or 1 mediocre T4 + 1 dead mod -> Alchemy Wipe wins!
            false
        };

        if !should_preserve {
            StarterUpgradeVerdict::AlchemyWipe
        } else if ilvl >= 78
            && (strong_or_anchor_count >= 2 || anchor_count >= 1)
            && ess_candidate
                .as_ref()
                .map(|(_, _, hit_pct, cost)| *hit_pct >= 35.0 && *cost <= 18.0)
                .unwrap_or(false)
        {
            StarterUpgradeVerdict::GreaterEssenceKeep
        } else if ilvl >= 75
            && strong_or_anchor_count >= 2
            && g_regal_cost <= 6.0
            && (g_regal_good_pct - regal_good_pct) >= 4.0
        {
            StarterUpgradeVerdict::UpgradedRegalKeep
        } else {
            StarterUpgradeVerdict::RegalKeep
        }
    };

    // Build comparison options list
    let mut options: Vec<StarterUpgradeOption> = Vec::new();

    if mod_count < 2 && (open_prefixes > 0 || open_suffixes > 0) {
        let (p_aug_p, p_aug_s, _) = good_hit_probabilities(
            pool,
            occupied,
            ilvl,
            0,
            build_focus,
            open_prefixes > 0,
            open_suffixes > 0,
        );
        let aug_pct = round1(
            if open_prefixes > 0 && open_suffixes == 0 {
                p_aug_p
            } else if open_suffixes > 0 && open_prefixes == 0 {
                p_aug_s
            } else {
                (p_aug_p + p_aug_s) * 0.5
            } * 100.0,
        );
        let open_side_label = if open_prefixes > 0 && open_suffixes == 0 {
            "open Prefix"
        } else if open_suffixes > 0 && open_prefixes == 0 {
            "open Suffix"
        } else {
            "open Magic slot"
        };
        options.push(StarterUpgradeOption {
            id: "augment".to_string(),
            label: "Orb of Augmentation (Fill 2nd Magic Mod First)".to_string(),
            sim_action_id: Some("augment".to_string()),
            sim_essence_name: None,
            recommended: verdict == StarterUpgradeVerdict::AugmentFirst,
            cost_exalted: round2(aug_cost),
            cost_label: rates.format_exalted(aug_cost),
            good_outcome_chance_pct: aug_pct,
            resulting_state: format!("2-Mod Magic (keeps current + rolls {open_side_label})"),
            pros: "Virtually free and 100% side-locked to the empty Magic slot before deciding Regal vs Alchemy.".to_string(),
            risk_or_tradeoff: "Stays Magic (still needs Regal / Essence / Alchemy afterward).".to_string(),
        });
    }

    // Standard Regal Orb
    options.push(StarterUpgradeOption {
        id: "regal".to_string(),
        label: "Regal Orb (Keep Mods + 1 Random)".to_string(),
        sim_action_id: Some("regal".to_string()),
        sim_essence_name: None,
        recommended: verdict == StarterUpgradeVerdict::RegalKeep,
        cost_exalted: round2(regal_cost),
        cost_label: rates.format_exalted(regal_cost),
        good_outcome_chance_pct: regal_good_pct,
        resulting_state: format!(
            "{}-Mod Rare (preserves {} current + adds 1)",
            mod_count + 1,
            mod_count
        ),
        pros: "Ultra-cheap upgrade that protects your existing blue modifier(s) and leaves 3 open Rare slots.".to_string(),
        risk_or_tradeoff: "Unweighted full pool for the added modifier; requires an Exalt to reach 4 mods.".to_string(),
    });

    // Greater / Perfect Regal Orb (when iLvl >= 55 so tier floor actually prunes low tiers)
    if ilvl >= 55 {
        let use_perfect = ilvl >= 80
            && strong_or_anchor_count >= 2
            && p_regal_cost <= 18.0
            && (p_regal_good_pct - g_regal_good_pct) >= 3.5;
        let (opt_id, orb_label, sim_id, cost, pct, floor_lvl) = if use_perfect {
            (
                "perfect_regal",
                "Perfect Regal Orb (Keep Mods + Pruned iLvl 50+)",
                "perfect_regal",
                p_regal_cost,
                p_regal_good_pct,
                50,
            )
        } else {
            (
                "greater_regal",
                "Greater Regal Orb (Keep Mods + Pruned iLvl 35+)",
                "greater_regal",
                g_regal_cost,
                g_regal_good_pct,
                35,
            )
        };
        options.push(StarterUpgradeOption {
            id: opt_id.to_string(),
            label: orb_label.to_string(),
            sim_action_id: Some(sim_id.to_string()),
            sim_essence_name: None,
            recommended: verdict == StarterUpgradeVerdict::UpgradedRegalKeep,
            cost_exalted: round2(cost),
            cost_label: rates.format_exalted(cost),
            good_outcome_chance_pct: pct,
            resulting_state: format!(
                "{}-Mod Rare (preserves {} + adds 1 tier-pruned mod)",
                mod_count + 1,
                mod_count
            ),
            pros: format!(
                "Blocks low-tier filler rolls below iLvl {floor_lvl}, boosting strong T1–T3 slam odds ({regal_good_pct:.1}% → {pct:.1}%)."
            ),
            risk_or_tradeoff: "Higher orb cost than a standard Regal Orb.".to_string(),
        });
    }

    // Greater Essence (PoE 2 0.3.0+ Magic -> Rare deterministic tag!)
    if let Some((ess_name, target_label, ess_hit_pct, ess_cost)) = ess_candidate.clone() {
        options.push(StarterUpgradeOption {
            id: "greater_essence".to_string(),
            label: format!("{ess_name} (Target {target_label})"),
            sim_action_id: Some("greater_essence".to_string()),
            sim_essence_name: Some(ess_name.clone()),
            recommended: verdict == StarterUpgradeVerdict::GreaterEssenceKeep,
            cost_exalted: round2(ess_cost),
            cost_label: rates.format_exalted(ess_cost),
            good_outcome_chance_pct: ess_hit_pct,
            resulting_state: format!(
                "{}-Mod Rare (preserves {} + guaranteed Essence tag)",
                mod_count + 1,
                mod_count
            ),
            pros: format!(
                "Preserves your Magic mod(s) AND restricts the new Rare mod strictly to {ess_name}'s tag pool."
            ),
            risk_or_tradeoff: format!(
                "Costs ~{} upfront — overkill if current Magic mods are mediocre.",
                rates.format_exalted(ess_cost)
            ),
        });
    }

    // Orb of Alchemy (Wipes current Magic mods -> 4 fresh Rare mods!)
    let alch_chance_shown = if verdict == StarterUpgradeVerdict::AlchemyWipe {
        alch_at_least_1_good_pct
    } else {
        alchemy_beat_pct
    };
    options.push(StarterUpgradeOption {
        id: "alchemy".to_string(),
        label: "Orb of Alchemy (Wipe Blue Mods → Roll 4 Fresh)".to_string(),
        sim_action_id: Some("alchemy".to_string()),
        sim_essence_name: None,
        recommended: verdict == StarterUpgradeVerdict::AlchemyWipe,
        cost_exalted: round2(alch_cost),
        cost_label: rates.format_exalted(alch_cost),
        good_outcome_chance_pct: alch_chance_shown,
        resulting_state: "4-Mod Rare (DESTROYS current Magic mods → 4 new random mods)".to_string(),
        pros: format!(
            "Acts as a built-in Scour + 4-mod Rare roll in 1 click (~{alch_at_least_1_good_pct:.1}% for ≥1 strong mod, ~{alch_at_least_2_good_pct:.1}% for ≥2)."
        ),
        risk_or_tradeoff: if strong_or_anchor_count > 0 {
            format!(
                "DESTROYS your existing strong mod(s)! Only ~{alchemy_beat_pct:.1}% chance to roll back ≥{target_good_benchmark} strong mods."
            )
        } else {
            "Discards current weak lines cleanly without needing a new white base.".to_string()
        },
    });

    // Put the recommended option first for instant readability
    options.sort_by_key(|o| !o.recommended);

    let (badge, headline, rationale) = match verdict {
        StarterUpgradeVerdict::AugmentFirst => (
            "Augment First → Then Decide".to_string(),
            "1-Mod Magic Keeper — Use Orb of Augmentation Before Regal".to_string(),
            format!(
                "Your single modifier is worth keeping (Retention {retention_score}/100) and Magic items hold 1 Prefix + 1 Suffix. Spend ~{} on Augmentation first for a free side-locked 2nd mod, then re-evaluate Regal vs Greater Essence. Do NOT use Alchemy (it wipes your mod).",
                rates.format_exalted(aug_cost)
            ),
        ),
        StarterUpgradeVerdict::GreaterEssenceKeep => {
            let (ess_name, target_label, hit_pct, cost) = ess_candidate.unwrap();
            (
                format!("Use {ess_name} (Do NOT Alchemy)"),
                format!("Elite Magic Starter — Preserve Mods + Lock {target_label}"),
                format!(
                    "Retention {retention_score}/100: wiping with Orb of Alchemy only has a ~{alchemy_beat_pct:.1}% chance to match what you already hold. Upgrading with {ess_name} (~{}) keeps your current lines and gives ~{hit_pct:.1}% T1–T3 hit odds on the 3rd mod.",
                    rates.format_exalted(cost)
                ),
            )
        }
        StarterUpgradeVerdict::UpgradedRegalKeep => (
            "Use Greater / Perfect Regal (Do NOT Alchemy)".to_string(),
            "Strong 2-Mod Magic Pair — Preserve & Prune Low Tiers".to_string(),
            format!(
                "Both Magic modifiers carry high value (Retention {retention_score}/100). Orb of Alchemy would destroy them (~{alchemy_beat_pct:.1}% chance to recover ≥2 strong mods). A tier-pruned Regal preserves both lines and boosts T1–T3 3rd-mod odds from {regal_good_pct:.1}% to {g_regal_good_pct:.1}%.",
            ),
        ),
        StarterUpgradeVerdict::RegalKeep => (
            "Use Regal Orb (Do NOT Alchemy)".to_string(),
            "Preserve Current Magic Mods — Regal Wins Over Alchemy".to_string(),
            format!(
                "Your current blue mod(s) score {retention_score}/100 in retention value. Using Orb of Alchemy in PoE 2 WIPES existing Magic mods (only ~{alchemy_beat_pct:.1}% chance to roll ≥{target_good_benchmark} strong mods back). Apply Regal Orb (~{}) to lock them onto a 3-mod Rare safely.",
                rates.format_exalted(regal_cost)
            ),
        ),
        StarterUpgradeVerdict::AlchemyWipe => (
            "Use Orb of Alchemy (Wipe & Reroll 4 Mods)".to_string(),
            if mod_count == 0 {
                "Empty Magic Base — Alchemy Straight to 4-Mod Rare".to_string()
            } else {
                format!("Weak {mod_count}-Mod Magic Roll — Wipe With Alchemy Instead of Regal")
            },
            if mod_count == 0 {
                format!(
                    "No explicit modifiers are on this Magic base. Orb of Alchemy (~{}) upgrades it straight to a 4-mod Rare (~{alch_at_least_1_good_pct:.1}% chance for ≥1 strong T1–T3 mod), saving an Augmentation + Regal + Exalt chain.",
                    rates.format_exalted(alch_cost)
                )
            } else {
                format!(
                    "Current Magic mod(s) have low retention value ({retention_score}/100). Using Regal Orb would permanently carry weak filler onto a 3-mod Rare and still cost an Exalt (~{} total) to reach 4 mods. In PoE 2, Orb of Alchemy (~{}) wipes weak blue mods and rolls 4 fresh Rare mods (~{alch_at_least_1_good_pct:.1}% for ≥1 strong mod, ~{alch_at_least_2_good_pct:.1}% for ≥2).",
                    rates.format_exalted(regal_plus_exalt),
                    rates.format_exalted(alch_cost)
                )
            },
        ),
        _ => unreachable!(),
    };

    Some(StarterUpgradeReport {
        item_stage,
        verdict,
        badge,
        headline,
        rationale,
        retention_score,
        alchemy_match_or_beat_pct: Some(alchemy_beat_pct),
        slam_good_mod_pct: regal_good_pct,
        four_mod_cost_comparison,
        evaluated_mods,
        options,
    })
}

#[allow(clippy::too_many_arguments)]
fn build_rare_two_mod_decision(
    item: &ParsedItem,
    class: ItemPoolClass,
    pool: &[ModGroupDef],
    occupied: &HashSet<String>,
    ilvl: u32,
    open_prefixes: u8,
    open_suffixes: u8,
    build_focus: &str,
    evaluated_mods: Vec<StarterModScore>,
    retention_score: u8,
    anchor_count: usize,
    strong_or_anchor_count: usize,
    dead_count: usize,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Option<StarterUpgradeReport> {
    let mod_count = evaluated_mods.len();
    let (_, _, p_ex_good) = good_hit_probabilities(
        pool,
        occupied,
        ilvl,
        0,
        build_focus,
        open_prefixes > 0,
        open_suffixes > 0,
    );
    let (_, _, p_g_ex_good) = good_hit_probabilities(
        pool,
        occupied,
        ilvl,
        35,
        build_focus,
        open_prefixes > 0,
        open_suffixes > 0,
    );
    let ex_good_pct = round1(p_ex_good * 100.0);
    let g_ex_good_pct = round1(p_g_ex_good * 100.0);

    let ex_cost = resolve_material("Exalted Orb", 1.0, economy, rates).total_price_exalted;
    let g_ex_cost =
        resolve_material("Greater Exalted Orb", 1.0, economy, rates).total_price_exalted;
    let chaos_cost = resolve_material("Chaos Orb", 1.0, economy, rates).total_price_exalted;
    let annul_cost = resolve_material("Orb of Annulment", 1.0, economy, rates).total_price_exalted;
    let whittle_cost = resolve_material("Omen of Whittling", 1.0, economy, rates)
        .total_price_exalted
        + chaos_cost;
    let alch_cost = resolve_material("Orb of Alchemy", 1.0, economy, rates).total_price_exalted;

    let bone_name = desecrated_bone_for_class(class);
    let bone_cost = resolve_material(bone_name, 1.0, economy, rates).total_price_exalted;
    let already_desecrated = item
        .modifiers
        .iter()
        .any(|m| m.kind == ModifierKind::Desecrated);
    let desecrate_3choice_pct = round1((1.0 - (1.0 - p_ex_good).powi(3)) * 100.0);

    // Check if weak mod is strictly the lowest-iLvl target for safe Omen of Whittling
    let can_whittle_dead = if anchor_count >= 1 && dead_count >= 1 && mod_count == 2 {
        let explicit: Vec<&ParsedModifier> = item
            .modifiers
            .iter()
            .filter(|m| {
                !matches!(
                    m.kind,
                    ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
                )
            })
            .collect();
        if explicit.len() == 2 {
            let req0 =
                estimate_existing_mod_ilvl(explicit[0], match_modifier_to_group(explicit[0], pool), ilvl)
                    .unwrap_or(50);
            let req1 =
                estimate_existing_mod_ilvl(explicit[1], match_modifier_to_group(explicit[1], pool), ilvl)
                    .unwrap_or(50);
            (evaluated_mods[0].role == "dead" && !explicit[0].is_fractured && req0 < req1)
                || (evaluated_mods[1].role == "dead" && !explicit[1].is_fractured && req1 < req0)
        } else {
            false
        }
    } else {
        false
    };

    let verdict = if strong_or_anchor_count >= 2
        || (strong_or_anchor_count == 1 && dead_count == 0)
    {
        StarterUpgradeVerdict::RareExaltContinue
    } else if anchor_count >= 1 && dead_count >= 1 {
        if retention_score >= 72 {
            StarterUpgradeVerdict::RareCleanThenSlam
        } else {
            StarterUpgradeVerdict::RareExaltContinue
        }
    } else {
        StarterUpgradeVerdict::RareChaosOrFreshBase
    };

    let mut options: Vec<StarterUpgradeOption> = Vec::new();

    // Option 1: Exalted Orb Slam
    options.push(StarterUpgradeOption {
        id: "exalt".to_string(),
        label: "Exalted Orb Slam (Keep Both & Add 3rd Mod)".to_string(),
        sim_action_id: Some("exalt".to_string()),
        sim_essence_name: None,
        recommended: verdict == StarterUpgradeVerdict::RareExaltContinue,
        cost_exalted: round2(ex_cost),
        cost_label: rates.format_exalted(ex_cost),
        good_outcome_chance_pct: ex_good_pct,
        resulting_state: format!("{}-Mod Rare (preserves {} + adds 1)", mod_count + 1, mod_count),
        pros: "Zero risk to existing Rare mods; cheapest way to build out an open-slot Rare.".to_string(),
        risk_or_tradeoff: if dead_count > 0 {
            "Leaves the existing weak modifier occupying a Rare affix slot.".to_string()
        } else {
            "Rolls across the full open affix pool.".to_string()
        },
    });

    // Option 2: Greater Exalted or Abyssal Desecration when strong 2-mod Rare!
    if ilvl >= 75 && !already_desecrated && bone_cost <= 25.0 {
        options.push(StarterUpgradeOption {
            id: "desecrate".to_string(),
            label: format!("{bone_name} (Well of Souls — Pick 1 of 3)"),
            sim_action_id: Some("desecrate".to_string()),
            sim_essence_name: None,
            recommended: false,
            cost_exalted: round2(bone_cost),
            cost_label: rates.format_exalted(bone_cost),
            good_outcome_chance_pct: desecrate_3choice_pct,
            resulting_state: format!(
                "{}-Mod Rare (preserves {} + 1 unveiled choice of 3)",
                mod_count + 1,
                mod_count
            ),
            pros: "Lets you choose 1 of 3 unveiled modifiers (including exclusive Abyssal mods) without risking current lines.".to_string(),
            risk_or_tradeoff: "Max 1 Desecrated mod per item.".to_string(),
        });
    } else if ilvl >= 55 {
        options.push(StarterUpgradeOption {
            id: "greater_exalt".to_string(),
            label: "Greater Exalted Orb (Pruned iLvl 35+ Slam)".to_string(),
            sim_action_id: Some("greater_exalt".to_string()),
            sim_essence_name: None,
            recommended: false,
            cost_exalted: round2(g_ex_cost),
            cost_label: rates.format_exalted(g_ex_cost),
            good_outcome_chance_pct: g_ex_good_pct,
            resulting_state: format!("{}-Mod Rare (tier-pruned slam)", mod_count + 1),
            pros: format!(
                "Prunes low-level filler below iLvl 35 ({ex_good_pct:.1}% → {g_ex_good_pct:.1}% strong hit odds)."
            ),
            risk_or_tradeoff: "Higher orb cost than standard Exalted Orb.".to_string(),
        });
    }

    // Option 3: Clean weak mod (Whittling or 50/50 Annul) when 1 anchor + 1 dead
    if anchor_count >= 1 && dead_count >= 1 {
        if can_whittle_dead {
            options.push(StarterUpgradeOption {
                id: "whittling".to_string(),
                label: "Omen of Whittling + Chaos (Replace Weakest Mod Safely)".to_string(),
                sim_action_id: Some("omen_whittling".to_string()),
                sim_essence_name: None,
                recommended: verdict == StarterUpgradeVerdict::RareCleanThenSlam && whittle_cost <= 40.0,
                cost_exalted: round2(whittle_cost),
                cost_label: rates.format_exalted(whittle_cost),
                good_outcome_chance_pct: 100.0,
                resulting_state: "2-Mod Rare (100% removes weak lowest-iLvl mod + rolls replacement)".to_string(),
                pros: "100% protects your higher-iLvl anchor while replacing the low-tier dead slot.".to_string(),
                risk_or_tradeoff: format!(
                    "Omen cost (~{}) — only worth it for elite endgame anchors; otherwise just Exalt first.",
                    rates.format_exalted(whittle_cost)
                ),
            });
        }
        options.push(StarterUpgradeOption {
            id: "annul".to_string(),
            label: "Orb of Annulment (50/50 Strip Dead Mod)".to_string(),
            sim_action_id: Some("annul".to_string()),
            sim_essence_name: None,
            recommended: verdict == StarterUpgradeVerdict::RareCleanThenSlam && (!can_whittle_dead || whittle_cost > 40.0),
            cost_exalted: round2(annul_cost),
            cost_label: rates.format_exalted(annul_cost),
            good_outcome_chance_pct: 50.0,
            resulting_state: "1-Mod Clean Anchor Rare (50%) or Bricked Base (50%)".to_string(),
            pros: "Cheap way to isolate an anchor mod into a clean 1-mod Rare base before slamming.".to_string(),
            risk_or_tradeoff: "50% chance to delete your anchor modifier (unless Fractured).".to_string(),
        });
    }

    // Option 4: Chaos Reroll vs Fresh Base + Alchemy
    let special_base = is_special_base(item);
    if special_base {
        options.push(StarterUpgradeOption {
            id: "chaos".to_string(),
            label: "Chaos Orb (Swap 1 Weak Mod on Valuable Base)".to_string(),
            sim_action_id: Some("chaos".to_string()),
            sim_essence_name: None,
            recommended: verdict == StarterUpgradeVerdict::RareChaosOrFreshBase,
            cost_exalted: round2(chaos_cost),
            cost_label: rates.format_exalted(chaos_cost),
            good_outcome_chance_pct: ex_good_pct,
            resulting_state: format!("{mod_count}-Mod Rare (replaces 1 random mod)"),
            pros: "Preserves this high-iLvl / Exceptional base while cycling out weak modifiers.".to_string(),
            risk_or_tradeoff: "Stays at 2 modifiers until you slam Exalted Orbs.".to_string(),
        });
    } else {
        options.push(StarterUpgradeOption {
            id: "fresh_base".to_string(),
            label: "Start Fresh Base + Orb of Alchemy (Skip Exalt Investment)".to_string(),
            sim_action_id: None,
            sim_essence_name: None,
            recommended: verdict == StarterUpgradeVerdict::RareChaosOrFreshBase,
            cost_exalted: round2(alch_cost),
            cost_label: format!("~{} + White/Magic Base", rates.format_exalted(alch_cost)),
            good_outcome_chance_pct: round1(
                alchemy_four_mod_good_distribution(pool, ilvl, build_focus)[1..]
                    .iter()
                    .sum::<f64>()
                    * 100.0,
            ),
            resulting_state: "New 4-Mod Rare (Regal/Alchemy cannot be applied to an already-Rare item)".to_string(),
            pros: "Cheaper and yields 4 fresh mods at once instead of spending 2× Exalted Orbs on weak Rare lines.".to_string(),
            risk_or_tradeoff: "Requires picking up a fresh Normal or Magic base (PoE 2 has no Orb of Scouring).".to_string(),
        });
    }

    options.sort_by_key(|o| !o.recommended);

    let (badge, headline, rationale) = match verdict {
        StarterUpgradeVerdict::RareExaltContinue => (
            "Already Rare (2 Mods) → Slam Exalt / Desecrate".to_string(),
            "Clean 2-Mod Rare Foundation — Build Out With Exalts".to_string(),
            format!(
                "Note: Regal & Alchemy only apply to Magic items — this item is already Rare ({mod_count}/6 mods, Retention {retention_score}/100). Your existing foundation is strong enough to slam Exalted Orbs (~{}, {ex_good_pct:.1}% strong T1–T3 hit chance) or unveil 3 choices via {bone_name}.",
                rates.format_exalted(ex_cost)
            ),
        ),
        StarterUpgradeVerdict::RareCleanThenSlam => (
            "Already Rare (2 Mods) → Clean Weak Mod or Exalt".to_string(),
            "1 Anchor + 1 Dead Mod on 2-Mod Rare".to_string(),
            format!(
                "Note: Regal & Alchemy cannot be used on Rare items. You have 1 high-value anchor paired with 1 weak/dead line (Retention {retention_score}/100). Either isolate the anchor first ({}) or slam cheap Exalted Orbs before investing Omens.",
                if can_whittle_dead {
                    "Omen of Whittling safely targets the lower-iLvl dead mod, or 50/50 Annul on budget"
                } else {
                    "50/50 Annulment on budget, or slam Exalts first"
                }
            ),
        ),
        StarterUpgradeVerdict::RareChaosOrFreshBase => (
            if special_base {
                "Weak 2-Mod Rare → Chaos Reroll Base".to_string()
            } else {
                "Weak 2-Mod Rare → Use Fresh Base + Alchemy".to_string()
            },
            "Do NOT Waste Exalted Orbs on Weak 2-Mod Rare".to_string(),
            format!(
                "This item is already Rare ({mod_count}/6 mods, Retention {retention_score}/100), so Regal & Alchemy cannot be applied directly to it — and spending 2× Exalted Orbs (~{}) just to reach 4 mods on weak lines is negative EV. {}",
                rates.format_exalted(ex_cost * 2.0),
                if special_base {
                    "Because this is an iLvl 82+ / Exceptional base, cycle mods with Chaos Orbs rather than discarding the base."
                } else {
                    "Grab a fresh Normal or Magic base and use Orb of Alchemy (4 fresh mods for a fraction of the cost)."
                }
            ),
        ),
        _ => unreachable!(),
    };

    Some(StarterUpgradeReport {
        item_stage: "rare_2mod".to_string(),
        verdict,
        badge,
        headline,
        rationale,
        retention_score,
        alchemy_match_or_beat_pct: None,
        slam_good_mod_pct: ex_good_pct,
        four_mod_cost_comparison: Some(format!(
            "2× Exalted Orb on this Rare ≈ {} (keeps weak mods) vs Alchemy on fresh base ≈ {}",
            rates.format_exalted(ex_cost * 2.0),
            rates.format_exalted(alch_cost)
        )),
        evaluated_mods,
        options,
    })
}


#[cfg(test)]
mod tests {
    use crate::crafting::{analyze_item_crafting, simulate_craft_step, CraftSimAction};
    use crate::crafting::models::StarterUpgradeVerdict;
    use crate::parser::{parse_poe2_item, ItemRarity};
    use crate::valuation::{CurrencyRates, EconomySnapshot};

    #[test]
    fn strong_two_mod_magic_recommends_preserving_over_alchemy() {
        let raw = r#"Item Class: Body Armours
Rarity: Magic
Resplendent Expert Robe of the Glacier
--------
Energy Shield: 310 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Resplendent" (Tier: 1) }
+112(95-120) to maximum Energy Shield
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance"#;
        let item = parse_poe2_item(raw).expect("valid 2-mod magic chest");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let analysis = analyze_item_crafting(&item, None, &econ, &rates);
        let report = analysis
            .starter_upgrade
            .expect("should produce starter upgrade report");
        assert_eq!(report.item_stage, "magic_2mod");
        assert_ne!(report.verdict, StarterUpgradeVerdict::AlchemyWipe);
        assert!(matches!(
            report.verdict,
            StarterUpgradeVerdict::GreaterEssenceKeep
                | StarterUpgradeVerdict::UpgradedRegalKeep
                | StarterUpgradeVerdict::RegalKeep
        ));
        assert!(report.retention_score >= 80);
    }

    #[test]
    fn weak_two_mod_magic_recommends_alchemy_wipe() {
        let raw = r#"Item Class: Body Armours
Rarity: Magic
Thorny Expert Robe of the Whelpling
--------
Energy Shield: 180
--------
Item Level: 82
--------
{ Prefix Modifier "Thorny" (Tier: 5) }
6 to 9 Physical Thorns damage
{ Suffix Modifier "of the Whelpling" (Tier: 7) }
+9(8-12)% to Fire Resistance"#;
        let item = parse_poe2_item(raw).expect("valid weak 2-mod magic chest");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let analysis = analyze_item_crafting(&item, None, &econ, &rates);
        let report = analysis
            .starter_upgrade
            .expect("should produce starter upgrade report");
        assert_eq!(report.item_stage, "magic_2mod");
        assert_eq!(report.verdict, StarterUpgradeVerdict::AlchemyWipe);
        assert!(report.options[0].recommended);
        assert_eq!(report.options[0].id, "alchemy");

        // Simulator: Regal preserves both weak mods (+1 = 3 mods), Alchemy wipes both and rolls 4 fresh mods!
        let regal_res = simulate_craft_step(
            &item,
            &CraftSimAction {
                action_id: "regal".to_string(),
                essence_name: None,
            },
            1,
            0.0,
            &econ,
            &rates,
        )
        .expect("regal on magic should succeed");
        assert_eq!(regal_res.updated_item.rarity, ItemRarity::Rare);
        assert_eq!(regal_res.outcome.removed_mods.len(), 0);
        assert_eq!(regal_res.updated_item.modifiers.len(), 3);

        let alch_res = simulate_craft_step(
            &item,
            &CraftSimAction {
                action_id: "alchemy".to_string(),
                essence_name: None,
            },
            1,
            0.0,
            &econ,
            &rates,
        )
        .expect("alchemy on magic should wipe and roll 4 mods");
        assert_eq!(alch_res.updated_item.rarity, ItemRarity::Rare);
        assert_eq!(alch_res.outcome.removed_mods.len(), 2);
        assert_eq!(alch_res.updated_item.modifiers.len(), 4);
    }

    #[test]
    fn one_mod_strong_magic_recommends_augment_first() {
        let raw = r#"Item Class: Boots
Rarity: Magic
Expert Greaves of the Glacier
--------
Armour: 180
--------
Item Level: 82
--------
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance"#;
        let item = parse_poe2_item(raw).expect("valid 1-mod magic boots");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let analysis = analyze_item_crafting(&item, None, &econ, &rates);
        let report = analysis
            .starter_upgrade
            .expect("should produce starter upgrade report");
        assert_eq!(report.item_stage, "magic_1mod");
        assert_eq!(report.verdict, StarterUpgradeVerdict::AugmentFirst);
    }

    #[test]
    fn rare_two_mod_handles_strong_and_weak_cases() {
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let strong_rare_raw = r#"Item Class: Boots
Rarity: Rare
Storm Stride
Expert Greaves
--------
Armour: 210
--------
Item Level: 80
--------
{ Prefix Modifier "Hellion's" (Tier: 1) }
35% increased Movement Speed
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+44% to Cold Resistance"#;
        let strong_rare = parse_poe2_item(strong_rare_raw).expect("valid strong 2-mod rare");
        let s_rep = analyze_item_crafting(&strong_rare, None, &econ, &rates)
            .starter_upgrade
            .expect("report for 2-mod rare");
        assert_eq!(s_rep.item_stage, "rare_2mod");
        assert_eq!(s_rep.verdict, StarterUpgradeVerdict::RareExaltContinue);

        let weak_rare_raw = r#"Item Class: Boots
Rarity: Rare
Dull Tread
Expert Greaves
--------
Armour: 180
--------
Item Level: 78
--------
{ Prefix Modifier "Thorny" (Tier: 6) }
4 to 7 Physical Thorns damage
{ Suffix Modifier "of the Whelpling" (Tier: 7) }
+8% to Fire Resistance"#;
        let weak_rare = parse_poe2_item(weak_rare_raw).expect("valid weak 2-mod rare");
        let w_rep = analyze_item_crafting(&weak_rare, None, &econ, &rates)
            .starter_upgrade
            .expect("report for weak 2-mod rare");
        assert_eq!(w_rep.verdict, StarterUpgradeVerdict::RareChaosOrFreshBase);
    }
}
