pub mod mod_pool;
pub mod models;
pub mod monte_carlo;
pub mod polish_advisor;
pub mod recommender;
pub mod route_solver;
pub mod simulator;
pub mod starter_advisor;

pub use mod_pool::{
    get_mod_pool_status, reload_mod_pool, ModGroupDef, ModPoolDataset, ModPoolStatus,
};
pub use models::{
    CraftRouteMode, CraftSimAction, CraftSimResponse, CraftingAnalysis, CraftingRoutePlan,
    IlvlBreakpointReport, MissingIlvlBreakpoint, MonteCarloRequest, MonteCarloResult,
    StarterUpgradeReport, StarterUpgradeVerdict,
};
pub use monte_carlo::run_monte_carlo_craft;
pub use simulator::simulate_craft_step;

use crate::parser::{ItemRarity, ModifierKind, ParsedItem};
use crate::valuation::{analyze_craft_potential_with_economy, CurrencyRates, EconomySnapshot};

use mod_pool::{
    build_mod_pool_for_item, classify_item_pool, item_pool_class_label, match_modifier_to_group,
    DefenceProfile, ItemPoolClass,
};
use models::{CraftingModGroupView, ModAvailability, ModSide};
use recommender::{assess_existing_mods, build_recommendations, detect_item_archetype};
use route_solver::{group_weight_for_ilvl, occupied_group_ids, open_pool_weights};

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Returns the maximum `(prefixes, suffixes)` affix capacity for a PoE 2 item class and rarity.
/// For Normal items, returns the Rare ceiling capacity (`(2, 2)` for Jewels, `(3, 3)` otherwise).
pub fn max_affixes_for_item(class: ItemPoolClass, rarity: &ItemRarity) -> (u8, u8) {
    match rarity {
        ItemRarity::Magic => (1, 1),
        ItemRarity::Normal | ItemRarity::Rare => {
            if class == ItemPoolClass::Jewel {
                (2, 2)
            } else {
                (3, 3)
            }
        }
        _ => (0, 0),
    }
}

/// Runs full offline + market-priced crafting analysis on any parsed PoE 2 item.
pub fn analyze_item_crafting(
    item: &ParsedItem,
    build_focus: Option<&str>,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> CraftingAnalysis {
    let focus_clean = build_focus
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "auto".to_string());
    let class = classify_item_pool(item);
    let def = DefenceProfile::from_item(item);
    let ilvl = item.item_level.unwrap_or(82);

    let (can_craft, craft_block_reason) = if item.flags.corrupted {
        (
            false,
            Some("Corrupted items cannot be modified with crafting currency or Omens.".to_string()),
        )
    } else if item.flags.mirrored {
        (
            false,
            Some("Mirrored items cannot be modified.".to_string()),
        )
    } else if item.flags.unidentified {
        (
            false,
            Some("Unidentified items must be identified before crafting.".to_string()),
        )
    } else if item.flags.sanitised || item.flags.sanctified {
        (
            false,
            Some("Sanctified / locked items cannot be modified with crafting currency.".to_string()),
        )
    } else if matches!(
        item.rarity,
        ItemRarity::Unique | ItemRarity::Currency | ItemRarity::Gem | ItemRarity::Quest
    ) {
        (
            false,
            Some(format!(
                "{:?} items do not support Prefix/Suffix affix crafting.",
                item.rarity
            )),
        )
    } else if class == ItemPoolClass::Unknown {
        (
            false,
            Some(format!(
                "Item class '{}' is not supported by the affix crafting pool yet (e.g., Flasks/Charms are Magic-only).",
                item.item_class
            )),
        )
    } else {
        (true, None)
    };

    let (cap_p, cap_s) = max_affixes_for_item(class, &item.rarity);
    let max_prefixes = item.max_prefixes.unwrap_or(cap_p);
    let max_suffixes = item.max_suffixes.unwrap_or(cap_s);

    let pool = build_mod_pool_for_item(item);
    let (inferred_p, inferred_s) = if item.prefix_count.is_none() || item.suffix_count.is_none() {
        let mut pc = 0u8;
        let mut sc = 0u8;
        for m in &item.modifiers {
            match m.kind {
                ModifierKind::Prefix => pc = pc.saturating_add(1),
                ModifierKind::Suffix => sc = sc.saturating_add(1),
                ModifierKind::Desecrated => {
                    if m.tags.iter().any(|t| t == "suffix") {
                        sc = sc.saturating_add(1);
                    } else {
                        pc = pc.saturating_add(1);
                    }
                }
                ModifierKind::Explicit | ModifierKind::Fractured => {
                    if let Some(g) = match_modifier_to_group(m, &pool) {
                        match g.side {
                            ModSide::Prefix => pc = pc.saturating_add(1),
                            ModSide::Suffix => sc = sc.saturating_add(1),
                        }
                    }
                }
                _ => {}
            }
        }
        (pc, sc)
    } else {
        (
            item.prefix_count.unwrap_or(0),
            item.suffix_count.unwrap_or(0),
        )
    };
    let open_prefixes = item.open_prefixes.unwrap_or(match item.rarity {
        ItemRarity::Normal => max_prefixes,
        _ => max_prefixes.saturating_sub(inferred_p),
    });
    let open_suffixes = item.open_suffixes.unwrap_or(match item.rarity {
        ItemRarity::Normal => max_suffixes,
        _ => max_suffixes.saturating_sub(inferred_s),
    });
    let occupied = occupied_group_ids(item, &pool);
    let (open_prefix_w, open_suffix_w) = open_pool_weights(&pool, &occupied, ilvl);
    let existing_mods = assess_existing_mods(item, &pool);
    let recommendations = if can_craft {
        build_recommendations(item, &pool, &occupied, &existing_mods, &focus_clean, economy, rates)
    } else {
        Vec::new()
    };

    // Build interactive Mod Pool views
    let mut mod_pool: Vec<CraftingModGroupView> = pool
        .iter()
        .map(|g| {
            let matched_existing = item.modifiers.iter().find(|m| {
                !matches!(
                    m.kind,
                    ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
                ) && match_modifier_to_group(m, &pool)
                    .map(|matched| matched.id == g.id)
                    .unwrap_or(false)
            });

            let (any_w, avail_count) = group_weight_for_ilvl(g, ilvl, None);
            let (top_w, _) = group_weight_for_ilvl(g, ilvl, Some(2));
            let best_available_tier = g
                .tiers
                .iter()
                .filter(|t| t.min_ilvl <= ilvl)
                .map(|t| t.tier)
                .min();
            let min_ilvl_required = g.tiers.iter().map(|t| t.min_ilvl).min().unwrap_or(1);

            let side_open = match g.side {
                ModSide::Prefix => open_prefixes > 0,
                ModSide::Suffix => open_suffixes > 0,
            };

            let (availability, blocked_reason) = if matched_existing.is_some() {
                (
                    ModAvailability::AlreadyOnItem,
                    Some("Already present on this item".to_string()),
                )
            } else if avail_count == 0 {
                (
                    ModAvailability::BlockedByIlvl,
                    Some(format!("Requires Item Level {min_ilvl_required}+")),
                )
            } else if item.rarity == ItemRarity::Rare && !side_open {
                (
                    ModAvailability::SlotsFull,
                    Some(format!(
                        "{} slots are full — requires Omen/Annul/Chaos replacement",
                        match g.side {
                            ModSide::Prefix => "Prefix",
                            ModSide::Suffix => "Suffix",
                        }
                    )),
                )
            } else {
                (ModAvailability::Available, None)
            };

            let side_denom = match g.side {
                ModSide::Prefix => open_prefix_w.max(any_w).max(1),
                ModSide::Suffix => open_suffix_w.max(any_w).max(1),
            };
            let any_tier_chance_pct = if availability == ModAvailability::BlockedByIlvl {
                0.0
            } else {
                round2((any_w as f64 / side_denom as f64) * 100.0)
            };
            let top_tier_chance_pct = if availability == ModAvailability::BlockedByIlvl {
                0.0
            } else {
                round2((top_w as f64 / side_denom as f64) * 100.0)
            };

            CraftingModGroupView {
                id: g.id.clone(),
                side: g.side,
                label: g.label.clone(),
                stat_template: g.stat_template.clone(),
                tags: g.tags.clone(),
                tiers: g.tiers.clone(),
                available_tiers_count: avail_count,
                best_available_tier,
                min_ilvl_required,
                essence_name: g.essence_name.clone(),
                greater_essence_name: g.greater_essence_name.clone(),
                availability,
                blocked_reason,
                existing_mod_id: matched_existing.map(|m| m.id.clone()),
                existing_mod_text: matched_existing.map(|m| m.text.clone()),
                existing_tier: matched_existing.and_then(|m| m.tier),
                existing_is_fractured: matched_existing.map(|m| m.is_fractured).unwrap_or(false),
                any_tier_chance_pct,
                top_tier_chance_pct,
                desirability_score: g.base_desirability,
                is_desecrated: g.is_desecrated,
            }
        })
        .collect();

    // Sort mod pool by desirability descending, then side
    mod_pool.sort_by_key(|a| std::cmp::Reverse(a.desirability_score));

    let economy_source = if !economy.unit_prices_exalted.is_empty() {
        format!("poe2scout ({})", economy.league)
    } else if rates.source != "default" {
        rates.source.clone()
    } else {
        "default".to_string()
    };

    let ilvl_report = build_ilvl_breakpoint_report(&pool, ilvl);
    let polish_report = polish_advisor::build_endgame_polish_report(item, economy, rates);
    let starter_upgrade = if can_craft {
        starter_advisor::build_starter_upgrade_report(
            item,
            &pool,
            &occupied,
            open_prefixes,
            open_suffixes,
            &focus_clean,
            economy,
            rates,
        )
    } else {
        None
    };

    CraftingAnalysis {
        can_craft,
        craft_block_reason,
        detected_archetype: detect_item_archetype(item),
        item_class_label: item_pool_class_label(class).to_string(),
        defence_profile: def.label(),
        effective_ilvl: ilvl,
        open_prefixes,
        open_suffixes,
        max_prefixes,
        max_suffixes,
        economy_source,
        economy_updated_at: economy.updated_at.clone().or_else(|| rates.updated_at.clone()),
        divine_to_exalted: rates.divine_to_exalted,
        existing_mods,
        recommendations,
        mod_pool,
        craft_potential: analyze_craft_potential_with_economy(item, Some(rates), Some(economy)),
        starter_upgrade,
        ilvl_report,
        polish_report,
        build_focus: focus_clean,
    }
}

fn build_ilvl_breakpoint_report(
    pool: &[mod_pool::ModGroupDef],
    current_ilvl: u32,
) -> IlvlBreakpointReport {
    let mut total_t1 = 0usize;
    let mut unlocked_t1 = 0usize;
    let mut max_t1_req = 81u32;
    let mut missed: Vec<MissingIlvlBreakpoint> = Vec::new();

    for g in pool {
        if g.base_desirability < 75 {
            continue;
        }
        let Some(t1) = g.tiers.iter().min_by_key(|t| t.tier) else {
            continue;
        };
        total_t1 += 1;
        if t1.min_ilvl > max_t1_req {
            max_t1_req = t1.min_ilvl;
        }
        if current_ilvl >= t1.min_ilvl {
            unlocked_t1 += 1;
        } else {
            missed.push(MissingIlvlBreakpoint {
                mod_group_id: g.id.clone(),
                mod_label: g.label.clone(),
                side: g.side,
                tier_label: format!("T{} ({})", t1.tier, t1.name),
                roll_range: t1.roll_range.clone(),
                required_ilvl: t1.min_ilvl,
                missing_levels: t1.min_ilvl.saturating_sub(current_ilvl),
                desirability_score: g.base_desirability,
            });
        }
    }

    missed.sort_by(|a, b| {
        b.desirability_score
            .cmp(&a.desirability_score)
            .then_with(|| a.missing_levels.cmp(&b.missing_levels))
    });

    let (verdict, headline, detail) = if total_t1 == 0 {
        (
            "unsupported_pool".to_string(),
            format!("No T1 Mod Pool Data Yet (iLvl {current_ilvl})"),
            "Automated T1 iLvl breakpoints and affix pools are not mapped for this item class yet, so no Life/Resistance/Affix suggestions are shown.".to_string(),
        )
    } else if missed.is_empty() {
        (
            "endgame_ready".to_string(),
            format!("Endgame Ready (iLvl {current_ilvl}) — All {total_t1} Key T1 Mods Unlocked"),
            "This base meets the highest T1 item-level breakpoints for its slot. Safe to invest Greater/Perfect orbs and Ritual Omens.".to_string(),
        )
    } else if current_ilvl >= 75 && unlocked_t1 * 2 >= total_t1 {
        let top_miss = &missed[0];
        (
            "partial_t1".to_string(),
            format!(
                "Partial T1 Access (iLvl {current_ilvl}) — Missing {} Key T1 Mod(s)",
                missed.len()
            ),
            format!(
                "Short by +{} iLvl for T1 {} (needs iLvl {}). Fine for budget/mid-tier crafts, but avoid spending expensive Omens if aiming for T1.",
                top_miss.missing_levels, top_miss.mod_label, top_miss.required_ilvl
            ),
        )
    } else {
        (
            "low_ilvl_warning".to_string(),
            format!(
                "Low Base iLvl ({current_ilvl}) — Locked Out of {}/{} Key T1 Mods",
                missed.len(),
                total_t1
            ),
            format!(
                "Do NOT invest expensive Ritual Omens or Perfect Orbs on this base. Farm or buy an iLvl {max_t1_req}+ base first."
            ),
        )
    };

    IlvlBreakpointReport {
        current_ilvl,
        recommended_endgame_ilvl: max_t1_req,
        verdict,
        headline,
        detail,
        unlocked_t1_count: unlocked_t1,
        total_t1_count: total_t1,
        missed_t1_mods: missed.into_iter().take(6).collect(),
    }
}

pub fn plan_crafting_routes(
    item: &ParsedItem,
    mode: CraftRouteMode,
    target_group_id: Option<&str>,
    min_tier: Option<u32>,
    existing_mod_id: Option<&str>,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Result<CraftingRoutePlan, String> {
    match mode {
        CraftRouteMode::Add => {
            let group_id = target_group_id
                .ok_or_else(|| "Missing `targetGroupId` for Add crafting route.".to_string())?;
            route_solver::plan_add_routes(item, group_id, min_tier, economy, rates)
        }
        CraftRouteMode::Remove => {
            let mod_id = existing_mod_id
                .ok_or_else(|| "Missing `existingModId` for Remove crafting route.".to_string())?;
            route_solver::plan_remove_routes(item, mod_id, economy, rates)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_poe2_item;

    #[test]
    fn analyzes_es_chest_and_recommends_inc_es_synergy() {
        let raw = r#"Item Class: Body Armours
Rarity: Rare
Astral Shroud
Expert Robe
--------
Energy Shield: 340 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Resplendent" (Tier: 1) }
+112(95-120) to maximum Energy Shield
{ Prefix Modifier "Thorny" (Tier: 3) }
10 to 15 Physical Thorns damage
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance"#;

        let item = parse_poe2_item(raw).expect("valid chest");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let analysis = analyze_item_crafting(&item, None, &econ, &rates);
        assert!(analysis.can_craft);
        assert_eq!(analysis.defence_profile, "Energy Shield");
        // Should recommend adding % Energy Shield due to Flat ES synergy
        assert!(analysis.recommendations.iter().any(|r| {
            r.kind == models::RecommendationKind::Add
                && r.mod_group_id.as_deref() == Some("inc_es")
        }));
        // Should recommend removing Physical Thorns
        assert!(analysis.recommendations.iter().any(|r| {
            r.kind == models::RecommendationKind::Remove
                && r.mod_label.to_ascii_lowercase().contains("thorns")
        }));
    }

    #[test]
    fn plans_multiple_add_routes_for_movement_speed_on_magic_and_rare_boots() {
        let magic_raw = r#"Item Class: Boots
Rarity: Magic
Cheetah's Expert Greaves
--------
Armour: 180
--------
Item Level: 82
--------
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance"#;
        let magic_boots = parse_poe2_item(magic_raw).expect("valid magic boots");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let plan = plan_crafting_routes(
            &magic_boots,
            CraftRouteMode::Add,
            Some("movement_speed"),
            Some(2),
            None,
            &econ,
            &rates,
        )
        .expect("plan should succeed");

        // Magic boots should include Greater Essence of Speed, Augmentation, Omen Coronation, Regal
        assert!(plan.routes.len() >= 3);
        assert!(plan.routes.iter().any(|r| r.id == "magic_greater_essence"));
        assert!(plan.routes.iter().any(|r| r.id == "magic_omen_coronation"));
        assert!(plan.routes.iter().all(|r| r.success_chance_pct > 0.0 && r.expected_cost_exalted > 0.0));
    }

    #[test]
    fn plans_deterministic_whittling_removal_for_lowest_ilvl_mod() {
        let raw = r#"Item Class: Boots
Rarity: Rare
Tempest Tread
Expert Greaves
--------
Armour: 240
--------
Item Level: 82
--------
{ Prefix Modifier "Tiny" (Tier: 7) }
+14(10-18) to maximum Life
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance
{ Suffix Modifier "of the Volcano" (Tier: 1) }
+42(41-45)% to Fire Resistance"#;
        let boots = parse_poe2_item(raw).expect("valid boots");
        let weak_mod_id = boots.modifiers[0].id.clone();
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let plan = plan_crafting_routes(
            &boots,
            CraftRouteMode::Remove,
            None,
            None,
            Some(&weak_mod_id),
            &econ,
            &rates,
        )
        .expect("removal plan should succeed");

        let whittle = plan
            .routes
            .iter()
            .find(|r| r.id == "remove_whittling")
            .expect("should propose Omen of Whittling");
        assert_eq!(whittle.success_chance_pct, 100.0);
        assert_eq!(whittle.ease, models::EaseRating::Deterministic);
    }

    #[test]
    fn perfect_exalted_boosts_t1_odds_and_desecration_simulator_works_with_omen_of_light() {
        let raw = r#"Item Class: Body Armours
Rarity: Rare
Astral Shroud
Expert Robe
--------
Energy Shield: 340 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Resplendent" (Tier: 1) }
+112(95-120) to maximum Energy Shield
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance"#;
        let chest = parse_poe2_item(raw).expect("valid chest");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        // 1. Perfect Exalted Orb should have strictly higher T1 hit chance than standard Exalted Orb
        let plan = plan_crafting_routes(
            &chest,
            CraftRouteMode::Add,
            Some("inc_es"),
            Some(1),
            None,
            &econ,
            &rates,
        )
        .expect("plan should succeed");
        let std_ex = plan
            .routes
            .iter()
            .find(|r| r.id == "rare_exalt")
            .expect("std exalt");
        let perf_ex = plan
            .routes
            .iter()
            .find(|r| r.id == "rare_perfect_exalt_orb")
            .expect("perfect exalt");
        assert!(perf_ex.success_chance_pct > std_ex.success_chance_pct);

        // 2. Desecration route plan for exclusive Desecrated mod should include Preserved Rib & Abyssal Echoes
        let des_plan = plan_crafting_routes(
            &chest,
            CraftRouteMode::Add,
            Some("desecrated_life_as_es"),
            None,
            None,
            &econ,
            &rates,
        )
        .expect("desecration plan");
        assert!(des_plan.routes.iter().any(|r| r.id == "desecrate_bone"));
        assert!(des_plan.routes.iter().any(|r| r.id == "desecrate_abyssal_echoes"));

        // 3. Multi-step simulator: Desecrate -> Omen of Light Annul -> back to 2 mods!
        let step1 = simulate_craft_step(
            &chest,
            &CraftSimAction {
                action_id: "desecrate".to_string(),
                essence_name: None,
            },
            1,
            0.0,
            &econ,
            &rates,
        )
        .expect("desecrate step");
        assert!(step1
            .updated_item
            .modifiers
            .iter()
            .any(|m| m.kind == ModifierKind::Desecrated));

        let step2 = simulate_craft_step(
            &step1.updated_item,
            &CraftSimAction {
                action_id: "omen_light_annul".to_string(),
                essence_name: None,
            },
            2,
            step1.total_cost_exalted,
            &econ,
            &rates,
        )
        .expect("omen of light strip");
        assert!(!step2
            .updated_item
            .modifiers
            .iter()
            .any(|m| m.kind == ModifierKind::Desecrated));
        assert!(step2.total_cost_exalted > step1.total_cost_exalted);
    }

    #[test]
    fn flags_missing_t1_ilvl_breakpoints_and_runs_multi_mod_monte_carlo() {
        let raw = r#"Item Class: Boots
Rarity: Rare
Mid Boots
Expert Greaves
--------
Armour: 180
--------
Item Level: 79
--------
{ Suffix Modifier "of the Volcano" (Tier: 2) }
+38(36-40)% to Fire Resistance"#;
        let boots = parse_poe2_item(raw).expect("valid boots");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        // 1. iLvl 79 boots should warn that T1 35% Movement Speed (iLvl 82) is missed by +3 levels
        let analysis = analyze_item_crafting(&boots, None, &econ, &rates);
        assert_ne!(analysis.ilvl_report.verdict, "endgame_ready");
        let ms_miss = analysis
            .ilvl_report
            .missed_t1_mods
            .iter()
            .find(|m| m.mod_group_id == "movement_speed")
            .expect("should flag missed T1 movement speed");
        assert_eq!(ms_miss.required_ilvl, 82);
        assert_eq!(ms_miss.missing_levels, 3);

        // 2. Monte Carlo for 2 targets (Movement Speed T1-T3 + Maximum Life Any) should succeed quickly
        let mc = run_monte_carlo_craft(
            &boots,
            &MonteCarloRequest {
                targets: vec![
                    models::MonteCarloTarget {
                        mod_group_id: "movement_speed".to_string(),
                        max_tier: Some(3),
                    },
                    models::MonteCarloTarget {
                        mod_group_id: "max_life".to_string(),
                        max_tier: None,
                    },
                ],
                strategy: "standard".to_string(),
                trials: Some(300),
            },
            &econ,
            &rates,
        )
        .expect("monte carlo should succeed");
        assert_eq!(mc.trials_run, 300);
        assert!(mc.successes > 0);
        assert!(mc.median_cost_exalted > 0.0);
        assert!(mc.p90_cost_exalted >= mc.median_cost_exalted);
        assert_eq!(mc.distribution.len(), 5);
    }

    #[test]
    fn build_focus_es_ci_suppresses_life_and_polish_advisor_suggests_catalysts_and_vaal_checklist() {
        let ring_raw = r#"Item Class: Rings
Rarity: Rare
Loath Loop
Ruby Ring
--------
Item Level: 82
--------
{ Prefix Modifier "Prime" (Tier: 1) }
+110(100-119) to maximum Life
{ Suffix Modifier "of the Inferno" (Tier: 1) }
+44(41-45)% to Fire Resistance"#;
        let ring = parse_poe2_item(ring_raw).expect("valid ring");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let analysis = analyze_item_crafting(&ring, Some("es_ci"), &econ, &rates);
        // ES/CI focus should NOT recommend adding Maximum Life or Chaos Res
        assert!(!analysis.recommendations.iter().any(|r| {
            r.kind == models::RecommendationKind::Add
                && matches!(r.mod_group_id.as_deref(), Some("max_life") | Some("chaos_res"))
        }));
        // Polish advisor should recommend Flesh Catalyst / Xoph's Catalyst and flag pre-Vaal checklist
        assert!(analysis
            .polish_report
            .catalysts
            .iter()
            .any(|c| c.name == "Flesh Catalyst"));
        assert!(!analysis.polish_report.vaal_risk.ready_to_vaal);
        assert!(!analysis.polish_report.vaal_risk.pre_vaal_checklist.is_empty());
    }

    #[test]
    fn staff_lightning_spell_skills_blocks_plus_spell_skills_and_desecrated_no_false_overlap() {
        let staff_raw = r#"Item Class: Staves
Rarity: Magic
Thunderous Sanctified Staff of Torment
--------
Item Level: 80
--------
{ Prefix Modifier "Thunderous" (Tier: 1) }
+5 to Level of all Lightning Spell Skills
{ Suffix Modifier "of Torment" (Tier: 1) }
20% increased Curse Magnitudes"#;
        let staff = parse_poe2_item(staff_raw).expect("valid staff");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();
        let analysis = analyze_item_crafting(&staff, None, &econ, &rates);

        let plus_group = analysis
            .mod_pool
            .iter()
            .find(|g| g.id == "plus_spell_skills")
            .expect("plus_spell_skills present in staff pool");
        assert_eq!(plus_group.side, ModSide::Prefix);
        assert_eq!(plus_group.availability, ModAvailability::AlreadyOnItem);
        assert!(!analysis.recommendations.iter().any(|r| {
            r.kind == models::RecommendationKind::Add
                && r.mod_group_id.as_deref() == Some("plus_spell_skills")
        }));

        // Verify normal Chaos Resistance on a ring does not falsely mark desecrated_ring_chaos_res_attr as owned
        let ring_raw = r#"Item Class: Rings
Rarity: Rare
Storm Band
Iron Ring
--------
Item Level: 82
--------
{ Suffix Modifier "of the Abomination" (Tier: 2) }
+20% to Chaos Resistance"#;
        let ring = parse_poe2_item(ring_raw).expect("valid ring");
        let ring_analysis = analyze_item_crafting(&ring, None, &econ, &rates);
        let chaos = ring_analysis
            .mod_pool
            .iter()
            .find(|g| g.id == "chaos_res")
            .expect("chaos_res in ring pool");
        assert_eq!(chaos.availability, ModAvailability::AlreadyOnItem);
        let desecrated = ring_analysis
            .mod_pool
            .iter()
            .find(|g| g.id == "desecrated_ring_chaos_res_attr")
            .expect("desecrated chaos res in ring pool");
        assert_ne!(desecrated.availability, ModAvailability::AlreadyOnItem);
    }

    #[test]
    fn sceptre_pool_desecration_rarity_whittling_side_and_magic_vaal_guards() {
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        // 1. Sceptre must NOT contain self Spell Damage / self Cast Speed
        let sceptre_raw = r#"Item Class: Sceptres
Rarity: Magic
Ascendant Rattling Sceptre
--------
Quality: +20% (augmented)
Item Level: 82
--------
{ Prefix Modifier "Ascendant" (Tier: 1) }
55% increased Spirit"#;
        let sceptre = parse_poe2_item(sceptre_raw).expect("valid sceptre");
        let sceptre_analysis = analyze_item_crafting(&sceptre, None, &econ, &rates);
        assert!(!sceptre_analysis
            .mod_pool
            .iter()
            .any(|g| matches!(g.id.as_str(), "spell_damage" | "cast_speed" | "spell_crit_chance")));
        // Magic item must NOT be marked ready_to_vaal
        assert!(!sceptre_analysis.polish_report.vaal_risk.ready_to_vaal);

        // 2. Desecrated route must NOT be offered on a Magic item
        let magic_boots_raw = r#"Item Class: Boots
Rarity: Magic
Hellion's Velvet Slippers
--------
Item Level: 82
--------
{ Prefix Modifier "Hellion's" (Tier: 1) }
35% increased Movement Speed"#;
        let magic_boots = parse_poe2_item(magic_boots_raw).expect("valid magic boots");
        let des_plan = route_solver::plan_add_routes(
            &magic_boots,
            "desecrated_socket_effect",
            None,
            &econ,
            &rates,
        )
        .expect("desecrated plan");
        assert!(des_plan.routes.is_empty());
        assert!(!des_plan.warnings.is_empty());

        // 3. Rare with 3/3 Prefixes full and lowest-iLvl mod on Suffix: Whittling cannot free a Prefix!
        let full_prefix_boots_raw = r#"Item Class: Boots
Rarity: Rare
Bramble Stride
Velvet Slippers
--------
Item Level: 82
--------
{ Prefix Modifier "Resplendent" (Tier: 1) }
+65 to maximum Energy Shield
{ Prefix Modifier "Unfaltering" (Tier: 1) }
105% increased Energy Shield
{ Prefix Modifier "Prime" (Tier: 1) }
+125 to maximum Life
{ Suffix Modifier "of the Newt" (Tier: 4) }
5 Life Regeneration per second"#;
        let full_p_boots = parse_poe2_item(full_prefix_boots_raw).expect("valid full-prefix boots");
        let ms_plan =
            route_solver::plan_add_routes(&full_p_boots, "movement_speed", None, &econ, &rates)
                .expect("ms plan");
        assert!(
            !ms_plan.routes.iter().any(|r| r.id == "rare_omen_whittling"),
            "Whittling removes lowest-iLvl Suffix while Prefixes are 3/3 full, so it cannot roll Movement Speed (Prefix)"
        );
    }

    #[test]
    fn trap_pool_uses_weapon_mods_and_trap_skill_levels_without_life_or_res() {
        let raw = r#"Item Class: Traps
Rarity: Magic
Humming Masterwork Trap of Pyrotechnics
--------
Physical Damage: 43-71
Lightning Damage: 1-8 (augmented)
Critical Hit Chance: 10.00%
Attacks per Second: 1.70
--------
Requires: Level 78, 86 Dex, 100 Int
--------
Item Level: 81
--------
Grants Skill: Shrapnel Trap (implicit)
+1 to Trap Limit (implicit)
--------
{ Prefix Modifier "Humming" (Tier: 8) — Damage, Elemental, Lightning }
Adds 1 to 8 Lightning Damage
{ Suffix Modifier "of Pyrotechnics" (Tier: 1) — Gem, Trap }
+5 to Level of all Trap Skills"#;

        let item = parse_poe2_item(raw).expect("valid magic trap");
        assert_eq!(classify_item_pool(&item), mod_pool::ItemPoolClass::Trap);
        assert_eq!(item_pool_class_label(mod_pool::ItemPoolClass::Trap), "Trap");

        let pool = build_mod_pool_for_item(&item);
        assert!(pool.iter().any(|g| g.id == "plus_skill_levels_trap"));
        assert!(pool.iter().any(|g| g.id == "inc_phys_dmg"));
        assert!(!pool.iter().any(|g| g.id.contains("resistance")));
        assert!(!pool.iter().any(|g| g.id == "flat_life"));
    }

    #[test]
    fn whittling_tie_reports_fractional_probability_and_medium_risk() {
        let raw = r#"Item Class: Boots
Rarity: Rare
Tied Step
Expert Greaves
--------
Armour: 240
--------
Item Level: 82
--------
{ Prefix Modifier "Hale" (Tier: 7) }
+14 to maximum Life
{ Suffix Modifier "of the Whelp" (Tier: 8) }
+8% to Fire Resistance
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43% to Cold Resistance"#;
        let boots = parse_poe2_item(raw).expect("valid boots");
        let life_id = boots.modifiers[0].id.clone();
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let plan = plan_crafting_routes(
            &boots,
            CraftRouteMode::Remove,
            None,
            None,
            Some(&life_id),
            &econ,
            &rates,
        )
        .expect("removal plan should succeed");

        let whittle = plan
            .routes
            .iter()
            .find(|r| r.id == "remove_whittling")
            .expect("should propose Omen of Whittling");
        assert!(whittle.success_chance_pct < 100.0);
        assert_eq!(whittle.risk_level, models::RiskLevel::Medium);
        assert!(plan.warnings.iter().any(|w| w.to_ascii_lowercase().contains("tie")));
    }

    #[test]
    fn six_mod_rare_desecration_offers_necromancy_omen_and_medium_risk() {
        let raw = r#"Item Class: Body Armours
Rarity: Rare
Full Shroud
Expert Robe
--------
Energy Shield: 340
--------
Item Level: 82
--------
{ Prefix Modifier "Resplendent" (Tier: 1) }
+112 to maximum Energy Shield
{ Prefix Modifier "Unfaltering" (Tier: 1) }
105% increased Energy Shield
{ Prefix Modifier "Prime" (Tier: 1) }
+165 to maximum Life
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43% to Cold Resistance
{ Suffix Modifier "of the Volcano" (Tier: 1) }
+42% to Fire Resistance
{ Suffix Modifier "of the Tempest" (Tier: 1) }
+43% to Lightning Resistance"#;
        let chest = parse_poe2_item(raw).expect("valid 6/6 chest");
        let econ = EconomySnapshot::default();
        let rates = CurrencyRates::default();

        let plan = plan_crafting_routes(
            &chest,
            CraftRouteMode::Add,
            Some("desecrated_life_as_es"),
            None,
            None,
            &econ,
            &rates,
        )
        .expect("desecration plan on 6/6 rare");

        assert!(plan.routes.iter().any(|r| r.id == "desecrate_omen_necro"));
        let bone = plan
            .routes
            .iter()
            .find(|r| r.id == "desecrate_bone")
            .expect("desecrate_bone route");
        assert_eq!(bone.risk_level, models::RiskLevel::Medium);
    }

    #[test]
    fn rare_jewel_uses_2p_2s_affix_capacity() {
        assert_eq!(
            max_affixes_for_item(ItemPoolClass::Jewel, &ItemRarity::Rare),
            (2, 2)
        );
        assert_eq!(
            max_affixes_for_item(ItemPoolClass::Jewel, &ItemRarity::Magic),
            (1, 1)
        );
        assert_eq!(
            max_affixes_for_item(ItemPoolClass::BodyArmour, &ItemRarity::Rare),
            (3, 3)
        );
    }
}
