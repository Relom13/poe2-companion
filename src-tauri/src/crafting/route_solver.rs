use std::collections::HashSet;

use crate::parser::{ItemRarity, ModifierKind, ParsedItem};
use crate::valuation::{CurrencyRates, EconomySnapshot};

use super::mod_pool::{
    build_mod_pool_for_item, classify_item_pool, desecrated_bone_for_class,
    estimate_existing_mod_ilvl, match_modifier_to_group, ModGroupDef,
};
use super::models::{
    CraftRouteMode, CraftingMaterial, CraftingRoute, CraftingRoutePlan, CraftingStep, EaseRating,
    ModSide, PriceSource, RiskLevel,
};

pub fn resolve_material(
    name: &str,
    quantity: f64,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> CraftingMaterial {
    let lower = name.trim().to_ascii_lowercase();

    // 1. Check live poe2scout EconomySnapshot first (covers Omens, Essences, Currency, Runes)
    if let Some(unit) = economy.lookup_price(&lower) {
        if unit > 0.0 && unit.is_finite() {
            return CraftingMaterial {
                name: name.to_string(),
                quantity,
                unit_price_exalted: round2(unit),
                total_price_exalted: round2(unit * quantity),
                price_source: PriceSource::LiveMarket,
            };
        }
    }

    // 2. Check synced CurrencyRates for core orbs
    let rate_unit = match lower.as_str() {
        "exalted orb" => Some(1.0),
        "divine orb" => Some(rates.divine_to_exalted),
        "chaos orb" => Some(rates.chaos_to_exalted),
        "regal orb" => Some(rates.regal_to_exalted),
        "orb of alchemy" => Some(rates.alchemy_to_exalted),
        "orb of annulment" => Some(rates.annul_to_exalted),
        "orb of augmentation" => Some(rates.aug_to_exalted),
        "orb of transmutation" => Some(rates.transmute_to_exalted),
        "vaal orb" => Some(rates.vaal_to_exalted),
        "artificer's orb" => Some(rates.artificer_to_exalted),
        _ => None,
    };
    if let Some(unit) = rate_unit {
        return CraftingMaterial {
            name: name.to_string(),
            quantity,
            unit_price_exalted: round2(unit),
            total_price_exalted: round2(unit * quantity),
            price_source: PriceSource::CurrencyRate,
        };
    }

    // 3. Fallback PoE 2 baseline estimates for Ritual Omens, Greater/Perfect Orbs, Bones & Essences when offline/unsynced
    let div = rates.divine_to_exalted.max(50.0);
    let fallback_unit = if lower == "greater exalted orb" {
        (rates.chaos_to_exalted * 2.5).max(8.0)
    } else if lower == "perfect exalted orb" {
        div * 0.65
    } else if lower == "greater chaos orb" {
        (rates.chaos_to_exalted * 3.5).max(12.0)
    } else if lower == "perfect chaos orb" {
        div * 0.85
    } else if lower == "greater regal orb" {
        (rates.regal_to_exalted * 6.0).max(3.0)
    } else if lower == "perfect regal orb" {
        (rates.chaos_to_exalted * 4.0).max(15.0)
    } else if lower.starts_with("preserved ") {
        (rates.chaos_to_exalted * 3.0).max(10.0)
    } else if lower.contains("omen of light") {
        div * 1.6
    } else if lower.contains("abyssal echoes") {
        div * 0.45
    } else if lower.contains("sinistral necromancy") || lower.contains("dextral necromancy") {
        div * 0.35
    } else if lower.contains("whittling") {
        div * 1.8
    } else if lower.contains("sinistral erasure") || lower.contains("dextral erasure") {
        div * 4.5
    } else if lower.contains("sinistral annulment") || lower.contains("dextral annulment") {
        div * 1.4
    } else if lower.contains("sinistral exaltation") || lower.contains("dextral exaltation") {
        div * 0.22
    } else if lower.contains("greater exaltation") {
        div * 0.15
    } else if lower.contains("coronation") {
        div * 0.10
    } else if lower.contains("omen of corruption") {
        div * 0.55
    } else if lower.contains("crystallisation") {
        div * 0.80
    } else if lower.starts_with("perfect essence") {
        div * 1.15
    } else if lower.starts_with("greater essence") {
        if lower.contains("speed") || lower.contains("sorcery") || lower.contains("ruin") {
            div * 0.45
        } else {
            div * 0.18
        }
    } else if lower.starts_with("essence of") {
        4.0
    } else if lower.contains("fracturing orb") {
        div * 2.5
    } else if lower.contains("soul core") {
        div * 0.35
    } else if lower.contains("catalyst") {
        (rates.chaos_to_exalted * 0.5).max(1.5)
    } else if lower.contains("rune") {
        0.5
    } else {
        1.0
    };

    CraftingMaterial {
        name: name.to_string(),
        quantity,
        unit_price_exalted: round2(fallback_unit),
        total_price_exalted: round2(fallback_unit * quantity),
        price_source: PriceSource::FallbackEstimate,
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn ease_from_probability(prob: f64) -> EaseRating {
    if prob >= 0.99 {
        EaseRating::Deterministic
    } else if prob >= 0.20 {
        EaseRating::Easy
    } else if prob >= 0.08 {
        EaseRating::Moderate
    } else if prob >= 0.025 {
        EaseRating::Hard
    } else {
        EaseRating::VeryHard
    }
}

pub fn occupied_group_ids(item: &ParsedItem, pool: &[ModGroupDef]) -> HashSet<String> {
    let mut set = HashSet::new();
    for m in &item.modifiers {
        if matches!(
            m.kind,
            ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
        ) {
            continue;
        }
        if let Some(g) = match_modifier_to_group(m, pool) {
            set.insert(g.id.clone());
        }
    }
    set
}

pub fn group_weight_with_floor(
    group: &ModGroupDef,
    ilvl: u32,
    min_tier: Option<u32>,
    mod_level_floor: u32,
) -> (u32, usize) {
    let max_unlocked_ilvl = group
        .tiers
        .iter()
        .filter(|t| t.min_ilvl <= ilvl)
        .map(|t| t.min_ilvl)
        .max()
        .unwrap_or(0);
    let effective_floor = mod_level_floor.min(max_unlocked_ilvl);

    let mut sum = 0u32;
    let mut count = 0usize;
    for tier in &group.tiers {
        if tier.min_ilvl <= ilvl
            && tier.min_ilvl >= effective_floor
            && min_tier.map(|mt| tier.tier <= mt).unwrap_or(true)
        {
            sum += tier.weight;
            count += 1;
        }
    }
    (sum, count)
}

pub fn group_weight_for_ilvl(group: &ModGroupDef, ilvl: u32, min_tier: Option<u32>) -> (u32, usize) {
    group_weight_with_floor(group, ilvl, min_tier, 0)
}

pub fn open_pool_weights_with_floor(
    pool: &[ModGroupDef],
    occupied: &HashSet<String>,
    ilvl: u32,
    mod_level_floor: u32,
    desecrated_only: bool,
) -> (u32, u32) {
    let mut prefix_w = 0u32;
    let mut suffix_w = 0u32;
    for g in pool {
        if g.is_desecrated != desecrated_only {
            continue;
        }
        if occupied.contains(&g.id) {
            continue;
        }
        let (w, _) = group_weight_with_floor(g, ilvl, None, mod_level_floor);
        match g.side {
            ModSide::Prefix => prefix_w += w,
            ModSide::Suffix => suffix_w += w,
        }
    }
    (prefix_w, suffix_w)
}

pub fn open_pool_weights(
    pool: &[ModGroupDef],
    occupied: &HashSet<String>,
    ilvl: u32,
) -> (u32, u32) {
    open_pool_weights_with_floor(pool, occupied, ilvl, 0, false)
}

fn essence_tag_pool_weight(
    pool: &[ModGroupDef],
    occupied: &HashSet<String>,
    essence_name: &str,
    ilvl: u32,
    restrict_side: Option<ModSide>,
) -> u32 {
    let mut sum = 0u32;
    for g in pool {
        if occupied.contains(&g.id) {
            continue;
        }
        if let Some(side) = restrict_side {
            if g.side != side {
                continue;
            }
        }
        let matches_ess = g
            .essence_name
            .as_deref()
            .map(|e| e.eq_ignore_ascii_case(essence_name))
            .unwrap_or(false)
            || g.greater_essence_name
                .as_deref()
                .map(|e| e.eq_ignore_ascii_case(essence_name))
                .unwrap_or(false);
        if matches_ess {
            let (w, _) = group_weight_for_ilvl(g, ilvl, None);
            sum += w;
        }
    }
    sum
}

fn route_repeatability(id: &str) -> (bool, Option<String>) {
    if id.starts_with("normal_") {
        (
            false,
            Some(
                "One-shot starter (Normal → Magic/Rare): currency-only average assumes fresh Normal bases. Enter your Base Cost above to multiply per base, or use Monte Carlo for single-item crafting."
                    .to_string(),
            ),
        )
    } else if id.starts_with("magic_") {
        (
            false,
            Some(
                "One-shot upgrade (Magic → Rare / fills Magic slot): currency-only average assumes fresh Magic bases. Continuing on this single item after a miss requires Annul/Chaos/Whittling — check Monte Carlo for true single-item cost."
                    .to_string(),
            ),
        )
    } else if matches!(
        id,
        "rare_omen_exalt"
            | "rare_exalt"
            | "rare_greater_exalt_orb"
            | "rare_perfect_exalt_orb"
            | "rare_greater_exalt"
    ) {
        (
            false,
            Some(
                "Fills an open affix slot (cannot repeat once slots are full): currency-only average excludes Annul/Chaos/Whittling needed to reopen slots — check Monte Carlo for true single-item cost."
                    .to_string(),
            ),
        )
    } else if id.starts_with("desecrate_") {
        (
            false,
            Some(
                "One-shot reveal (max 1 Desecrated mod): retrying on this same item requires Omen of Light + Orb of Annulment between attempts (not included in the 1-try reveal cost)."
                    .to_string(),
            ),
        )
    } else {
        (true, None)
    }
}

#[allow(clippy::too_many_arguments)]
fn build_route(
    id: &str,
    name: &str,
    strategy_tag: &str,
    prob: f64,
    risk_level: RiskLevel,
    risk_note: String,
    steps: Vec<CraftingStep>,
    pros: Vec<String>,
    cons: Vec<String>,
    rates: &CurrencyRates,
) -> CraftingRoute {
    let clamped_prob = prob.clamp(0.0005, 1.0);
    let expected_attempts = 1.0 / clamped_prob;
    let cost_per_attempt: f64 = steps
        .iter()
        .flat_map(|s| s.materials.iter())
        .map(|m| m.total_price_exalted)
        .sum();
    let expected_cost = cost_per_attempt * expected_attempts;
    let (repeatable, retry_note) = route_repeatability(id);

    CraftingRoute {
        id: id.to_string(),
        name: name.to_string(),
        strategy_tag: strategy_tag.to_string(),
        ease: ease_from_probability(clamped_prob),
        risk_level,
        risk_note,
        success_chance_pct: round2(clamped_prob * 100.0),
        expected_attempts: round1(expected_attempts),
        cost_per_attempt_exalted: round2(cost_per_attempt),
        cost_per_attempt_label: rates.format_exalted(cost_per_attempt),
        expected_cost_exalted: round2(expected_cost),
        expected_cost_label: rates.format_exalted(expected_cost),
        repeatable,
        retry_note,
        steps,
        pros,
        cons,
        badges: Vec::new(),
    }
}

fn assign_comparison_badges(routes: &mut [CraftingRoute]) {
    if routes.is_empty() {
        return;
    }
    let cheapest_idx = routes
        .iter()
        .enumerate()
        .min_by(|a, b| {
            a.1.expected_cost_exalted
                .partial_cmp(&b.1.expected_cost_exalted)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i);

    let highest_odds_idx = routes
        .iter()
        .enumerate()
        .max_by(|a, b| {
            a.1.success_chance_pct
                .partial_cmp(&b.1.success_chance_pct)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i);

    let safest_idx = routes
        .iter()
        .enumerate()
        .min_by_key(|(_, r)| match r.risk_level {
            RiskLevel::Safe => 0,
            RiskLevel::Low => 1,
            RiskLevel::Medium => 2,
            RiskLevel::High => 3,
        })
        .map(|(i, _)| i);

    if let Some(i) = cheapest_idx {
        routes[i].badges.push("Cheapest Avg".to_string());
    }
    if let Some(i) = highest_odds_idx {
        if routes[i].success_chance_pct >= 99.0 {
            routes[i].badges.push("Deterministic".to_string());
        } else {
            routes[i].badges.push("Highest Odds".to_string());
        }
    }
    if let Some(i) = safest_idx {
        if matches!(routes[i].risk_level, RiskLevel::Safe | RiskLevel::Low)
            && !routes[i].badges.iter().any(|b| b == "Deterministic")
        {
            routes[i].badges.push("Safest".to_string());
        }
    }
}

fn market_source_label(economy: &EconomySnapshot, rates: &CurrencyRates) -> String {
    if !economy.unit_prices_exalted.is_empty() {
        format!("poe2scout Live ({})", economy.league)
    } else if rates.source != "default" {
        format!("Rates: {} (Omens/Essences estimated)", rates.source)
    } else {
        "Default Estimates (click Sync Economy for live prices)".to_string()
    }
}

/// Computes all viable PoE 2 crafting routes to ADD/ROLL a target modifier group.
pub fn plan_add_routes(
    item: &ParsedItem,
    target_group_id: &str,
    min_tier: Option<u32>,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Result<CraftingRoutePlan, String> {
    let pool = build_mod_pool_for_item(item);
    let target = pool
        .iter()
        .find(|g| g.id == target_group_id)
        .ok_or_else(|| format!("Modifier group `{target_group_id}` not found for this item class."))?;

    let ilvl = item.item_level.unwrap_or(82);
    let mut warnings = Vec::new();

    if item.flags.corrupted {
        return Ok(CraftingRoutePlan {
            mode: CraftRouteMode::Add,
            target_label: target.label.clone(),
            target_side: Some(target.side),
            target_group_id: Some(target.id.clone()),
            min_tier_filter: min_tier,
            available_tiers_in_filter: 0,
            market_source: market_source_label(economy, rates),
            warnings: vec!["This item is Corrupted — currency and Omens cannot modify it.".to_string()],
            routes: Vec::new(),
        });
    }
    if item.flags.mirrored {
        return Ok(CraftingRoutePlan {
            mode: CraftRouteMode::Add,
            target_label: target.label.clone(),
            target_side: Some(target.side),
            target_group_id: Some(target.id.clone()),
            min_tier_filter: min_tier,
            available_tiers_in_filter: 0,
            market_source: market_source_label(economy, rates),
            warnings: vec!["This item is Mirrored — it cannot be modified.".to_string()],
            routes: Vec::new(),
        });
    }
    if matches!(
        item.rarity,
        ItemRarity::Unique | ItemRarity::Currency | ItemRarity::Gem | ItemRarity::Quest
    ) {
        return Ok(CraftingRoutePlan {
            mode: CraftRouteMode::Add,
            target_label: target.label.clone(),
            target_side: Some(target.side),
            target_group_id: Some(target.id.clone()),
            min_tier_filter: min_tier,
            available_tiers_in_filter: 0,
            market_source: market_source_label(economy, rates),
            warnings: vec!["Only Normal, Magic, and Rare equipment can be affix-crafted.".to_string()],
            routes: Vec::new(),
        });
    }

    let occupied = occupied_group_ids(item, &pool);
    let already_on_item = occupied.contains(&target.id);
    if already_on_item {
        warnings.push(
            "This modifier group is already on your item. You must remove it first before re-rolling it."
                .to_string(),
        );
    }

    let (target_weight, available_tiers) = group_weight_for_ilvl(target, ilvl, min_tier);
    if target_weight == 0 || available_tiers == 0 {
        let min_req = target
            .tiers
            .iter()
            .filter(|t| min_tier.map(|mt| t.tier <= mt).unwrap_or(true))
            .map(|t| t.min_ilvl)
            .min()
            .unwrap_or(82);
        warnings.push(format!(
            "Item Level {ilvl} is too low for this tier filter (requires at least iLvl {min_req})."
        ));
        return Ok(CraftingRoutePlan {
            mode: CraftRouteMode::Add,
            target_label: target.label.clone(),
            target_side: Some(target.side),
            target_group_id: Some(target.id.clone()),
            min_tier_filter: min_tier,
            available_tiers_in_filter: 0,
            market_source: market_source_label(economy, rates),
            warnings,
            routes: Vec::new(),
        });
    }

    let (mut open_prefix_w, mut open_suffix_w) = open_pool_weights(&pool, &occupied, ilvl);
    // If already on item (user is previewing re-rolling it), include its own full weight in the pool
    if already_on_item {
        let (full_w, _) = group_weight_for_ilvl(target, ilvl, None);
        match target.side {
            ModSide::Prefix => open_prefix_w += full_w,
            ModSide::Suffix => open_suffix_w += full_w,
        }
    }

    let side_weight = match target.side {
        ModSide::Prefix => open_prefix_w.max(target_weight),
        ModSide::Suffix => open_suffix_w.max(target_weight),
    };
    let both_sides_weight = (open_prefix_w + open_suffix_w).max(side_weight);

    let open_p = item.open_prefixes.unwrap_or(match item.rarity {
        ItemRarity::Normal => 3,
        ItemRarity::Magic => 1,
        _ => 1,
    });
    let open_s = item.open_suffixes.unwrap_or(match item.rarity {
        ItemRarity::Normal => 3,
        ItemRarity::Magic => 1,
        _ => 1,
    });
    let target_side_open = match target.side {
        ModSide::Prefix => open_p > 0,
        ModSide::Suffix => open_s > 0,
    };
    let other_side_open = match target.side {
        ModSide::Prefix => open_s > 0,
        ModSide::Suffix => open_p > 0,
    };

    let side_name = match target.side {
        ModSide::Prefix => "Prefix",
        ModSide::Suffix => "Suffix",
    };
    let omen_prefix_word = match target.side {
        ModSide::Prefix => "Sinistral",
        ModSide::Suffix => "Dextral",
    };

    let mut routes: Vec<CraftingRoute> = Vec::new();

    // Special Endgame Path: Desecrated / Abyssal exclusive modifiers
    if target.is_desecrated {
        if item.rarity != ItemRarity::Rare {
            warnings.push(format!(
                "Abyssal Desecration (Preserved Bones) requires a Rare item — upgrade this {:?} item to Rare first.",
                item.rarity
            ));
            return Ok(CraftingRoutePlan {
                mode: CraftRouteMode::Add,
                target_label: target.label.clone(),
                target_side: Some(target.side),
                target_group_id: Some(target.id.clone()),
                min_tier_filter: min_tier,
                available_tiers_in_filter: available_tiers,
                market_source: market_source_label(economy, rates),
                warnings,
                routes: Vec::new(),
            });
        }
        if item.modifiers.iter().any(|m| m.kind == ModifierKind::Desecrated) {
            warnings.push(
                "This item already has a Desecrated modifier (max 1 per item). Strip it first with Omen of Light + Orb of Annulment."
                    .to_string(),
            );
            return Ok(CraftingRoutePlan {
                mode: CraftRouteMode::Add,
                target_label: target.label.clone(),
                target_side: Some(target.side),
                target_group_id: Some(target.id.clone()),
                min_tier_filter: min_tier,
                available_tiers_in_filter: available_tiers,
                market_source: market_source_label(economy, rates),
                warnings,
                routes: Vec::new(),
            });
        }

        let bone = desecrated_bone_for_class(classify_item_pool(item));
        let (des_p_w, des_s_w) = open_pool_weights_with_floor(&pool, &occupied, ilvl, 0, true);
        let des_side_w = match target.side {
            ModSide::Prefix => des_p_w.max(target_weight),
            ModSide::Suffix => des_s_w.max(target_weight),
        };
        let des_both_w = (des_p_w + des_s_w).max(des_side_w);
        // Desecration reveals 3 choices at the Well of Souls (and can roll from normal + desecrated pool;
        // we model the effective reveal weight cleanly as desecrated side + 35% of standard side pool).
        let eff_side_denom = des_side_w + (side_weight / 3);
        let eff_both_denom = des_both_w + (both_sides_weight / 3);
        let p_single_unrestricted = (target_weight as f64 / eff_both_denom.max(target_weight) as f64).min(1.0);
        let p_single_side = (target_weight as f64 / eff_side_denom.max(target_weight) as f64).min(1.0);
        let p_reveal_3_unrestricted = 1.0 - (1.0 - p_single_unrestricted).powi(3);
        let p_reveal_3_side = 1.0 - (1.0 - p_single_side).powi(3);
        let p_reveal_6_side = 1.0 - (1.0 - p_single_side).powi(6);

        let is_full_6 = !target_side_open && !other_side_open;
        let use_unrestricted_base = other_side_open || is_full_6;
        let can_lock_side = other_side_open || is_full_6;
        let des_risk = if target_side_open {
            RiskLevel::Safe
        } else {
            RiskLevel::Medium
        };
        let omen_necro = format!("Omen of {omen_prefix_word} Necromancy");
        let strip_cost = resolve_material("Omen of Light", 1.0, economy, rates).total_price_exalted
            + resolve_material("Orb of Annulment", 1.0, economy, rates).total_price_exalted;

        // Path 1: Preserved Bone (standard 3-choice Well of Souls reveal)
        let mut bone_route = build_route(
            "desecrate_bone",
            &format!("{bone} (Well of Souls Reveal)"),
            "Abyssal Desecration",
            if use_unrestricted_base { p_reveal_3_unrestricted } else { p_reveal_3_side },
            des_risk,
            if target_side_open {
                "Fills an open slot with a Desecrated mod (pick 1 of 3 choices). Removable later with Omen of Light.".to_string()
            } else {
                format!("No open {side_name} slot — Desecration will overwrite an existing modifier (removable later with Omen of Light).")
            },
            vec![CraftingStep {
                order: 1,
                action: format!("Apply {bone} and reveal at the Well of Souls"),
                materials: vec![resolve_material(bone, 1.0, economy, rates)],
                note: "Choose 1 of 3 unveiled modifiers; can roll exclusive Abyssal/Desecrated endgame mods.".to_string(),
            }],
            vec![
                "3 choices per reveal — far better odds than a single Exalt".to_string(),
                "Reversible later with Omen of Light + Orb of Annulment".to_string(),
            ],
            vec![
                "Only 1 Desecrated modifier can exist on an item at a time".to_string(),
                format!("Includes ~{} per failed reveal for Omen of Light + Annulment retry", rates.format_exalted(strip_cost)),
            ],
            rates,
        );
        let bone_p = if use_unrestricted_base { p_reveal_3_unrestricted } else { p_reveal_3_side }.clamp(0.0005, 1.0);
        let bone_ev = bone_route.cost_per_attempt_exalted / bone_p + (1.0 / bone_p - 1.0) * strip_cost;
        bone_route.expected_cost_exalted = round2(bone_ev);
        bone_route.expected_cost_label = rates.format_exalted(bone_ev);
        routes.push(bone_route);

        // Path 2: Omen of Sinistral/Dextral Necromancy + Preserved Bone
        if can_lock_side {
            let mut necro_route = build_route(
                "desecrate_omen_necro",
                &format!("{omen_necro} + {bone}"),
                "Side-Locked Desecrate",
                p_reveal_3_side,
                des_risk,
                if target_side_open {
                    format!("Guarantees all 3 Well of Souls choices are {side_name}es.")
                } else {
                    format!("Guarantees all 3 Well of Souls choices are {side_name}es, overwriting an existing mod.")
                },
                vec![
                    CraftingStep {
                        order: 1,
                        action: format!("Activate {omen_necro}"),
                        materials: vec![resolve_material(&omen_necro, 1.0, economy, rates)],
                        note: format!("Forces the Desecrated reveal strictly onto the {side_name} pool."),
                    },
                    CraftingStep {
                        order: 2,
                        action: format!("Apply {bone} and reveal at the Well of Souls"),
                        materials: vec![resolve_material(bone, 1.0, economy, rates)],
                        note: format!("Pick 1 of 3 {side_name} choices."),
                    },
                ],
                vec!["Eliminates all opposite-side mods from the 3 choices".to_string()],
                vec![
                    "Adds Necromancy Omen cost per attempt".to_string(),
                    format!("Includes ~{} per failed reveal for Omen of Light + Annulment retry", rates.format_exalted(strip_cost)),
                ],
                rates,
            );
            let necro_p = p_reveal_3_side.clamp(0.0005, 1.0);
            let necro_ev = necro_route.cost_per_attempt_exalted / necro_p + (1.0 / necro_p - 1.0) * strip_cost;
            necro_route.expected_cost_exalted = round2(necro_ev);
            necro_route.expected_cost_label = rates.format_exalted(necro_ev);
            routes.push(necro_route);
        }

        // Path 3: Omen of Abyssal Echoes + (Necromancy) + Preserved Bone (6 total choices!)
        let mut echo_steps = vec![CraftingStep {
            order: 1,
            action: "Activate Omen of Abyssal Echoes".to_string(),
            materials: vec![resolve_material("Omen of Abyssal Echoes", 1.0, economy, rates)],
            note: "Allows rerolling the 3 Well of Souls choices once (6 total choices seen!).".to_string(),
        }];
        if can_lock_side {
            echo_steps.push(CraftingStep {
                order: 2,
                action: format!("Activate {omen_necro}"),
                materials: vec![resolve_material(&omen_necro, 1.0, economy, rates)],
                note: format!("Locks all 6 choices strictly to {side_name}es."),
            });
        }
        echo_steps.push(CraftingStep {
            order: if can_lock_side { 3 } else { 2 },
            action: format!("Apply {bone} and reveal (reroll if miss)"),
            materials: vec![resolve_material(bone, 1.0, economy, rates)],
            note: "Highest single-attempt probability to hit an exclusive Desecrated endgame mod.".to_string(),
        });

        let mut echo_route = build_route(
            "desecrate_abyssal_echoes",
            &format!("Omen of Abyssal Echoes + {bone}"),
            "Double Reveal (6 Choices)",
            p_reveal_6_side,
            des_risk,
            if target_side_open {
                "Sees up to 6 Well of Souls choices in one attempt without touching existing non-desecrated mods.".to_string()
            } else {
                "Sees up to 6 Well of Souls choices in one attempt, overwriting an existing modifier.".to_string()
            },
            echo_steps,
            vec![
                "Highest odds to hit rare Abyssal/Desecrated mods".to_string(),
                "Pairs cleanly with Omen of Light for safe endgame retries".to_string(),
            ],
            vec![
                "Higher upfront Omen cost per reveal".to_string(),
                format!("Includes ~{} per failed reveal for Omen of Light + Annulment retry", rates.format_exalted(strip_cost)),
            ],
            rates,
        );
        let echo_p = p_reveal_6_side.clamp(0.0005, 1.0);
        let echo_ev = echo_route.cost_per_attempt_exalted / echo_p + (1.0 / echo_p - 1.0) * strip_cost;
        echo_route.expected_cost_exalted = round2(echo_ev);
        echo_route.expected_cost_label = rates.format_exalted(echo_ev);
        routes.push(echo_route);

        routes.sort_by(|a, b| {
            a.expected_cost_exalted
                .partial_cmp(&b.expected_cost_exalted)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        assign_comparison_badges(&mut routes);

        return Ok(CraftingRoutePlan {
            mode: CraftRouteMode::Add,
            target_label: target.label.clone(),
            target_side: Some(target.side),
            target_group_id: Some(target.id.clone()),
            min_tier_filter: min_tier,
            available_tiers_in_filter: available_tiers,
            market_source: market_source_label(economy, rates),
            warnings,
            routes,
        });
    }

    match item.rarity {
        ItemRarity::Normal => {
            // Route 1: Transmute → Essence (PoE 2 0.3.0+: Essences upgrade Magic → Rare, not Normal → Magic!)
            if let Some(ref ess_name) = target.essence_name {
                let ess_pool = essence_tag_pool_weight(&pool, &occupied, ess_name, ilvl, None)
                    .max(target_weight);
                let prob = target_weight as f64 / ess_pool as f64;
                let g_ess_name = target.greater_essence_name.as_deref().unwrap_or(ess_name);
                routes.push(build_route(
                    "normal_essence",
                    &format!("Transmutation → {g_ess_name}"),
                    "Essence Starter (0.3.0+)",
                    prob,
                    RiskLevel::Safe,
                    "In PoE 2 0.3.0+, Essences upgrade Magic → Rare. Transmute the Normal base to Magic first, then apply the Essence.".to_string(),
                    vec![
                        CraftingStep {
                            order: 1,
                            action: "Apply Orb of Transmutation".to_string(),
                            materials: vec![resolve_material("Orb of Transmutation", 1.0, economy, rates)],
                            note: "Upgrades Normal → Magic (1 modifier) so an Essence can be applied.".to_string(),
                        },
                        CraftingStep {
                            order: 2,
                            action: format!("Apply {g_ess_name} to the Magic item"),
                            materials: vec![resolve_material(g_ess_name, 1.0, economy, rates)],
                            note: "Upgrades Magic → Rare with a guaranteed tag-matched modifier.".to_string(),
                        },
                    ],
                    vec![
                        "Eliminates all unrelated mod tags from the Essence pool".to_string(),
                        "Follows current PoE 2 0.3.0+ Magic → Rare Essence rules".to_string(),
                    ],
                    vec!["Requires a fresh Normal base if it misses the desired tier".to_string()],
                    rates,
                ));
            }

            // Route 2: Orb of Transmutation + Orb of Augmentation (exact probability)
            let other_side_w = match target.side {
                ModSide::Prefix => open_suffix_w,
                ModSide::Suffix => open_prefix_w,
            };
            let p_trans = target_weight as f64 / both_sides_weight as f64;
            let p_aug_given_other = target_weight as f64 / side_weight as f64;
            let aug_qty = round2(other_side_w as f64 / both_sides_weight as f64);
            let p_combined = p_trans + (other_side_w as f64 / both_sides_weight as f64) * p_aug_given_other;
            routes.push(build_route(
                "normal_transmute_aug",
                "Transmutation + Augmentation",
                "Budget Starter",
                p_combined,
                RiskLevel::Safe,
                "Ultra-cheap Magic crafting start on a Normal base.".to_string(),
                vec![
                    CraftingStep {
                        order: 1,
                        action: "Apply Orb of Transmutation".to_string(),
                        materials: vec![resolve_material("Orb of Transmutation", 1.0, economy, rates)],
                        note: "Upgrades Normal → Magic (1 modifier).".to_string(),
                    },
                    CraftingStep {
                        order: 2,
                        action: "Apply Orb of Augmentation if target side is still open".to_string(),
                        materials: vec![resolve_material("Orb of Augmentation", aug_qty, economy, rates)],
                        note: format!(
                            "Expected {:.0}% of bases roll the opposite side first and use an Augmentation.",
                            aug_qty * 100.0
                        ),
                    },
                ],
                vec!["Cheapest possible currency per attempt".to_string()],
                vec!["Unweighted full pool — needs many Normal bases to hit T1".to_string()],
                rates,
            ));

            // Route 3: Orb of Alchemy (Normal -> 4-mod Rare)
            let p_single_side = target_weight as f64 / side_weight as f64;
            let p_alch = 1.0 - (1.0 - p_single_side).powi(2);
            routes.push(build_route(
                "normal_alchemy",
                "Orb of Alchemy (4-Mod Rare Roll)",
                "Quick Rare",
                p_alch,
                RiskLevel::Low,
                "Rolls 4 random modifiers at once (typically 2 Prefixes + 2 Suffixes).".to_string(),
                vec![CraftingStep {
                    order: 1,
                    action: "Apply Orb of Alchemy".to_string(),
                    materials: vec![resolve_material("Orb of Alchemy", 1.0, economy, rates)],
                    note: "Upgrades Normal → Rare with 4 modifiers (~2 chances on target side).".to_string(),
                }],
                vec!["Two chances to hit target side in 1 click".to_string()],
                vec!["Fills 4 slots immediately, leaving less deterministic control".to_string()],
                rates,
            ));
        }

        ItemRarity::Magic => {
            // Route 1: Greater Essence of <Tag> (Magic -> Rare deterministic tag!)
            if let Some(ref g_ess) = target.greater_essence_name {
                let ess_pool = essence_tag_pool_weight(&pool, &occupied, g_ess, ilvl, None)
                    .max(target_weight);
                let prob = target_weight as f64 / ess_pool as f64;
                routes.push(build_route(
                    "magic_greater_essence",
                    &format!("{g_ess} (Magic → Rare)"),
                    "Greater Essence",
                    prob,
                    RiskLevel::Safe,
                    "Preserves your existing Magic mod(s) and guarantees a tag-matched Rare mod.".to_string(),
                    vec![CraftingStep {
                        order: 1,
                        action: format!("Apply {g_ess} to your Magic item"),
                        materials: vec![resolve_material(g_ess, 1.0, economy, rates)],
                        note: "Upgrades Magic → Rare while locking the new modifier to this Essence's tag pool.".to_string(),
                    }],
                    vec![
                        "Preserves your existing T1/T2 Magic mod(s) safely".to_string(),
                        "Much higher hit rate than a raw Regal Orb".to_string(),
                    ],
                    vec!["Greater Essences cost more upfront than a Regal Orb".to_string()],
                    rates,
                ));
            }

            // Route 2: Augmentation if Magic only has 1 mod and target side is open
            let existing_explicit_count = item
                .modifiers
                .iter()
                .filter(|m| matches!(m.kind, ModifierKind::Prefix | ModifierKind::Suffix | ModifierKind::Explicit))
                .count();
            if existing_explicit_count < 2 && target_side_open {
                let prob = target_weight as f64 / side_weight as f64;
                routes.push(build_route(
                    "magic_augment",
                    "Orb of Augmentation (Open Magic Slot)",
                    "Cheap Magic Slam",
                    prob,
                    RiskLevel::Safe,
                    "Safely fills the open Magic slot without risking your existing mod.".to_string(),
                    vec![CraftingStep {
                        order: 1,
                        action: format!("Apply Orb of Augmentation to roll the open {side_name}"),
                        materials: vec![resolve_material("Orb of Augmentation", 1.0, economy, rates)],
                        note: "Since Magic items hold at most 1 Prefix and 1 Suffix, this is 100% locked to the open side.".to_string(),
                    }],
                    vec![
                        "Virtually free currency cost".to_string(),
                        "Automatically side-locked to the open Magic slot".to_string(),
                    ],
                    vec!["Full unweighted side pool".to_string()],
                    rates,
                ));
            }

            // Route 3: Omen of Sinistral/Dextral Coronation + Regal Orb
            let omen_coronation = format!("Omen of {omen_prefix_word} Coronation");
            let prob_coro = target_weight as f64 / side_weight as f64;
            routes.push(build_route(
                "magic_omen_coronation",
                &format!("{omen_coronation} + Regal Orb"),
                "Omen-Targeted Regal",
                prob_coro,
                RiskLevel::Safe,
                "Preserves existing Magic mods and forces the Regal Orb to add a modifier on the target side.".to_string(),
                vec![
                    CraftingStep {
                        order: 1,
                        action: format!("Activate {omen_coronation} in your inventory"),
                        materials: vec![resolve_material(&omen_coronation, 1.0, economy, rates)],
                        note: format!("Forces the next Regal Orb to add a {side_name}."),
                    },
                    CraftingStep {
                        order: 2,
                        action: "Apply Regal Orb".to_string(),
                        materials: vec![resolve_material("Regal Orb", 1.0, economy, rates)],
                        note: "Upgrades Magic → Rare with a guaranteed target-side roll.".to_string(),
                    },
                ],
                vec![
                    "Guarantees the added mod lands on the desired Prefix/Suffix side".to_string(),
                    "Zero risk to existing Magic modifiers".to_string(),
                ],
                vec!["Adds Omen cost on top of a cheap Regal Orb".to_string()],
                rates,
            ));

            // Route 4: Plain Regal Orb
            let prob_regal = target_weight as f64 / both_sides_weight as f64;
            routes.push(build_route(
                "magic_regal",
                "Regal Orb (Standard Upgrade)",
                "Budget Regal",
                prob_regal,
                RiskLevel::Safe,
                "Preserves existing Magic mods; rolls across both Prefixes and Suffixes.".to_string(),
                vec![CraftingStep {
                    order: 1,
                    action: "Apply Regal Orb".to_string(),
                    materials: vec![resolve_material("Regal Orb", 1.0, economy, rates)],
                    note: "Upgrades Magic → Rare by adding 1 random modifier.".to_string(),
                }],
                vec!["Very cheap per attempt".to_string()],
                vec!["Can roll the wrong side (Prefix vs Suffix)".to_string()],
                rates,
            ));
        }

        ItemRarity::Rare => {
            if target_side_open {
                // Route 1: Omen of Sinistral/Dextral Exaltation + Exalted Orb (only meaningful if OTHER side is also open!)
                if other_side_open {
                    let omen_ex = format!("Omen of {omen_prefix_word} Exaltation");
                    let prob = target_weight as f64 / side_weight as f64;
                    routes.push(build_route(
                        "rare_omen_exalt",
                        &format!("{omen_ex} + Exalted Orb"),
                        "Side-Locked Exalt",
                        prob,
                        RiskLevel::Safe,
                        format!("Preserves all existing mods and forces the Exalted Orb to roll a {side_name}."),
                        vec![
                            CraftingStep {
                                order: 1,
                                action: format!("Activate {omen_ex} in your inventory"),
                                materials: vec![resolve_material(&omen_ex, 1.0, economy, rates)],
                                note: "Prevents wasting the Exalt on the opposite affix side.".to_string(),
                            },
                            CraftingStep {
                                order: 2,
                                action: "Apply Exalted Orb".to_string(),
                                materials: vec![resolve_material("Exalted Orb", 1.0, economy, rates)],
                                note: format!("Adds 1 {side_name} from the open pool."),
                            },
                        ],
                        vec![
                            format!("100% locked to {side_name} pool"),
                            "Zero risk to existing modifiers".to_string(),
                        ],
                        vec!["Costs an extra Ritual Omen per slam".to_string()],
                        rates,
                    ));
                }

                // Route 2: Plain Exalted Orb Slam
                let denom = if other_side_open {
                    both_sides_weight
                } else {
                    side_weight
                };
                let prob_ex = target_weight as f64 / denom as f64;
                routes.push(build_route(
                    "rare_exalt",
                    if other_side_open {
                        "Exalted Orb Slam (Unrestricted)".to_string()
                    } else {
                        format!("Exalted Orb Slam (Auto-Locked to {side_name})")
                    }
                    .as_str(),
                    "Standard Exalt",
                    prob_ex,
                    RiskLevel::Safe,
                    if other_side_open {
                        "Safe — preserves all existing mods, but may roll either Prefix or Suffix.".to_string()
                    } else {
                        format!("Safe & auto-locked — opposite side is full, so Exalted Orb MUST roll a {side_name}!")
                    },
                    vec![CraftingStep {
                        order: 1,
                        action: "Apply Exalted Orb".to_string(),
                        materials: vec![resolve_material("Exalted Orb", 1.0, economy, rates)],
                        note: "Adds 1 new modifier to an open affix slot.".to_string(),
                    }],
                    vec![
                        "Cheapest per-click addition on Rare gear".to_string(),
                        "Never removes existing modifiers".to_string(),
                    ],
                    if other_side_open {
                        vec!["Diluted pool because both Prefix and Suffix slots are open".to_string()]
                    } else {
                        vec!["Still rolls across the full side weight pool".to_string()]
                    },
                    rates,
                ));

                // Route 3b: Greater Exalted Orb (min mod level 35+) & Perfect Exalted Orb (min mod level 50+)
                for (orb_id, orb_name, floor_lvl, tag) in [
                    ("rare_greater_exalt_orb", "Greater Exalted Orb", 35u32, "Tier-Pruned (iLvl 35+)"),
                    ("rare_perfect_exalt_orb", "Perfect Exalted Orb", 50u32, "Endgame Pruned (iLvl 50+)"),
                ] {
                    let (t_w_f, t_cnt_f) = group_weight_with_floor(target, ilvl, min_tier, floor_lvl);
                    if t_w_f > 0 && t_cnt_f > 0 {
                        let (mut fp_w, mut fs_w) =
                            open_pool_weights_with_floor(&pool, &occupied, ilvl, floor_lvl, false);
                        if already_on_item {
                            let (fw, _) = group_weight_with_floor(target, ilvl, None, floor_lvl);
                            match target.side {
                                ModSide::Prefix => fp_w += fw,
                                ModSide::Suffix => fs_w += fw,
                            }
                        }
                        let f_side = match target.side {
                            ModSide::Prefix => fp_w.max(t_w_f),
                            ModSide::Suffix => fs_w.max(t_w_f),
                        };
                        let f_denom = if other_side_open {
                            (fp_w + fs_w).max(f_side)
                        } else {
                            f_side
                        };
                        let prob_f = t_w_f as f64 / f_denom as f64;
                        routes.push(build_route(
                            orb_id,
                            orb_name,
                            tag,
                            prob_f,
                            RiskLevel::Safe,
                            format!(
                                "Safe slam that prunes all low-level tiers below iLvl {floor_lvl}, concentrating weight into higher tiers."
                            ),
                            vec![CraftingStep {
                                order: 1,
                                action: format!("Apply {orb_name}"),
                                materials: vec![resolve_material(orb_name, 1.0, economy, rates)],
                                note: format!(
                                    "Adds 1 modifier guaranteed to have minimum level requirement ≥ {floor_lvl}."
                                ),
                            }],
                            vec![
                                format!("Eliminates low-tier filler rolls (< iLvl {floor_lvl})"),
                                "Higher T1/T2 hit chance per click than standard Exalted Orb".to_string(),
                            ],
                            vec!["Costs more per orb than a standard Exalted Orb".to_string()],
                            rates,
                        ));
                    }
                }

                // Route 3: Omen of Greater Exaltation (when >= 2 total open slots)
                let target_side_open_count = match target.side {
                    ModSide::Prefix => open_p,
                    ModSide::Suffix => open_s,
                };
                if (open_p + open_s) >= 2 {
                    let other_side_w = match target.side {
                        ModSide::Prefix => open_suffix_w,
                        ModSide::Suffix => open_prefix_w,
                    };
                    let p1 = target_weight as f64 / denom as f64;
                    let prob_greater = if target_side_open_count == 1 && other_side_open {
                        // Slam #1 filling the target side with a non-target mod blocks Slam #2 from target side!
                        let p_opp_first = other_side_w as f64 / both_sides_weight as f64;
                        let p2_given_opp = target_weight as f64 / denom.max(target_weight) as f64;
                        (p1 + p_opp_first * p2_given_opp).min(0.95)
                    } else {
                        let p2 = target_weight as f64 / (denom.saturating_sub(target_weight / 2)).max(target_weight) as f64;
                        (1.0 - (1.0 - p1) * (1.0 - p2)).min(0.95)
                    };
                    routes.push(build_route(
                        "rare_greater_exalt",
                        "Omen of Greater Exaltation + Exalted Orb",
                        "Double Slam",
                        prob_greater,
                        RiskLevel::Low,
                        if target_side_open_count == 1 && other_side_open {
                            "Adds 2 mods in one Exalt. Because only 1 target-side slot is open, missing on Slam #1 blocks Slam #2 unless Slam #1 lands on the opposite side.".to_string()
                        } else {
                            "Adds 2 modifiers in one Exalt — higher hit chance, but fills 2 open slots at once.".to_string()
                        },
                        vec![
                            CraftingStep {
                                order: 1,
                                action: "Activate Omen of Greater Exaltation".to_string(),
                                materials: vec![resolve_material("Omen of Greater Exaltation", 1.0, economy, rates)],
                                note: "Next Exalted Orb adds 2 modifiers instead of 1.".to_string(),
                            },
                            CraftingStep {
                                order: 2,
                                action: "Apply Exalted Orb".to_string(),
                                materials: vec![resolve_material("Exalted Orb", 1.0, economy, rates)],
                                note: "Two rolls toward your target modifier (respecting side slot caps).".to_string(),
                            },
                        ],
                        vec!["Improves single-click odds when ≥2 slots are open".to_string()],
                        vec!["Can fill an extra slot with an unwanted filler mod".to_string()],
                        rates,
                    ));
                }
            }

            // Replacement / Slot-Opening Routes on Rare items (essential when side is full, or as Chaos loop!)
            let removable_mods: Vec<_> = item
                .modifiers
                .iter()
                .filter(|m| {
                    !m.is_fractured
                        && matches!(
                            m.kind,
                            ModifierKind::Prefix | ModifierKind::Suffix | ModifierKind::Explicit
                        )
                })
                .collect();

            if !removable_mods.is_empty() {
                let mod_is_on_target_side = |m: &crate::parser::ParsedModifier| -> bool {
                    match (m.kind.clone(), target.side) {
                        (ModifierKind::Prefix, ModSide::Prefix) => true,
                        (ModifierKind::Suffix, ModSide::Suffix) => true,
                        (ModifierKind::Desecrated, ModSide::Prefix) => {
                            !m.tags.iter().any(|t| t == "suffix")
                        }
                        (ModifierKind::Desecrated, ModSide::Suffix) => {
                            m.tags.iter().any(|t| t == "suffix")
                        }
                        (ModifierKind::Explicit, _) => match_modifier_to_group(m, &pool)
                            .map(|g| g.side == target.side)
                            .unwrap_or(false),
                        _ => false,
                    }
                };
                let mod_is_on_opposite_side = |m: &crate::parser::ParsedModifier| -> bool {
                    match (m.kind.clone(), target.side) {
                        (ModifierKind::Prefix, ModSide::Suffix) => true,
                        (ModifierKind::Suffix, ModSide::Prefix) => true,
                        (ModifierKind::Desecrated, ModSide::Suffix) => {
                            !m.tags.iter().any(|t| t == "suffix")
                        }
                        (ModifierKind::Desecrated, ModSide::Prefix) => {
                            m.tags.iter().any(|t| t == "suffix")
                        }
                        (ModifierKind::Explicit, _) => match_modifier_to_group(m, &pool)
                            .map(|g| g.side != target.side)
                            .unwrap_or(false),
                        _ => false,
                    }
                };

                let side_removable = removable_mods
                    .iter()
                    .filter(|m| mod_is_on_target_side(m))
                    .count();

                // Check lowest-iLvl removable mod for Omen of Whittling
                let lowest_ilvl_mod = removable_mods
                    .iter()
                    .map(|m| {
                        let g = match_modifier_to_group(m, &pool);
                        let req = estimate_existing_mod_ilvl(m, g, ilvl).unwrap_or(50);
                        (m, req)
                    })
                    .min_by_key(|(_, req)| *req);

                // Whittling can only roll `target.side` if `target_side_open` OR the lowest-iLvl mod
                // being removed is itself on `target.side` (not on the opposite side while target is full).
                if let Some((low_m, low_req)) = lowest_ilvl_mod {
                    let whittle_can_hit_target_side =
                        target_side_open || !mod_is_on_opposite_side(low_m);
                    if whittle_can_hit_target_side {
                        let low_is_weak = low_m.tier.map(|t| t >= 4).unwrap_or(false)
                            || crate::valuation::archetypes::is_dead_or_filler_mod(
                                &low_m.normalized_text,
                            );
                        let whittle_denom = if !other_side_open && mod_is_on_target_side(low_m) {
                            side_weight
                        } else {
                            both_sides_weight
                        };
                        let prob_whittle = target_weight as f64 / whittle_denom as f64;
                        routes.push(build_route(
                            "rare_omen_whittling",
                            "Omen of Whittling + Chaos Orb",
                            "Lowest-iLvl Reroll",
                            prob_whittle,
                            if low_is_weak { RiskLevel::Safe } else { RiskLevel::Medium },
                            format!(
                                "Targets lowest-iLvl mod (~iLvl {low_req}): \"{}\". {}",
                                low_m.text,
                                if low_is_weak {
                                    "Safely protects your high-iLvl T1/T2 mods!"
                                } else {
                                    "Warning: the lowest-iLvl mod may be a useful stat — verify before clicking!"
                                }
                            ),
                            vec![
                                CraftingStep {
                                    order: 1,
                                    action: "Activate Omen of Whittling".to_string(),
                                    materials: vec![resolve_material("Omen of Whittling", 1.0, economy, rates)],
                                    note: "Forces the Chaos Orb to remove ONLY the lowest item-level modifier.".to_string(),
                                },
                                CraftingStep {
                                    order: 2,
                                    action: "Apply Chaos Orb".to_string(),
                                    materials: vec![resolve_material("Chaos Orb", 1.0, economy, rates)],
                                    note: "Removes that weak mod and rolls a fresh modifier.".to_string(),
                                },
                            ],
                            vec![
                                "Repeatable loop without bricking high-iLvl T1/T2 anchor mods".to_string(),
                                "Shows preview highlight in-game before you click".to_string(),
                            ],
                            vec!["Omen of Whittling is expensive — best reserved for high-value bases".to_string()],
                            rates,
                        ));
                    }
                }

                // Perfect Essence (PoE 2 0.3.0+ Rare replacement: removes 1 random non-fractured mod, adds guaranteed target mod)
                if let Some(ref g_ess) = target.greater_essence_name {
                    let p_ess = g_ess.replacen("Greater Essence", "Perfect Essence", 1);
                    let ess_pool = essence_tag_pool_weight(&pool, &occupied, g_ess, ilvl, None)
                        .max(target_weight);
                    let prob_p_ess = target_weight as f64 / ess_pool as f64;
                    routes.push(build_route(
                        "rare_perfect_essence",
                        &format!("{p_ess} (Replace Random Mod)"),
                        "Perfect Essence (0.3.0+)",
                        prob_p_ess,
                        RiskLevel::Medium,
                        format!(
                            "Removes 1 of {} non-fractured mods at random and guarantees a modifier from this Essence's tag pool.",
                            removable_mods.len()
                        ),
                        vec![CraftingStep {
                            order: 1,
                            action: format!("Apply {p_ess} directly to the Rare item"),
                            materials: vec![resolve_material(&p_ess, 1.0, economy, rates)],
                            note: "PoE 2 0.3.0+ mechanic: replaces 1 random non-fractured mod with a guaranteed Essence-tagged mod.".to_string(),
                        }],
                        vec![
                            "Guaranteed tag-matched mod even on a full Rare item".to_string(),
                            "Can pair with Omen of Crystallisation to protect the opposite side".to_string(),
                        ],
                        vec!["Can remove a good non-fractured mod unless protected with Crystallisation".to_string()],
                        rates,
                    ));

                    // Optional Omen of Sinistral/Dextral Crystallisation protection
                    if side_removable > 0 {
                        let omen_cryst = format!("Omen of {omen_prefix_word} Crystallisation");
                        routes.push(build_route(
                            "rare_perfect_essence_cryst",
                            &format!("{omen_cryst} + {p_ess}"),
                            "Side-Protected Essence",
                            prob_p_ess,
                            RiskLevel::Low,
                            format!(
                                "Forces {p_ess} to remove ONLY a {side_name} while preserving the opposite half 100%."
                            ),
                            vec![
                                CraftingStep {
                                    order: 1,
                                    action: format!("Activate {omen_cryst}"),
                                    materials: vec![resolve_material(&omen_cryst, 1.0, economy, rates)],
                                    note: format!("Protects all opposite-side mods from {p_ess} removal."),
                                },
                                CraftingStep {
                                    order: 2,
                                    action: format!("Apply {p_ess}"),
                                    materials: vec![resolve_material(&p_ess, 1.0, economy, rates)],
                                    note: "Replaces 1 mod on the target side with a guaranteed Essence-tagged mod.".to_string(),
                                },
                            ],
                            vec!["100% protects the finished opposite affix half".to_string()],
                            vec!["High upfront cost (Perfect Essence + Crystallisation Omen)".to_string()],
                            rates,
                        ));
                    }
                }

                // Omen of Sinistral/Dextral Erasure + Chaos Orb (only recommend in Add when target side is FULL)
                if !target_side_open && side_removable > 0 {
                    let omen_erasure = format!("Omen of {omen_prefix_word} Erasure");
                    let prob_erasure = target_weight as f64 / if other_side_open { both_sides_weight } else { side_weight } as f64;
                    routes.push(build_route(
                        "rare_omen_erasure",
                        &format!("{omen_erasure} + Chaos Orb"),
                        "Half-Protected Chaos",
                        prob_erasure,
                        RiskLevel::Low,
                        format!(
                            "Removes ONLY a {side_name} (protects the opposite half 100%) and rolls a new mod."
                        ),
                        vec![
                            CraftingStep {
                                order: 1,
                                action: format!("Activate {omen_erasure}"),
                                materials: vec![resolve_material(&omen_erasure, 1.0, economy, rates)],
                                note: format!("Restricts Chaos Orb removal strictly to {side_name}es."),
                            },
                            CraftingStep {
                                order: 2,
                                action: "Apply Chaos Orb".to_string(),
                                materials: vec![resolve_material("Chaos Orb", 1.0, economy, rates)],
                                note: "Replaces one modifier while keeping the opposite half untouched.".to_string(),
                            },
                        ],
                        vec!["100% protects your finished opposite affix half".to_string()],
                        vec!["Very expensive Ritual Omen — endgame crafting only".to_string()],
                        rates,
                    ));
                }

                // If target side is FULL, offer Targeted Annul + Targeted Exalt 2-step route
                if !target_side_open && side_removable > 0 {
                    let omen_annul = format!("Omen of {omen_prefix_word} Annulment");
                    let prob_step = target_weight as f64 / side_weight as f64;
                    let mut steps = vec![
                        CraftingStep {
                            order: 1,
                            action: format!("Activate {omen_annul} + apply Orb of Annulment"),
                            materials: vec![
                                resolve_material(&omen_annul, 1.0, economy, rates),
                                resolve_material("Orb of Annulment", 1.0, economy, rates),
                            ],
                            note: format!("Opens a {side_name} slot without touching the opposite half."),
                        },
                    ];
                    if other_side_open {
                        let omen_ex = format!("Omen of {omen_prefix_word} Exaltation");
                        steps.push(CraftingStep {
                            order: 2,
                            action: format!("Activate {omen_ex} + apply Exalted Orb"),
                            materials: vec![
                                resolve_material(&omen_ex, 1.0, economy, rates),
                                resolve_material("Exalted Orb", 1.0, economy, rates),
                            ],
                            note: format!("Refills the opened {side_name} slot."),
                        });
                    } else {
                        steps.push(CraftingStep {
                            order: 2,
                            action: "Apply Exalted Orb".to_string(),
                            materials: vec![resolve_material("Exalted Orb", 1.0, economy, rates)],
                            note: format!("Opposite side is full, so Exalted Orb auto-locks to {side_name}."),
                        });
                    }
                    routes.push(build_route(
                        "rare_omen_annul_exalt",
                        &format!("{omen_annul} → Exalt Loop"),
                        "Targeted Strip & Slam",
                        prob_step,
                        RiskLevel::Medium,
                        format!("Opens a {side_name} slot safely (protects opposite half), then slams a new {side_name}."),
                        steps,
                        vec![
                            "Protects the finished opposite affix half".to_string(),
                            "Often cheaper than Erasure when opposite side is full".to_string(),
                        ],
                        vec![format!("Can annul another good {side_name} if you already have one")],
                        rates,
                    ));
                }

                // Baseline Raw Chaos Orb Spam (only viable if target side is open OR at least 1 target-side mod is removable)
                if target_side_open || side_removable > 0 {
                    let p_open_target_side = if target_side_open {
                        1.0
                    } else {
                        side_removable as f64 / removable_mods.len().max(1) as f64
                    };
                    let chaos_denom = if !target_side_open && !other_side_open {
                        side_weight
                    } else {
                        both_sides_weight
                    };
                    let prob_chaos = p_open_target_side * (target_weight as f64 / chaos_denom as f64);
                    routes.push(build_route(
                        "rare_chaos_spam",
                        "Chaos Orb (Raw Replacement)",
                        "Budget Chaos",
                        prob_chaos,
                        RiskLevel::High,
                        format!(
                            "Removes 1 of {} non-fractured mods at random and adds 1 new mod. High risk of bricking good mods!",
                            removable_mods.len()
                        ),
                        vec![CraftingStep {
                            order: 1,
                            action: "Apply Chaos Orb".to_string(),
                            materials: vec![resolve_material("Chaos Orb", 1.0, economy, rates)],
                            note: "In PoE 2, Chaos Orb removes 1 random non-fractured mod and adds 1 new mod.".to_string(),
                        }],
                        vec!["Very cheap per attempt compared to Ritual Omens".to_string()],
                        vec!["Can delete any non-fractured T1/T2 mod on the item".to_string()],
                        rates,
                    ));

                    // Greater / Perfect Chaos Orb (high-tier replacement comparison)
                    for (cid, cname, floor_lvl, ctag) in [
                        ("rare_greater_chaos_orb", "Greater Chaos Orb", 35u32, "Tier-Pruned Chaos (35+)"),
                        ("rare_perfect_chaos_orb", "Perfect Chaos Orb", 50u32, "Endgame Chaos (50+)"),
                    ] {
                        let (tw_f, tc_f) = group_weight_with_floor(target, ilvl, min_tier, floor_lvl);
                        if tw_f > 0 && tc_f > 0 {
                            let (mut fp_w, mut fs_w) =
                                open_pool_weights_with_floor(&pool, &occupied, ilvl, floor_lvl, false);
                            if already_on_item {
                                let (fw, _) = group_weight_with_floor(target, ilvl, None, floor_lvl);
                                match target.side {
                                    ModSide::Prefix => fp_w += fw,
                                    ModSide::Suffix => fs_w += fw,
                                }
                            }
                            let f_side = match target.side {
                                ModSide::Prefix => fp_w.max(tw_f),
                                ModSide::Suffix => fs_w.max(tw_f),
                            };
                            let denom_f = if !target_side_open && !other_side_open {
                                f_side
                            } else {
                                (fp_w + fs_w).max(f_side)
                            };
                            let prob_cf = p_open_target_side * (tw_f as f64 / denom_f as f64);
                            routes.push(build_route(
                                cid,
                                cname,
                                ctag,
                                prob_cf,
                                RiskLevel::High,
                                format!(
                                    "Removes 1 random non-fractured mod and adds a new mod guaranteed ≥ iLvl {floor_lvl}. Best used on a Fractured T1 base!"
                                ),
                                vec![CraftingStep {
                                    order: 1,
                                    action: format!("Apply {cname}"),
                                    materials: vec![resolve_material(cname, 1.0, economy, rates)],
                                    note: format!("Prunes low tiers below iLvl {floor_lvl} on the newly rolled modifier."),
                                }],
                                vec!["Significantly higher T1/T2 odds than standard Chaos Orb".to_string()],
                                vec!["Still removes a random unfractured mod unless paired with an Omen".to_string()],
                                rates,
                            ));
                        }
                    }
                }
            }
        }

        _ => {}
    }

    // Sort by expected cost ascending by default
    routes.sort_by(|a, b| {
        a.expected_cost_exalted
            .partial_cmp(&b.expected_cost_exalted)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    assign_comparison_badges(&mut routes);

    Ok(CraftingRoutePlan {
        mode: CraftRouteMode::Add,
        target_label: target.label.clone(),
        target_side: Some(target.side),
        target_group_id: Some(target.id.clone()),
        min_tier_filter: min_tier,
        available_tiers_in_filter: available_tiers,
        market_source: market_source_label(economy, rates),
        warnings,
        routes,
    })
}

/// Computes all viable PoE 2 crafting routes to REMOVE a specific existing modifier on the item.
pub fn plan_remove_routes(
    item: &ParsedItem,
    existing_mod_id: &str,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Result<CraftingRoutePlan, String> {
    let target_mod = item
        .modifiers
        .iter()
        .find(|m| m.id == existing_mod_id)
        .ok_or_else(|| format!("Modifier `{existing_mod_id}` not found on this item."))?;

    let pool = build_mod_pool_for_item(item);
    let ilvl = item.item_level.unwrap_or(82);

    let target_side = match target_mod.kind {
        ModifierKind::Prefix => Some(ModSide::Prefix),
        ModifierKind::Suffix => Some(ModSide::Suffix),
        ModifierKind::Desecrated => {
            if target_mod.tags.iter().any(|t| t == "suffix") {
                Some(ModSide::Suffix)
            } else if target_mod.tags.iter().any(|t| t == "prefix") {
                Some(ModSide::Prefix)
            } else {
                match_modifier_to_group(target_mod, &pool).map(|g| g.side)
            }
        }
        ModifierKind::Explicit => match_modifier_to_group(target_mod, &pool).map(|g| g.side),
        _ => None,
    };

    if item.flags.corrupted || item.flags.mirrored {
        return Ok(CraftingRoutePlan {
            mode: CraftRouteMode::Remove,
            target_label: target_mod.text.clone(),
            target_side,
            target_group_id: None,
            min_tier_filter: None,
            available_tiers_in_filter: 0,
            market_source: market_source_label(economy, rates),
            warnings: vec!["Corrupted or Mirrored items cannot have modifiers removed.".to_string()],
            routes: Vec::new(),
        });
    }

    if target_mod.is_fractured {
        return Ok(CraftingRoutePlan {
            mode: CraftRouteMode::Remove,
            target_label: target_mod.text.clone(),
            target_side,
            target_group_id: None,
            min_tier_filter: None,
            available_tiers_in_filter: 0,
            market_source: market_source_label(economy, rates),
            warnings: vec![
                "This modifier is Fractured — it is permanently locked and cannot be removed by Annulment, Chaos, or Omens."
                    .to_string(),
            ],
            routes: Vec::new(),
        });
    }

    let removable: Vec<_> = item
        .modifiers
        .iter()
        .filter(|m| {
            !m.is_fractured
                && matches!(
                    m.kind,
                    ModifierKind::Prefix
                        | ModifierKind::Suffix
                        | ModifierKind::Explicit
                        | ModifierKind::Desecrated
                )
        })
        .collect();

    let total_removable = removable.len().max(1);
    let side_removable = if let Some(side) = target_side {
        removable
            .iter()
            .filter(|m| match (m.kind.clone(), side) {
                (ModifierKind::Prefix, ModSide::Prefix) => true,
                (ModifierKind::Suffix, ModSide::Suffix) => true,
                (ModifierKind::Desecrated, s) => {
                    let inferred = if m.tags.iter().any(|t| t == "suffix") {
                        Some(ModSide::Suffix)
                    } else if m.tags.iter().any(|t| t == "prefix") {
                        Some(ModSide::Prefix)
                    } else {
                        match_modifier_to_group(m, &pool).map(|g| g.side)
                    };
                    inferred == Some(s)
                }
                (ModifierKind::Explicit, s) => {
                    match_modifier_to_group(m, &pool).map(|g| g.side) == Some(s)
                }
                _ => false,
            })
            .count()
            .max(1)
    } else {
        total_removable
    };

    // Determine if this mod is the lowest-iLvl removable mod (and count ties!)
    let mut min_ilvl_req = u32::MAX;
    let mut target_ilvl_req = 50u32;
    let mut reqs: Vec<(&str, u32)> = Vec::with_capacity(removable.len());
    for m in &removable {
        let g = match_modifier_to_group(m, &pool);
        let req = estimate_existing_mod_ilvl(m, g, ilvl).unwrap_or(50);
        if req < min_ilvl_req {
            min_ilvl_req = req;
        }
        if m.id == target_mod.id {
            target_ilvl_req = req;
        }
        reqs.push((m.id.as_str(), req));
    }
    let is_lowest_ilvl = target_ilvl_req <= min_ilvl_req;
    let tied_lowest_count = reqs.iter().filter(|(_, r)| *r == min_ilvl_req).count().max(1);

    let mut warnings = Vec::new();
    let mut routes: Vec<CraftingRoute> = Vec::new();

    // 0. Omen of Light + Orb of Annulment (100% deterministic removal of a Desecrated mod!)
    if target_mod.kind == ModifierKind::Desecrated {
        routes.push(build_route(
            "remove_omen_light",
            "Omen of Light + Orb of Annulment",
            "Deterministic Desecrated Strip",
            1.0,
            RiskLevel::Safe,
            "Omen of Light forces Orb of Annulment to remove ONLY the Desecrated modifier — 0% risk to all other affixes!".to_string(),
            vec![
                CraftingStep {
                    order: 1,
                    action: "Activate Omen of Light in your inventory".to_string(),
                    materials: vec![resolve_material("Omen of Light", 1.0, economy, rates)],
                    note: "Locks the next Orb of Annulment strictly onto the Desecrated modifier.".to_string(),
                },
                CraftingStep {
                    order: 2,
                    action: "Apply Orb of Annulment".to_string(),
                    materials: vec![resolve_material("Orb of Annulment", 1.0, economy, rates)],
                    note: "Cleanly strips the Desecrated mod so you can re-Desecrate or Exalt.".to_string(),
                },
            ],
            vec![
                "100% deterministic — zero risk to your non-Desecrated T1/T2 mods".to_string(),
                "Enables safe endgame Desecration retry loops".to_string(),
            ],
            vec!["Omen of Light is a high-value endgame Omen".to_string()],
            rates,
        ));
    }

    // 1. Omen of Whittling + Chaos Orb (100% deterministic only if uniquely lowest iLvl!)
    if item.rarity == ItemRarity::Rare && is_lowest_ilvl {
        let whittle_prob = 1.0 / tied_lowest_count as f64;
        let is_tied = tied_lowest_count > 1;
        if is_tied {
            warnings.push(format!(
                "Omen of Whittling tie warning: {tied_lowest_count} modifiers share the lowest estimated iLvl (~iLvl {target_ilvl_req}). Check the in-game orange highlight before clicking!"
            ));
        }
        routes.push(build_route(
            "remove_whittling",
            "Omen of Whittling + Chaos Orb",
            if is_tied {
                "Tied Lowest-iLvl Removal"
            } else {
                "Deterministic Removal"
            },
            whittle_prob,
            if is_tied {
                RiskLevel::Medium
            } else {
                RiskLevel::Safe
            },
            if is_tied {
                format!(
                    "{tied_lowest_count} mods tie at estimated lowest iLvl (~iLvl {target_ilvl_req}) — {:.0}% chance to highlight this mod. Verify the orange highlight in-game before clicking!",
                    whittle_prob * 100.0
                )
            } else {
                format!(
                    "Estimated lowest-iLvl mod (~iLvl {target_ilvl_req}). Omen of Whittling highlights and removes it with 0% brick risk! (Verify orange highlight in-game before clicking.)"
                )
            },
            vec![
                CraftingStep {
                    order: 1,
                    action: "Activate Omen of Whittling in your inventory".to_string(),
                    materials: vec![resolve_material("Omen of Whittling", 1.0, economy, rates)],
                    note: "Hover the Chaos Orb over your item in-game to confirm this exact mod glows orange.".to_string(),
                },
                CraftingStep {
                    order: 2,
                    action: "Apply Chaos Orb".to_string(),
                    materials: vec![resolve_material("Chaos Orb", 1.0, economy, rates)],
                    note: "Removes the highlighted low-iLvl mod and rolls a fresh replacement.".to_string(),
                },
            ],
            vec![
                if is_tied {
                    "Protects all higher-iLvl mods from being removed".to_string()
                } else {
                    "100% deterministic removal — zero risk of bricking your T1/T2 mods".to_string()
                },
                "Immediately rolls a replacement modifier".to_string(),
            ],
            if is_tied {
                vec![
                    format!("{tied_lowest_count}-way tie at ~iLvl {target_ilvl_req} (verify in-game preview)"),
                    "Expensive Omen — worth it only when protecting valuable anchor mods".to_string(),
                ]
            } else {
                vec!["Expensive Omen — worth it only when protecting valuable anchor mods".to_string()]
            },
            rates,
        ));
    } else if item.rarity == ItemRarity::Rare {
        warnings.push(format!(
            "Omen of Whittling will NOT target this mod first (estimated iLvl req ~{target_ilvl_req}, while another removable mod is lower at ~{min_ilvl_req})."
        ));
    }

    // 2. Omen of Sinistral/Dextral Annulment + Orb of Annulment
    if let Some(side) = target_side {
        let omen_word = match side {
            ModSide::Prefix => "Sinistral",
            ModSide::Suffix => "Dextral",
        };
        let side_label = match side {
            ModSide::Prefix => "Prefix",
            ModSide::Suffix => "Suffix",
        };
        let omen_annul = format!("Omen of {omen_word} Annulment");
        let prob_side = 1.0 / side_removable as f64;
        routes.push(build_route(
            "remove_omen_annul",
            &format!("{omen_annul} + Orb of Annulment"),
            "Side-Locked Annul",
            prob_side,
            if side_removable == 1 {
                RiskLevel::Safe
            } else if side_removable == 2 {
                RiskLevel::Medium
            } else {
                RiskLevel::High
            },
            format!(
                "100% protects the opposite half. 1-in-{side_removable} ({:.0}%) chance to remove this exact {side_label}.",
                prob_side * 100.0
            ),
            vec![
                CraftingStep {
                    order: 1,
                    action: format!("Activate {omen_annul}"),
                    materials: vec![resolve_material(&omen_annul, 1.0, economy, rates)],
                    note: format!("Restricts Annulment strictly to {side_label}es."),
                },
                CraftingStep {
                    order: 2,
                    action: "Apply Orb of Annulment".to_string(),
                    materials: vec![resolve_material("Orb of Annulment", 1.0, economy, rates)],
                    note: "Leaves an open affix slot for a clean Exalted Orb slam afterward.".to_string(),
                },
            ],
            vec![
                "Zero risk to the opposite affix half".to_string(),
                "Leaves an open slot so you control the next Exalt/Omen step".to_string(),
            ],
            if side_removable > 1 {
                vec![format!("Still has a {:.0}% chance to hit a different {side_label}", (1.0 - prob_side) * 100.0)]
            } else {
                vec!["Costs a Ritual Omen".to_string()]
            },
            rates,
        ));

        // 3. Omen of Sinistral/Dextral Erasure + Chaos Orb (Rare only)
        if item.rarity == ItemRarity::Rare {
            let omen_erasure = format!("Omen of {omen_word} Erasure");
            routes.push(build_route(
                "remove_omen_erasure",
                &format!("{omen_erasure} + Chaos Orb"),
                "Side-Locked Replace",
                prob_side,
                if side_removable == 1 {
                    RiskLevel::Safe
                } else {
                    RiskLevel::Medium
                },
                format!(
                    "Removes a {side_label} (1-in-{side_removable}) and rolls a fresh mod while protecting the opposite half."
                ),
                vec![
                    CraftingStep {
                        order: 1,
                        action: format!("Activate {omen_erasure}"),
                        materials: vec![resolve_material(&omen_erasure, 1.0, economy, rates)],
                        note: format!("Forces Chaos Orb to remove only a {side_label}."),
                    },
                    CraftingStep {
                        order: 2,
                        action: "Apply Chaos Orb".to_string(),
                        materials: vec![resolve_material("Chaos Orb", 1.0, economy, rates)],
                        note: "Removes and replaces in one step.".to_string(),
                    },
                ],
                vec!["Protects the opposite half and replaces in 1 step".to_string()],
                vec!["Usually more expensive than Sinistral/Dextral Annulment".to_string()],
                rates,
            ));
        }
    }

    // 4. Raw Orb of Annulment
    let prob_raw = 1.0 / total_removable as f64;
    routes.push(build_route(
        "remove_raw_annul",
        "Orb of Annulment (Raw)",
        "Budget Annul",
        prob_raw,
        if total_removable <= 1 {
            RiskLevel::Safe
        } else {
            RiskLevel::High
        },
        format!(
            "1-in-{total_removable} ({:.0}%) to hit this mod; {:.0}% risk of deleting a different non-fractured mod.",
            prob_raw * 100.0,
            (1.0 - prob_raw) * 100.0
        ),
        vec![CraftingStep {
            order: 1,
            action: "Apply Orb of Annulment".to_string(),
            materials: vec![resolve_material("Orb of Annulment", 1.0, economy, rates)],
            note: "Removes 1 random non-fractured modifier, opening an affix slot.".to_string(),
        }],
        vec!["Much cheaper than Ritual Omens".to_string()],
        vec!["High brick risk on multi-mod items".to_string()],
        rates,
    ));

    // 5. Raw Chaos Orb (Rare only)
    if item.rarity == ItemRarity::Rare {
        routes.push(build_route(
            "remove_raw_chaos",
            "Chaos Orb (Raw Replace)",
            "Cheapest Gamble",
            prob_raw,
            RiskLevel::High,
            format!(
                "1-in-{total_removable} ({:.0}%) to replace this mod; {:.0}% risk of removing another non-fractured mod.",
                prob_raw * 100.0,
                (1.0 - prob_raw) * 100.0
            ),
            vec![CraftingStep {
                order: 1,
                action: "Apply Chaos Orb".to_string(),
                materials: vec![resolve_material("Chaos Orb", 1.0, economy, rates)],
                note: "Cheapest way to gamble replacing a bad mod on mid-tier items.".to_string(),
            }],
            vec!["Lowest upfront cost per click".to_string()],
            vec!["Unprotected — can easily brick good unfractured mods".to_string()],
            rates,
        ));
    }

    routes.sort_by(|a, b| {
        a.expected_cost_exalted
            .partial_cmp(&b.expected_cost_exalted)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    assign_comparison_badges(&mut routes);

    Ok(CraftingRoutePlan {
        mode: CraftRouteMode::Remove,
        target_label: target_mod.text.clone(),
        target_side,
        target_group_id: None,
        min_tier_filter: None,
        available_tiers_in_filter: 0,
        market_source: market_source_label(economy, rates),
        warnings,
        routes,
    })
}
