use crate::ggg_client::stat_matcher::StatDictionary;
use crate::parser::{ItemRarity, ModifierKind, ParsedItem};
use crate::valuation::base_advisor::{standard_max_sockets, BaseAlertTier, BasePotentialReport};
use crate::valuation::corruption_advisor::CorruptionPotentialReport;

use super::mod_scoring::{
    auto_price_unit_weight, estimate_20q_dps, is_attribute_mod, is_boss_variant_unique,
    is_caster_increased_damage_mod, is_chaos_res_mod, is_damage_as_extra_mod,
    is_dead_or_filler_mod, is_elemental_res_mod, is_exact_breakpoint_mod,
    is_flat_attack_damage_mod, is_local_defence_mod, is_local_weapon_damage_mod,
    is_variant_defining_mod, rare_mod_priority_score, recommended_min_for_mod, score_tablet_mod,
    score_waystone_mod,
};
use super::taxonomy::{
    is_accessory_class, is_armour_class, is_caster_weapon_class, is_jewel_class,
    is_martial_weapon_class, is_special_implicit_base, map_item_class_to_trade_category,
};
use super::{
    AutoPriceMandatoryFilter, AutoPricePlan, AutoPriceWeightEntry, ItemArchetype,
    ModifierFilterPlan, SmartFilterPlan, WeightedResistanceStat,
};

pub fn build_smart_filter_plan(
    item: &ParsedItem,
    stat_dict: &StatDictionary,
    base_potential: Option<&BasePotentialReport>,
    corruption_potential: Option<&CorruptionPotentialReport>,
) -> (ItemArchetype, String, String, SmartFilterPlan) {
    let std_sockets = standard_max_sockets(&item.item_class, &item.name, &item.base_type);
    let has_extra_sockets = std_sockets > 0 && item.sockets_count > std_sockets;
    let has_exceptional_quality = item.quality.unwrap_or(0) > 20 && !item.flags.corrupted;

    // 1. Determine Archetype
    let (archetype, archetype_label, summary_hint) = if item.item_class.eq_ignore_ascii_case("Tablets") {
        (
            ItemArchetype::EndgameTablet,
            "Precursor Tablet".to_string(),
            "Comparing Precursor Tablets across exact tablet type with top reward modifiers."
                .to_string(),
        )
    } else if item.item_class.eq_ignore_ascii_case("Waystones") {
        (
            ItemArchetype::EndgameWaystone,
            format!("Waystone (Tier {})", item.waystone_tier.unwrap_or(1)),
            "Locked exact Waystone Tier base + positive reward / Delirium modifiers."
                .to_string(),
        )
    } else {
        match item.rarity {
            ItemRarity::Normal => {
                if matches!(
                    base_potential.map(|b| &b.tier),
                    Some(BaseAlertTier::ChaseChanceBase)
                ) {
                    (
                        ItemArchetype::NormalChanceBase,
                        "Chase Chance Base".to_string(),
                        "Locked Rarity: Normal + Uncorrupted to price this white Orb of Chance base accurately."
                            .to_string(),
                    )
                } else {
                    (
                        ItemArchetype::NormalCraftingBase,
                        "Normal Crafting Base".to_string(),
                        "Locked Rarity: Normal + Uncorrupted (+ iLvl/Sockets/Quality breakpoints) for PoE 2 crafting base pricing."
                            .to_string(),
                    )
                }
            }
            ItemRarity::Magic => (
                ItemArchetype::MagicCraftingBase,
                "Magic Crafting Base".to_string(),
                "Clean Magic base priced with Rarity: Magic + Uncorrupted + key affix tiers."
                    .to_string(),
            ),
            ItemRarity::Unique => {
                if is_boss_variant_unique(&item.name) {
                    (
                        ItemArchetype::UniqueVariant,
                        "Boss Variant Unique".to_string(),
                        "Auto-selected exact variant modifiers (generic Unique floor does not apply)."
                            .to_string(),
                    )
                } else if item.flags.corrupted {
                    let hint = if corruption_potential
                        .map(|c| !c.already_hit_jackpots.is_empty())
                        .unwrap_or(false)
                    {
                        "Corrupted Unique with jackpot outcome detected — over-cap rolls / enchants / extra sockets auto-enabled."
                    } else {
                        "Corrupted Unique — comparing against corrupted listings."
                    };
                    (
                        ItemArchetype::UniqueCorrupted,
                        "Corrupted Unique".to_string(),
                        hint.to_string(),
                    )
                } else {
                    (
                        ItemArchetype::UniqueClean,
                        "Clean Unique".to_string(),
                        "Comparing against Uncorrupted copies (and top-percentile rolls >= 80% when present)."
                            .to_string(),
                    )
                }
            }
            ItemRarity::Rare => {
                if is_caster_weapon_class(&item.item_class) {
                    (
                        ItemArchetype::RareCasterWeapon,
                        "Rare Caster Weapon / Sceptre".to_string(),
                        "Searching across slot category with exact +Skill Level breakpoints, Spirit, Extra Damage, Spell Damage & Cast Speed."
                            .to_string(),
                    )
                } else if is_martial_weapon_class(&item.item_class) {
                    (
                        ItemArchetype::RareWeapon,
                        "Rare Martial Weapon".to_string(),
                        "Using Equipment DPS filter across weapon category (avoiding duplicate local damage mods) + exact skill/crit breakpoints."
                            .to_string(),
                    )
                } else if is_armour_class(&item.item_class) {
                    (
                        ItemArchetype::RareArmour,
                        "Rare Armour / Off-hand".to_string(),
                        "Searching slot category with Total Defence + Pseudo Elemental Resistances + exact Movement Speed / Spirit breakpoints."
                            .to_string(),
                    )
                } else if is_jewel_class(&item.item_class) {
                    (
                        ItemArchetype::RareJewel,
                        "Rare Jewel".to_string(),
                        "Comparing synergistic Jewel affixes across all Rare Jewels."
                            .to_string(),
                    )
                } else if is_accessory_class(&item.item_class) {
                    (
                        ItemArchetype::RareAccessory,
                        "Rare Jewellery / Belt".to_string(),
                        "Searching slot category with top-tier affixes (+Skills, Spirit, Life/Mana, Attributes, Rarity) + Pseudo Resistances."
                            .to_string(),
                    )
                } else {
                    (
                        ItemArchetype::Other,
                        "Rare Item".to_string(),
                        "Smart filters selected from top-priority modifiers.".to_string(),
                    )
                }
            }
            _ => (
                ItemArchetype::Other,
                format!("{:?} Item", item.rarity),
                "Standard Trade2 lookup.".to_string(),
            ),
        }
    };

    let category_filter = map_item_class_to_trade_category(&item.item_class).map(String::from);
    // Buyers search Rare gear by slot category ("Boots", "Rings") rather than exact base subtype,
    // except for special implicit bases (Breach Ring, Dualstring Bow, Solar Amulet, Sceptres).
    // Also search clipboard Magic equipment by category when name == base_type (e.g. "Sparking Attuned Wand"),
    // except on high-iLvl (>= 78) Magic crafting bases where the exact base matters.
    let prefer_category_over_base = category_filter.is_some()
        && ((item.rarity == ItemRarity::Rare
            && !is_special_implicit_base(&item.base_type)
            && !item.item_class.eq_ignore_ascii_case("Sceptres"))
            || (item.rarity == ItemRarity::Magic
                && item.item_level.unwrap_or(0) < 78
                && item.name.eq_ignore_ascii_case(&item.base_type)
                && !is_special_implicit_base(&item.base_type)));

    // 2. Base & Equipment Filter Recommendations
    let mut rarity_filter: Option<String> = None;
    let mut corrupted_filter: Option<bool> = if item.flags.corrupted {
        Some(true)
    } else {
        None
    };
    let is_unid_unique = item.rarity == ItemRarity::Unique && item.flags.unidentified;
    let use_exact_unique = item.rarity == ItemRarity::Unique && !is_unid_unique;
    if is_unid_unique {
        rarity_filter = Some("unique".to_string());
    }
    let mut min_item_level: Option<u32> = None;
    let mut min_quality: Option<u32> = if has_exceptional_quality {
        item.quality.map(|q| q as u32)
    } else {
        None
    };
    let mut min_rune_sockets: Option<u32> = if has_extra_sockets {
        Some(item.sockets_count as u32)
    } else {
        None
    };

    let mut min_total_dps: Option<f64> = None;
    let mut min_physical_dps: Option<f64> = None;
    let projected_20q_dps = estimate_20q_dps(item);
    let mut min_armour: Option<u32> = None;
    let mut min_evasion: Option<u32> = None;
    let mut min_energy_shield: Option<u32> = None;
    let mut min_spirit: Option<u32> = None;

    match archetype {
        ItemArchetype::NormalChanceBase => {
            rarity_filter = Some("normal".to_string());
            corrupted_filter = Some(false);
            // Orb of Chance in PoE 2 does not require high iLvl — keep min_item_level None unless exceptional.
        }
        ItemArchetype::NormalCraftingBase => {
            rarity_filter = Some("normal".to_string());
            corrupted_filter = Some(item.flags.corrupted);
            if !item.flags.corrupted {
                min_item_level = base_potential.and_then(|b| b.ilvl_breakpoint);
                if has_extra_sockets {
                    min_rune_sockets = Some(item.sockets_count as u32);
                }
                if has_exceptional_quality {
                    min_quality = item.quality.map(|q| q as u32);
                }
            }
        }
        ItemArchetype::MagicCraftingBase => {
            rarity_filter = Some("magic".to_string());
            corrupted_filter = Some(item.flags.corrupted);
            if !item.flags.corrupted {
                min_item_level = base_potential.and_then(|b| b.ilvl_breakpoint);
            }
        }
        ItemArchetype::UniqueClean => {
            corrupted_filter = Some(false);
        }
        ItemArchetype::UniqueCorrupted => {
            corrupted_filter = Some(true);
        }
        ItemArchetype::UniqueVariant => {
            corrupted_filter = if item.flags.corrupted {
                Some(true)
            } else {
                None
            };
            if item.name.eq_ignore_ascii_case("Morior Invictus") && item.sockets_count >= 4 {
                min_rune_sockets = Some(item.sockets_count as u32);
            }
        }
        ItemArchetype::EndgameTablet | ItemArchetype::EndgameWaystone => {
            rarity_filter = None;
            corrupted_filter = None;
        }
        ItemArchetype::RareCasterWeapon => {
            // Sceptres natively grant 100 Spirit; only filter total Spirit when boosted (>= 125)
            // and keep 94% so 150 Spirit filters >= 141 instead of falling into 100 Spirit bases!
            if let Some(sp) = item.defences.spirit {
                if sp >= 125 {
                    min_spirit = Some(((sp as f64) * 0.94).floor() as u32);
                }
            }
        }
        ItemArchetype::RareWeapon => {
            if let Some(total) = item.weapon.total_dps {
                if total > 0.0 {
                    if let Some(pdps) = item.weapon.physical_dps {
                        if pdps >= total * 0.78 {
                            min_physical_dps = Some((pdps * 0.90).floor());
                        } else {
                            min_total_dps = Some((total * 0.90).floor());
                        }
                    } else {
                        min_total_dps = Some((total * 0.90).floor());
                    }
                }
            }
            if let Some(sp) = item.defences.spirit {
                if sp >= 100 {
                    min_spirit = Some(((sp as f64) * 0.90).floor() as u32);
                }
            }
        }
        ItemArchetype::RareArmour => {
            if let Some(es) = item.defences.energy_shield {
                if es >= 60 {
                    min_energy_shield = Some(((es as f64) * 0.88).floor() as u32);
                }
            }
            if let Some(ev) = item.defences.evasion {
                if ev >= 120 {
                    min_evasion = Some(((ev as f64) * 0.88).floor() as u32);
                }
            }
            if let Some(ar) = item.defences.armour {
                if ar >= 120 {
                    min_armour = Some(((ar as f64) * 0.88).floor() as u32);
                }
            }
            if let Some(sp) = item.defences.spirit {
                if sp >= 30 {
                    min_spirit = Some(((sp as f64) * 0.90).floor() as u32);
                }
            }
        }
        _ => {}
    }

    // 3. Pseudo / Weighted Resistance, Attribute, Flat Attack, Extra & Caster Damage Calculation (for Rare items)
    let mut total_elemental_res = 0.0;
    let mut total_chaos_res = 0.0;
    let mut total_attributes = 0.0;
    let mut total_flat_attack_damage = 0.0;
    let mut total_damage_as_extra = 0.0;
    let mut total_caster_increased_damage = 0.0;
    let mut ele_res_mod_count = 0usize;
    let mut attr_mod_count = 0usize;
    let mut strongest_attr_mod: Option<(usize, f64)> = None;
    let mut flat_attack_dmg_mod_count = 0usize;
    let mut strongest_flat_attack_mod: Option<(usize, f64)> = None;
    let mut extra_dmg_mod_count = 0usize;
    let mut strongest_extra_dmg_mod: Option<(usize, f64)> = None;
    let mut caster_inc_dmg_mod_count = 0usize;
    let mut strongest_caster_inc_dmg_mod: Option<(usize, f64)> = None;

    let item_class_lower = item.item_class.to_ascii_lowercase();
    let is_caster_damage_slot = archetype == ItemArchetype::RareCasterWeapon
        || item_class_lower.contains("foci")
        || item_class_lower.contains("focus");

    if item.rarity == ItemRarity::Rare {
        for (idx, m) in item.modifiers.iter().enumerate() {
            if m.kind == ModifierKind::Rune {
                continue;
            }
            if let Some(val) = is_elemental_res_mod(m) {
                total_elemental_res += val;
                ele_res_mod_count += 1;
            } else if let Some(val) = is_chaos_res_mod(m) {
                total_chaos_res += val;
            }
            if let Some(attr) = is_attribute_mod(m) {
                total_attributes += attr;
                attr_mod_count += 1;
                if strongest_attr_mod
                    .map(|(_, best)| attr > best)
                    .unwrap_or(true)
                {
                    strongest_attr_mod = Some((idx, attr));
                }
            }
            if let Some(flat_dmg) = is_flat_attack_damage_mod(m) {
                total_flat_attack_damage += flat_dmg;
                flat_attack_dmg_mod_count += 1;
                if strongest_flat_attack_mod
                    .map(|(_, best)| flat_dmg > best)
                    .unwrap_or(true)
                {
                    strongest_flat_attack_mod = Some((idx, flat_dmg));
                }
            }
            if let Some(extra_dmg) = is_damage_as_extra_mod(m) {
                total_damage_as_extra += extra_dmg;
                extra_dmg_mod_count += 1;
                if strongest_extra_dmg_mod
                    .map(|(_, best)| extra_dmg > best)
                    .unwrap_or(true)
                {
                    strongest_extra_dmg_mod = Some((idx, extra_dmg));
                }
            }
            if is_caster_damage_slot {
                if let Some(caster_inc) = is_caster_increased_damage_mod(m) {
                    total_caster_increased_damage += caster_inc;
                    caster_inc_dmg_mod_count += 1;
                    if strongest_caster_inc_dmg_mod
                        .map(|(_, best)| caster_inc > best)
                        .unwrap_or(true)
                    {
                        strongest_caster_inc_dmg_mod = Some((idx, caster_inc));
                    }
                }
            }
        }
    }
    let strongest_attr_idx = strongest_attr_mod.map(|(idx, _)| idx);
    let strongest_flat_attack_idx = strongest_flat_attack_mod.map(|(idx, _)| idx);
    let strongest_extra_dmg_idx = strongest_extra_dmg_mod.map(|(idx, _)| idx);
    let strongest_caster_inc_dmg_idx = strongest_caster_inc_dmg_mod.map(|(idx, _)| idx);

    // Populate ALL 4 elemental resistance stat IDs from StatDictionary so the weighted fallback
    // matches ANY elemental combination (Fire/Cold/Lightning/All), not just the elements on this item!
    let mut fallback_res_weights: Vec<WeightedResistanceStat> = Vec::new();
    for (tpl, weight) in [
        ("+#% to Fire Resistance", 1.0),
        ("+#% to Cold Resistance", 1.0),
        ("+#% to Lightning Resistance", 1.0),
        ("+#% to all Elemental Resistances", 3.0),
    ] {
        if let Some(entry) = stat_dict.lookup(&ModifierKind::Suffix, tpl) {
            if !fallback_res_weights.iter().any(|x| x.stat_id == entry.id) {
                fallback_res_weights.push(WeightedResistanceStat {
                    stat_id: entry.id.clone(),
                    weight,
                });
            }
        }
    }

    // Resolve official pseudo elemental resistance ID from synced Trade2 StatDictionary if available.
    let pseudo_resistance_stat_id = stat_dict
        .lookup_pseudo("total elemental resistance")
        .map(|e| e.id.clone());

    let use_pseudo_resistances = item.rarity == ItemRarity::Rare
        && total_elemental_res >= 35.0
        && (ele_res_mod_count >= 2 || total_elemental_res >= 40.0)
        && pseudo_resistance_stat_id.is_some();

    let pseudo_resistance_min = if use_pseudo_resistances {
        Some((total_elemental_res * 0.85).floor())
    } else {
        None
    };

    // Resolve official pseudo flat added attack damage ID if available in synced Trade2 StatDictionary.
    let pseudo_flat_attack_damage_stat_id = stat_dict
        .lookup_pseudo("adds # to # damage to attacks")
        .or_else(|| stat_dict.lookup_pseudo("total added damage to attacks"))
        .map(|e| e.id.clone());

    let use_pseudo_flat_attack_damage = item.rarity == ItemRarity::Rare
        && flat_attack_dmg_mod_count >= 2
        && total_flat_attack_damage >= 18.0
        && pseudo_flat_attack_damage_stat_id.is_some();

    let pseudo_flat_attack_damage_min = if use_pseudo_flat_attack_damage {
        Some((total_flat_attack_damage * 0.85).floor())
    } else {
        None
    };

    // When no Trade2 pseudo flat attack damage stat exists, cap auto-selected flat attack damage
    // modifiers to the single strongest roll so 2-3 flat damage mods don't consume all 3 API slots;
    // the full combined flat attack damage is scored locally in similarity_scorer.
    let cap_secondary_flat_attack_mods = item.rarity == ItemRarity::Rare
        && !use_pseudo_flat_attack_damage
        && flat_attack_dmg_mod_count >= 2;

    // Resolve official pseudo total attributes ID if available in synced Trade2 StatDictionary.
    let pseudo_attributes_stat_id = stat_dict
        .lookup_pseudo("total to attributes")
        .map(|e| e.id.clone());

    let use_pseudo_attributes = item.rarity == ItemRarity::Rare
        && attr_mod_count >= 2
        && total_attributes >= 35.0
        && pseudo_attributes_stat_id.is_some();

    let pseudo_attributes_min = if use_pseudo_attributes {
        Some((total_attributes * 0.85).floor())
    } else {
        None
    };

    let cap_secondary_attr_mods = item.rarity == ItemRarity::Rare
        && !use_pseudo_attributes
        && attr_mod_count >= 2;

    let cap_secondary_extra_dmg_mods = item.rarity == ItemRarity::Rare && extra_dmg_mod_count >= 2;

    let cap_secondary_caster_inc_dmg_mods =
        item.rarity == ItemRarity::Rare && is_caster_damage_slot && caster_inc_dmg_mod_count >= 2;

    // 4. Per-Modifier Filter Recommendations
    let active_weapon_dps = min_total_dps.is_some() || min_physical_dps.is_some();
    let active_defence_total =
        min_armour.is_some() || min_evasion.is_some() || min_energy_shield.is_some();
    let active_spirit_total = min_spirit.is_some();
    let is_jewel = archetype == ItemArchetype::RareJewel;
    let is_caster = archetype == ItemArchetype::RareCasterWeapon;

    // Rank Rare candidate mods by priority so we cap non-breakpoint AND filters at Top 4
    let mut rare_candidates: Vec<(usize, u8)> = Vec::new();
    if matches!(
        archetype,
        ItemArchetype::RareWeapon
            | ItemArchetype::RareCasterWeapon
            | ItemArchetype::RareArmour
            | ItemArchetype::RareAccessory
            | ItemArchetype::RareJewel
            | ItemArchetype::Other
    ) {
        for (idx, m) in item.modifiers.iter().enumerate() {
            if m.trade_stat_id.is_none() || m.kind == ModifierKind::Rune {
                continue;
            }
            let is_protected_fractured = m.is_fractured
                && (matches!(m.tier, Some(1 | 2)) || is_exact_breakpoint_mod(m));
            if !is_protected_fractured {
                if archetype == ItemArchetype::RareWeapon
                    && active_weapon_dps
                    && is_local_weapon_damage_mod(m)
                {
                    continue;
                }
                if archetype == ItemArchetype::RareArmour
                    && active_defence_total
                    && is_local_defence_mod(m)
                {
                    continue;
                }
                if active_spirit_total
                    && m.normalized_text.to_ascii_lowercase().contains("to spirit")
                {
                    continue;
                }
                if use_pseudo_resistances && is_elemental_res_mod(m).is_some() {
                    continue;
                }
                if use_pseudo_flat_attack_damage && is_flat_attack_damage_mod(m).is_some() {
                    continue;
                }
                if cap_secondary_flat_attack_mods
                    && is_flat_attack_damage_mod(m).is_some()
                    && strongest_flat_attack_idx != Some(idx)
                {
                    continue;
                }
                if use_pseudo_attributes && is_attribute_mod(m).is_some() {
                    continue;
                }
                if cap_secondary_attr_mods
                    && is_attribute_mod(m).is_some()
                    && strongest_attr_idx != Some(idx)
                {
                    continue;
                }
                if cap_secondary_extra_dmg_mods
                    && is_damage_as_extra_mod(m).is_some()
                    && strongest_extra_dmg_idx != Some(idx)
                {
                    continue;
                }
                if cap_secondary_caster_inc_dmg_mods
                    && is_caster_increased_damage_mod(m).is_some()
                    && strongest_caster_inc_dmg_idx != Some(idx)
                {
                    continue;
                }
            }
            let pscore = rare_mod_priority_score(m, is_jewel, is_caster);
            if pscore > 0 || is_protected_fractured {
                let final_score = if is_protected_fractured {
                    pscore.max(95)
                } else {
                    pscore
                };
                rare_candidates.push((idx, final_score));
            }
        }
        rare_candidates.sort_by_key(|a| std::cmp::Reverse(a.1));
        rare_candidates.truncate(4);
    }

    // Pre-rank Top 3 variant / endgame tablet / waystone modifier indices (strict anon Trade2 budget)
    let mut special_top_candidates: Vec<(usize, u8, Option<f64>, bool, String)> = Vec::new();
    match archetype {
        ItemArchetype::UniqueVariant => {
            for (idx, m) in item.modifiers.iter().enumerate() {
                if m.kind == ModifierKind::Rune {
                    continue;
                }
                if m.is_over_rolled && item.flags.corrupted {
                    let (rec_min, is_bp) = recommended_min_for_mod(m);
                    special_top_candidates.push((idx, 98, rec_min, is_bp, "Vaal Over-Roll".to_string()));
                } else if m.kind == ModifierKind::Enchant && item.flags.corrupted {
                    special_top_candidates.push((idx, 95, None, false, "Vaal Enchant".to_string()));
                } else {
                    let (enable, v_min, v_bp) = is_variant_defining_mod(&item.name, m);
                    if enable {
                        let prio = if v_bp { 96 } else { 90 };
                        let label = if v_bp { "Variant Stat" } else { "Variant Roll" };
                        special_top_candidates.push((idx, prio, v_min, v_bp, label.to_string()));
                    }
                }
            }
            special_top_candidates.sort_by_key(|a| std::cmp::Reverse(a.1));
            special_top_candidates.truncate(3);
        }
        ItemArchetype::EndgameTablet => {
            for (idx, m) in item.modifiers.iter().enumerate() {
                let s = score_tablet_mod(m);
                if s > 0 {
                    let (rec_min, is_bp) = recommended_min_for_mod(m);
                    special_top_candidates.push((idx, s, rec_min, is_bp, "Tablet Reward".to_string()));
                }
            }
            special_top_candidates.sort_by_key(|a| std::cmp::Reverse(a.1));
            special_top_candidates.truncate(3);
        }
        ItemArchetype::EndgameWaystone => {
            for (idx, m) in item.modifiers.iter().enumerate() {
                let s = score_waystone_mod(m);
                if s > 0 {
                    let (rec_min, is_bp) = recommended_min_for_mod(m);
                    special_top_candidates.push((idx, s, rec_min, is_bp, "Map Reward".to_string()));
                }
            }
            special_top_candidates.sort_by_key(|a| std::cmp::Reverse(a.1));
            special_top_candidates.truncate(3);
        }
        _ => {}
    }

    let mut modifier_plans = Vec::with_capacity(item.modifiers.len());
    for (idx, m) in item.modifiers.iter().enumerate() {
        let (mut rec_min, mut is_bp) = recommended_min_for_mod(m);
        let can_filter = m.trade_stat_id.is_some();

        let mut enabled = false;
        let mut priority: u8 = 0;
        let mut reason: Option<String> = None;
        let mut excluded_reason: Option<String> = None;

        let is_protected_fractured = m.is_fractured
            && (matches!(m.tier, Some(1 | 2)) || is_exact_breakpoint_mod(m));

        if m.kind == ModifierKind::Rune {
            excluded_reason = Some("Rune (replaceable)".to_string());
        } else if !is_protected_fractured
            && archetype == ItemArchetype::RareWeapon
            && active_weapon_dps
            && is_local_weapon_damage_mod(m)
        {
            excluded_reason = Some("In DPS".to_string());
        } else if !is_protected_fractured
            && archetype == ItemArchetype::RareArmour
            && active_defence_total
            && is_local_defence_mod(m)
        {
            excluded_reason = Some("In Total Def".to_string());
        } else if !is_protected_fractured
            && active_spirit_total
            && m.normalized_text.to_ascii_lowercase().contains("to spirit")
        {
            excluded_reason = Some("In Total Spirit".to_string());
        } else if !is_protected_fractured
            && use_pseudo_resistances
            && is_elemental_res_mod(m).is_some()
        {
            excluded_reason = Some("In Pseudo Res".to_string());
        } else if !is_protected_fractured
            && use_pseudo_flat_attack_damage
            && is_flat_attack_damage_mod(m).is_some()
        {
            excluded_reason = Some("In Pseudo Flat Dmg".to_string());
        } else if !is_protected_fractured
            && cap_secondary_flat_attack_mods
            && is_flat_attack_damage_mod(m).is_some()
            && strongest_flat_attack_idx != Some(idx)
        {
            excluded_reason = Some("In Local Flat Dmg".to_string());
        } else if !is_protected_fractured
            && use_pseudo_attributes
            && is_attribute_mod(m).is_some()
        {
            excluded_reason = Some("In Pseudo Attr".to_string());
        } else if !is_protected_fractured
            && cap_secondary_attr_mods
            && is_attribute_mod(m).is_some()
            && strongest_attr_idx != Some(idx)
        {
            excluded_reason = Some("In Local Attr".to_string());
        } else if !is_protected_fractured
            && cap_secondary_extra_dmg_mods
            && is_damage_as_extra_mod(m).is_some()
            && strongest_extra_dmg_idx != Some(idx)
        {
            excluded_reason = Some("In Local Extra Dmg".to_string());
        } else if !is_protected_fractured
            && cap_secondary_caster_inc_dmg_mods
            && is_caster_increased_damage_mod(m).is_some()
            && strongest_caster_inc_dmg_idx != Some(idx)
        {
            excluded_reason = Some("In Local Spell Dmg".to_string());
        } else if matches!(
            archetype,
            ItemArchetype::UniqueVariant | ItemArchetype::EndgameTablet | ItemArchetype::EndgameWaystone
        ) {
            if let Some((_, prio, s_min, s_bp, s_reason)) = special_top_candidates
                .iter()
                .find(|(c_idx, _, _, _, _)| *c_idx == idx)
            {
                rec_min = *s_min;
                is_bp = *s_bp;
                priority = *prio;
                if can_filter || archetype == ItemArchetype::UniqueVariant {
                    enabled = true;
                    reason = Some(s_reason.clone());
                }
            } else if archetype == ItemArchetype::EndgameWaystone && score_waystone_mod(m) == 0 {
                excluded_reason = Some("Non-reward map mod".to_string());
            }
        } else if can_filter {
            match archetype {
                ItemArchetype::UniqueClean => {
                    if let Some(pct) = m.roll_percentile {
                        if pct >= 0.80 {
                            enabled = true;
                            priority = 88;
                            reason = Some(format!("Top Roll ({:.0}%)", pct * 100.0));
                        }
                    }
                }
                ItemArchetype::UniqueCorrupted => {
                    if m.is_over_rolled {
                        enabled = true;
                        priority = 98;
                        reason = Some("Vaal Over-Roll".to_string());
                    } else if m.kind == ModifierKind::Enchant {
                        enabled = true;
                        priority = 95;
                        reason = Some("Vaal Enchant".to_string());
                    } else if let Some(pct) = m.roll_percentile {
                        if pct >= 0.85 {
                            enabled = true;
                            priority = 88;
                            reason = Some(format!("Top Roll ({:.0}%)", pct * 100.0));
                        }
                    }
                }
                ItemArchetype::NormalChanceBase | ItemArchetype::NormalCraftingBase => {
                    if m.kind == ModifierKind::Implicit {
                        if let Some(pct) = m.roll_percentile {
                            if pct >= 0.85 {
                                enabled = true;
                                priority = 80;
                                reason = Some("High Implicit".to_string());
                            }
                        }
                    }
                }
                ItemArchetype::MagicCraftingBase => {
                    if m.kind != ModifierKind::Implicit {
                        enabled = true;
                        priority = if is_bp { 100 } else { 80 };
                        reason = Some("Magic Affix".to_string());
                    }
                }
                ItemArchetype::RareWeapon
                | ItemArchetype::RareCasterWeapon
                | ItemArchetype::RareArmour
                | ItemArchetype::RareAccessory
                | ItemArchetype::RareJewel
                | ItemArchetype::Other => {
                    let pscore = rare_mod_priority_score(m, is_jewel, is_caster);
                    priority = if is_protected_fractured {
                        pscore.max(95)
                    } else {
                        pscore
                    };
                    if is_bp {
                        priority = 100;
                    }
                    if rare_candidates.iter().any(|(c_idx, _)| *c_idx == idx) {
                        enabled = true;
                        if is_protected_fractured {
                            reason = Some("Fractured Core".to_string());
                        } else if is_bp {
                            reason = Some("Breakpoint".to_string());
                        } else if matches!(m.tier, Some(1 | 2)) {
                            reason = Some(format!("T{} Core", m.tier.unwrap()));
                        } else {
                            reason = Some("Core Stat".to_string());
                        }
                    } else if let Some(t) = m.tier {
                        if t >= 5 && m.kind != ModifierKind::Implicit {
                            excluded_reason = Some(format!("Low Tier (T{t})"));
                        }
                    }
                    if !enabled
                        && excluded_reason.is_none()
                        && is_dead_or_filler_mod(&m.normalized_text)
                    {
                        excluded_reason = Some("Low-demand stat".to_string());
                    }
                }
                ItemArchetype::UniqueVariant
                | ItemArchetype::EndgameTablet
                | ItemArchetype::EndgameWaystone => {}
            }
        }

        modifier_plans.push(ModifierFilterPlan {
            mod_id: m.id.clone(),
            enabled,
            recommended_min: rec_min,
            is_breakpoint: is_bp,
            priority,
            reason,
            excluded_reason,
        });
    }

    // 5. Build 1-Click Weighted Similarity Auto-Price Plan (type: "weight")
    // Solves binary AND over/under-filtering by scoring ALL valuable stats simultaneously in 1 query.
    // Respects GGG's unauthenticated Trade2 query complexity budget (max 6 total stat entries).
    const MAX_ANON_STAT_ENTRIES: usize = 4;
    let mut ap_mandatory: Vec<AutoPriceMandatoryFilter> = Vec::new();
    let mut ap_weights: Vec<AutoPriceWeightEntry> = Vec::new();
    let mut ap_scored_candidates: Vec<(AutoPriceWeightEntry, f64)> = Vec::new();
    let mut ap_res_entries: Vec<AutoPriceWeightEntry> = Vec::new();
    let mut ap_res_score: f64 = 0.0;

    if matches!(
        archetype,
        ItemArchetype::RareWeapon
            | ItemArchetype::RareCasterWeapon
            | ItemArchetype::RareArmour
            | ItemArchetype::RareAccessory
            | ItemArchetype::RareJewel
    ) {
        // Group elemental resistances cleanly once (never double-counted!)
        if total_elemental_res >= 20.0 {
            if let Some(ref pseudo_id) = pseudo_resistance_stat_id {
                ap_res_entries.push(AutoPriceWeightEntry {
                    stat_id: pseudo_id.clone(),
                    weight: 1.0,
                    label: format!("Total Ele Res ({total_elemental_res:.0}%)"),
                });
                ap_res_score = total_elemental_res * 1.0;
            } else if !fallback_res_weights.is_empty() {
                for rw in &fallback_res_weights {
                    ap_res_entries.push(AutoPriceWeightEntry {
                        stat_id: rw.stat_id.clone(),
                        weight: rw.weight,
                        label: "Ele Res".to_string(),
                    });
                }
                ap_res_score = total_elemental_res * 1.0;
            }
        }

        for m in &item.modifiers {
            let Some(ref sid) = m.trade_stat_id else {
                continue;
            };
            if m.kind == ModifierKind::Rune {
                continue;
            }
            // Skip elemental res here because they are already in the grouped pseudo/weight pool above
            if is_elemental_res_mod(m).is_some() && total_elemental_res >= 20.0 {
                continue;
            }
            let is_protected_fractured = m.is_fractured
                && (matches!(m.tier, Some(1 | 2)) || is_exact_breakpoint_mod(m));
            if !is_protected_fractured {
                if archetype == ItemArchetype::RareWeapon
                    && active_weapon_dps
                    && is_local_weapon_damage_mod(m)
                {
                    continue;
                }
                if archetype == ItemArchetype::RareArmour
                    && active_defence_total
                    && is_local_defence_mod(m)
                {
                    continue;
                }
                if active_spirit_total
                    && m.normalized_text.to_ascii_lowercase().contains("to spirit")
                {
                    continue;
                }
            }

            let (rec_min, is_bp) = recommended_min_for_mod(m);
            if is_bp || is_protected_fractured {
                if let Some(min_val) = rec_min {
                    if !ap_mandatory.iter().any(|x| x.stat_id == *sid) && ap_mandatory.len() < 3 {
                        ap_mandatory.push(AutoPriceMandatoryFilter {
                            stat_id: sid.clone(),
                            min: min_val,
                        });
                    }
                }
                continue;
            }

            let unit_w = auto_price_unit_weight(m, is_jewel);
            if unit_w > 0.0 {
                if let Some(val) = m.primary_value {
                    if !ap_scored_candidates.iter().any(|(w, _)| w.stat_id == *sid) {
                        ap_scored_candidates.push((
                            AutoPriceWeightEntry {
                                stat_id: sid.clone(),
                                weight: unit_w,
                                label: m.text.clone(),
                            },
                            val * unit_w,
                        ));
                    }
                }
            }
        }
    }

    // Enforce strict unauthenticated Trade2 filter budget: keep highest-impact entries only
    // and compute `ap_target_score` strictly from retained entries.
    let mut remaining_budget = MAX_ANON_STAT_ENTRIES.saturating_sub(ap_mandatory.len());
    let mut ap_target_score: f64 = 0.0;

    if !ap_res_entries.is_empty() && ap_res_entries.len() <= remaining_budget {
        remaining_budget -= ap_res_entries.len();
        ap_weights.extend(ap_res_entries);
        ap_target_score += ap_res_score;
    }

    ap_scored_candidates
        .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    for (entry, contribution) in ap_scored_candidates {
        if remaining_budget == 0 {
            break;
        }
        ap_weights.push(entry);
        ap_target_score += contribution;
        remaining_budget -= 1;
    }

    let ap_enabled = !ap_weights.is_empty() || !ap_mandatory.is_empty();
    let ap_min_score = if ap_target_score > 0.0 {
        (ap_target_score * 0.84).floor()
    } else {
        0.0
    };
    let auto_price = AutoPricePlan {
        enabled: ap_enabled,
        target_score: (ap_target_score * 10.0).round() / 10.0,
        min_score: ap_min_score,
        mandatory_filters: ap_mandatory,
        weights: ap_weights,
    };

    let plan = SmartFilterPlan {
        category_filter,
        prefer_category_over_base,
        rarity_filter,
        corrupted_filter,
        use_exact_unique,
        min_item_level,
        min_quality,
        min_rune_sockets,
        min_total_dps,
        min_physical_dps,
        projected_20q_dps,
        min_armour,
        min_evasion,
        min_energy_shield,
        min_spirit,
        use_pseudo_resistances,
        pseudo_resistance_stat_id,
        pseudo_resistance_min,
        use_pseudo_flat_attack_damage,
        pseudo_flat_attack_damage_stat_id,
        pseudo_flat_attack_damage_min,
        use_pseudo_attributes,
        pseudo_attributes_stat_id,
        pseudo_attributes_min,
        total_elemental_res,
        total_chaos_res,
        total_attributes,
        total_flat_attack_damage,
        total_damage_as_extra,
        total_caster_increased_damage,
        fallback_res_weights,
        modifier_plans,
        auto_price,
    };

    (archetype, archetype_label, summary_hint, plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ggg_client::stat_matcher::{TradeStatCategory, TradeStatEntry};
    use crate::parser::parse_poe2_item;

    #[test]
    fn preserves_exact_skill_and_movement_speed_breakpoints() {
        let raw = r#"Item Class: Boots
Rarity: Rare
Wind Stride
Expert Greaves
--------
Energy Shield: 220 (augmented)
--------
Item Level: 82
--------
30% increased Movement Speed
+38% to Fire Resistance
+42% to Cold Resistance
+78 to maximum Life"#;
        let mut item = parse_poe2_item(raw).expect("valid boots");
        let dict = StatDictionary::from_categories(&[
            TradeStatCategory {
                id: "explicit".to_string(),
                label: "Explicit".to_string(),
                entries: vec![
                    TradeStatEntry {
                        id: "explicit.ms".to_string(),
                        text: "#% increased Movement Speed".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.fire".to_string(),
                        text: "+#% to Fire Resistance".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.cold".to_string(),
                        text: "+#% to Cold Resistance".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.life".to_string(),
                        text: "+# to maximum Life".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                ],
            },
            TradeStatCategory {
                id: "pseudo".to_string(),
                label: "Pseudo".to_string(),
                entries: vec![TradeStatEntry {
                    id: "pseudo.pseudo_total_elemental_resistance".to_string(),
                    text: "+#% total Elemental Resistance".to_string(),
                    stat_type: "pseudo".to_string(),
                }],
            },
        ]);
        dict.enrich_item(&mut item);
        crate::valuation::analyze_item(&mut item, &dict);

        let val = item.valuation.expect("valuation attached");
        assert_eq!(val.archetype, ItemArchetype::RareArmour);
        assert!(val.smart_filters.use_pseudo_resistances);
        assert_eq!(
            val.smart_filters.pseudo_resistance_stat_id.as_deref(),
            Some("pseudo.pseudo_total_elemental_resistance")
        );
        assert_eq!(val.smart_filters.pseudo_resistance_min, Some(68.0)); // floor(80 * 0.85)
        // Movement speed must stay at exact 30%, never dropped to 27%!
        let ms_plan = &val.smart_filters.modifier_plans[0];
        assert!(ms_plan.enabled);
        assert!(ms_plan.is_breakpoint);
        assert_eq!(ms_plan.recommended_min, Some(30.0));
        // Individual fire/cold res must be excluded because Pseudo Res is active
        assert_eq!(
            val.smart_filters.modifier_plans[1].excluded_reason.as_deref(),
            Some("In Pseudo Res")
        );
        assert!(!val.smart_filters.modifier_plans[1].enabled);
    }

    #[test]
    fn excludes_local_weapon_mods_when_dps_filter_active() {
        let raw = r#"Item Class: Quarterstaves
Rarity: Rare
Storm Song
Gothic Quarterstaff
--------
Quality: +10% (augmented)
Physical Damage: 85-142 (augmented)
Elemental Damage: 24-48 (lightning)
Attacks per Second: 1.50
--------
Item Level: 79
--------
Adds 22 to 38 Physical Damage
+2 to Level of all Melee Skills"#;
        let mut item = parse_poe2_item(raw).expect("valid staff");
        let dict = StatDictionary::from_categories(&[TradeStatCategory {
            id: "explicit".to_string(),
            label: "Explicit".to_string(),
            entries: vec![
                TradeStatEntry {
                    id: "explicit.flat_phys".to_string(),
                    text: "Adds # to # Physical Damage".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.melee_lvl".to_string(),
                    text: "+# to Level of all Melee Skills".to_string(),
                    stat_type: "explicit".to_string(),
                },
            ],
        }]);
        dict.enrich_item(&mut item);
        crate::valuation::analyze_item(&mut item, &dict);

        let val = item.valuation.expect("valuation attached");
        assert_eq!(val.archetype, ItemArchetype::RareWeapon);
        assert!(val.smart_filters.min_total_dps.is_some() || val.smart_filters.min_physical_dps.is_some());
        assert!(val.smart_filters.projected_20q_dps.is_some());
        // Dual range primary_value must be averaged (22+38)/2 = 30.0
        assert_eq!(item.modifiers[0].primary_value, Some(30.0));
        // Local physical damage is excluded because DPS covers it
        assert!(!val.smart_filters.modifier_plans[0].enabled);
        assert_eq!(
            val.smart_filters.modifier_plans[0].excluded_reason.as_deref(),
            Some("In DPS")
        );
        // +2 Melee Skills stays exact breakpoint 2 (never floor(2*0.9)=1!)
        assert!(val.smart_filters.modifier_plans[1].enabled);
        assert_eq!(val.smart_filters.modifier_plans[1].recommended_min, Some(2.0));
        assert_eq!(
            val.smart_filters.category_filter.as_deref(),
            Some("weapon.warstaff")
        );
        assert!(val.smart_filters.prefer_category_over_base);
    }

    #[test]
    fn separates_caster_wand_and_skips_low_tier_dead_mods() {
        let raw = r#"Item Class: Wands
Rarity: Rare
Mind Spark
Attuned Wand
--------
Item Level: 81
--------
{ Prefix Modifier "Caster" (Tier: 1) }
108(95-115)% increased Spell Damage
{ Suffix Modifier "of Skill" (Tier: 1) }
+4 to Level of all Lightning Spell Skills
{ Prefix Modifier "Tiny" (Tier: 8) }
+14(10-19) to maximum Mana"#;
        let mut item = parse_poe2_item(raw).expect("valid wand");
        let dict = StatDictionary::from_categories(&[TradeStatCategory {
            id: "explicit".to_string(),
            label: "Explicit".to_string(),
            entries: vec![
                TradeStatEntry {
                    id: "explicit.spell_dmg".to_string(),
                    text: "#% increased Spell Damage".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.light_lvl".to_string(),
                    text: "+# to Level of all Lightning Spell Skills".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.mana".to_string(),
                    text: "+# to maximum Mana".to_string(),
                    stat_type: "explicit".to_string(),
                },
            ],
        }]);
        dict.enrich_item(&mut item);
        crate::valuation::analyze_item(&mut item, &dict);

        let val = item.valuation.expect("valuation attached");
        assert_eq!(val.archetype, ItemArchetype::RareCasterWeapon);
        assert_eq!(val.smart_filters.category_filter.as_deref(), Some("weapon.wand"));
        assert!(val.smart_filters.modifier_plans[0].enabled); // 108% Spell Damage
        assert!(val.smart_filters.modifier_plans[1].enabled); // +4 Lightning Skills
        assert_eq!(val.smart_filters.modifier_plans[1].recommended_min, Some(4.0));
        // Tier 8 +14 Mana MUST be skipped as Low Tier!
        assert!(!val.smart_filters.modifier_plans[2].enabled);
        assert_eq!(
            val.smart_filters.modifier_plans[2].excluded_reason.as_deref(),
            Some("Low Tier (T8)")
        );
    }

    #[test]
    fn builds_weighted_auto_price_plan_without_double_counting_resists() {
        let raw = r#"Item Class: Rings
Rarity: Rare
Armageddon Grasp
Sapphire Ring
--------
Item Level: 76
--------
+29(20-30)% to Cold Resistance (implicit)
--------
{ Prefix Modifier "Charged" (Tier: 6) }
12(12-14)% increased Lightning Damage
{ Prefix Modifier "Vile" (Tier: 1) }
37(35-40)% increased Chaos Damage
{ Prefix Modifier "Chalybeous" (Tier: 4) }
+116(105-124) to maximum Mana
{ Suffix Modifier "of the Virtuoso" (Tier: 1) }
+32(31-33) to Intelligence
{ Suffix Modifier "of the Rainbow" (Tier: 1) }
+15(15-16)% to all Elemental Resistances
{ Suffix Modifier "of the Kiln" (Tier: 5) }
+21(21-25)% to Fire Resistance"#;
        let mut item = parse_poe2_item(raw).expect("valid ring");
        let dict = StatDictionary::from_categories(&[
            TradeStatCategory {
                id: "explicit".to_string(),
                label: "Explicit".to_string(),
                entries: vec![
                    TradeStatEntry { id: "explicit.light_dmg".to_string(), text: "#% increased Lightning Damage".to_string(), stat_type: "explicit".to_string() },
                    TradeStatEntry { id: "explicit.chaos_dmg".to_string(), text: "#% increased Chaos Damage".to_string(), stat_type: "explicit".to_string() },
                    TradeStatEntry { id: "explicit.mana".to_string(), text: "+# to maximum Mana".to_string(), stat_type: "explicit".to_string() },
                    TradeStatEntry { id: "explicit.int".to_string(), text: "+# to Intelligence".to_string(), stat_type: "explicit".to_string() },
                    TradeStatEntry { id: "explicit.all_res".to_string(), text: "+#% to all Elemental Resistances".to_string(), stat_type: "explicit".to_string() },
                    TradeStatEntry { id: "explicit.fire_res".to_string(), text: "+#% to Fire Resistance".to_string(), stat_type: "explicit".to_string() },
                ],
            },
            TradeStatCategory {
                id: "implicit".to_string(),
                label: "Implicit".to_string(),
                entries: vec![
                    TradeStatEntry { id: "implicit.cold_res".to_string(), text: "+#% to Cold Resistance".to_string(), stat_type: "implicit".to_string() },
                ],
            },
            TradeStatCategory {
                id: "pseudo".to_string(),
                label: "Pseudo".to_string(),
                entries: vec![
                    TradeStatEntry { id: "pseudo.pseudo_total_elemental_resistance".to_string(), text: "+#% total Elemental Resistance".to_string(), stat_type: "pseudo".to_string() },
                ],
            },
        ]);
        dict.enrich_item(&mut item);
        crate::valuation::analyze_item(&mut item, &dict);

        let ap = &item.valuation.unwrap().smart_filters.auto_price;
        assert!(ap.enabled);
        assert!(ap.target_score > 250.0);
        assert!(ap.min_score > 200.0);
        // Must include Pseudo Ele Res, Int, Mana, and Chaos Dmg
        assert!(ap.weights.iter().any(|w| w.stat_id == "pseudo.pseudo_total_elemental_resistance"));
        assert!(ap.weights.iter().any(|w| w.stat_id == "explicit.int"));
        assert!(ap.weights.iter().any(|w| w.stat_id == "explicit.mana"));
        assert!(ap.weights.iter().any(|w| w.stat_id == "explicit.chaos_dmg"));
        // Must NOT double-count individual resistances or include T6 Lightning Dmg!
        assert!(!ap.weights.iter().any(|w| w.stat_id == "explicit.fire_res"));
        assert!(!ap.weights.iter().any(|w| w.stat_id == "explicit.all_res"));
        assert!(!ap.weights.iter().any(|w| w.stat_id == "explicit.light_dmg"));
    }

    #[test]
    fn blacklists_filler_mods_and_ignores_one_charm_slot_on_inferred_belt() {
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
        let mut item = parse_poe2_item(raw).expect("valid inferred belt");
        assert_eq!(item.item_class, "Belts");

        let dict = StatDictionary::from_categories(&[
            TradeStatCategory {
                id: "implicit".to_string(),
                label: "Implicit".to_string(),
                entries: vec![TradeStatEntry {
                    id: "implicit.charm_slot".to_string(),
                    text: "Has # Charm Slot".to_string(),
                    stat_type: "implicit".to_string(),
                }],
            },
            TradeStatCategory {
                id: "explicit".to_string(),
                label: "Explicit".to_string(),
                entries: vec![
                    TradeStatEntry {
                        id: "explicit.life_regen".to_string(),
                        text: "# Life Regeneration per second".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.minion_aoe".to_string(),
                        text: "Minions have #% increased Area of Effect".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                ],
            },
        ]);
        dict.enrich_item(&mut item);
        crate::valuation::analyze_item(&mut item, &dict);

        let val = item.valuation.expect("valuation attached");
        assert_eq!(
            val.smart_filters.category_filter.as_deref(),
            Some("accessory.belt")
        );
        // Has 1 Charm Slot is NOT a breakpoint
        assert!(!val.smart_filters.modifier_plans[0].is_breakpoint);
        assert!(!val.smart_filters.modifier_plans[0].enabled);
        // T1 Life Regeneration and Minion AoE get 0 priority/weight & Low-demand stat reason
        assert!(!val.smart_filters.modifier_plans[1].enabled);
        assert_eq!(
            val.smart_filters.modifier_plans[1].excluded_reason.as_deref(),
            Some("Low-demand stat")
        );
        assert!(!val.smart_filters.modifier_plans[2].enabled);
        assert_eq!(
            val.smart_filters.modifier_plans[2].excluded_reason.as_deref(),
            Some("Low-demand stat")
        );
        assert!(val.smart_filters.auto_price.weights.is_empty());
        assert!(val.smart_filters.auto_price.mandatory_filters.is_empty());
        assert!(val.craft_potential.is_none());
    }

    #[test]
    fn keeps_individual_resistances_enabled_when_pseudo_stat_missing() {
        let raw = r#"Item Class: Rings
Rarity: Rare
Res Ring
Sapphire Ring
--------
Item Level: 78
--------
+38% to Fire Resistance
+40% to Cold Resistance
+75 to maximum Life"#;
        let mut item = parse_poe2_item(raw).expect("valid ring");
        let dict = StatDictionary::from_categories(&[TradeStatCategory {
            id: "explicit".to_string(),
            label: "Explicit".to_string(),
            entries: vec![
                TradeStatEntry {
                    id: "explicit.fire".to_string(),
                    text: "+#% to Fire Resistance".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.cold".to_string(),
                    text: "+#% to Cold Resistance".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.life".to_string(),
                    text: "+# to maximum Life".to_string(),
                    stat_type: "explicit".to_string(),
                },
            ],
        }]);
        dict.enrich_item(&mut item);
        crate::valuation::analyze_item(&mut item, &dict);

        let val = item.valuation.expect("valuation attached");
        assert!(!val.smart_filters.use_pseudo_resistances);
        assert_eq!(val.smart_filters.total_elemental_res, 78.0);
        assert_ne!(
            val.smart_filters.modifier_plans[0].excluded_reason.as_deref(),
            Some("In Pseudo Res")
        );
        assert_ne!(
            val.smart_filters.modifier_plans[1].excluded_reason.as_deref(),
            Some("In Pseudo Res")
        );
        assert!(val.smart_filters.modifier_plans[0].enabled);
        assert!(val.smart_filters.modifier_plans[1].enabled);
        assert!(val.smart_filters.modifier_plans[0].priority >= 73);
        assert!(val.smart_filters.modifier_plans[1].priority >= 73);
    }

    #[test]
    fn weapon_crit_chance_is_not_excluded_as_in_dps_and_plain_ring_meta_mods_enabled() {
        let weapon_raw = r#"Item Class: Bows
Rarity: Rare
Hawk Eye
Recurve Bow
--------
Physical Damage: 90-150 (augmented)
Critical Hit Chance: 8.50% (augmented)
Attacks per Second: 1.40
--------
Item Level: 80
--------
Adds 20 to 35 Physical Damage
+3.5% to Critical Hit Chance"#;
        let mut weapon = parse_poe2_item(weapon_raw).expect("valid bow");
        let w_dict = StatDictionary::from_categories(&[TradeStatCategory {
            id: "explicit".to_string(),
            label: "Explicit".to_string(),
            entries: vec![
                TradeStatEntry {
                    id: "explicit.flat_phys".to_string(),
                    text: "Adds # to # Physical Damage".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.crit".to_string(),
                    text: "+#% to Critical Hit Chance".to_string(),
                    stat_type: "explicit".to_string(),
                },
            ],
        }]);
        w_dict.enrich_item(&mut weapon);
        crate::valuation::analyze_item(&mut weapon, &w_dict);
        let w_val = weapon.valuation.expect("weapon valuation");
        assert_eq!(
            w_val.smart_filters.modifier_plans[0].excluded_reason.as_deref(),
            Some("In DPS")
        );
        let crit_plan = &w_val.smart_filters.modifier_plans[1];
        assert!(crit_plan.enabled);
        assert_ne!(crit_plan.excluded_reason.as_deref(), Some("In DPS"));
        assert_eq!(crit_plan.priority, 90);

        let ring_raw = r#"Item Class: Rings
Rarity: Rare
Storm Band
Iron Ring
--------
Item Level: 80
--------
Adds 18 to 34 Lightning Damage to Attacks
28% increased Skill Speed
45% increased Mana Regeneration Rate"#;
        let mut ring = parse_poe2_item(ring_raw).expect("valid ring");
        let r_dict = StatDictionary::from_categories(&[TradeStatCategory {
            id: "explicit".to_string(),
            label: "Explicit".to_string(),
            entries: vec![
                TradeStatEntry {
                    id: "explicit.flat_light_atk".to_string(),
                    text: "Adds # to # Lightning Damage to Attacks".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.skill_speed".to_string(),
                    text: "#% increased Skill Speed".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.mana_regen".to_string(),
                    text: "#% increased Mana Regeneration Rate".to_string(),
                    stat_type: "explicit".to_string(),
                },
            ],
        }]);
        r_dict.enrich_item(&mut ring);
        crate::valuation::analyze_item(&mut ring, &r_dict);
        let r_val = ring.valuation.expect("ring valuation");
        assert!(r_val.smart_filters.modifier_plans[0].enabled);
        assert_eq!(r_val.smart_filters.modifier_plans[0].priority, 82);
        assert!(r_val.smart_filters.modifier_plans[1].enabled);
        assert_eq!(r_val.smart_filters.modifier_plans[1].priority, 80);
        assert!(r_val.smart_filters.modifier_plans[2].enabled);
        assert_eq!(r_val.smart_filters.modifier_plans[2].priority, 75);
    }

    #[test]
    fn groups_multiple_flat_attack_damage_mods_with_or_without_pseudo_stat() {
        let ring_raw = r#"Item Class: Rings
Rarity: Rare
Grim Loop
Prismatic Ring
--------
Item Level: 80
--------
Adds 13 to 24 Fire damage to Attacks
Adds 12 to 20 Cold damage to Attacks
Adds 10 to 18 Physical Damage to Attacks
+32 to Strength"#;

        // Case 1: Trade2 StatDictionary has no pseudo flat attack damage stat ->
        // keep only the single strongest flat attack damage mod enabled and mark
        // secondary ones as "In Local Flat Dmg" so they don't consume all 3 API slots.
        let mut ring_no_pseudo = parse_poe2_item(ring_raw).expect("valid ring");
        let dict_no_pseudo = StatDictionary::from_categories(&[TradeStatCategory {
            id: "explicit".to_string(),
            label: "Explicit".to_string(),
            entries: vec![
                TradeStatEntry {
                    id: "explicit.flat_fire_atk".to_string(),
                    text: "Adds # to # Fire Damage to Attacks".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.flat_cold_atk".to_string(),
                    text: "Adds # to # Cold Damage to Attacks".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.flat_phys_atk".to_string(),
                    text: "Adds # to # Physical Damage to Attacks".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.str".to_string(),
                    text: "+# to Strength".to_string(),
                    stat_type: "explicit".to_string(),
                },
            ],
        }]);
        dict_no_pseudo.enrich_item(&mut ring_no_pseudo);
        crate::valuation::analyze_item(&mut ring_no_pseudo, &dict_no_pseudo);
        let sf1 = ring_no_pseudo.valuation.expect("val").smart_filters;
        assert!(!sf1.use_pseudo_flat_attack_damage);
        assert!((sf1.total_flat_attack_damage - 48.5).abs() < 0.01);
        assert!(sf1.modifier_plans[0].enabled); // Fire (18.5 avg, strongest)
        assert!(!sf1.modifier_plans[1].enabled);
        assert_eq!(
            sf1.modifier_plans[1].excluded_reason.as_deref(),
            Some("In Local Flat Dmg")
        );
        assert!(!sf1.modifier_plans[2].enabled);
        assert_eq!(
            sf1.modifier_plans[2].excluded_reason.as_deref(),
            Some("In Local Flat Dmg")
        );
        assert!(sf1.modifier_plans[3].enabled); // Strength still fits!

        // Case 2: Trade2 StatDictionary provides a pseudo flat attack damage stat ->
        // enable pseudo stat and mark all individual flat attack damage mods "In Pseudo Flat Dmg".
        let mut ring_with_pseudo = parse_poe2_item(ring_raw).expect("valid ring");
        let dict_with_pseudo = StatDictionary::from_categories(&[
            TradeStatCategory {
                id: "explicit".to_string(),
                label: "Explicit".to_string(),
                entries: vec![
                    TradeStatEntry {
                        id: "explicit.flat_fire_atk".to_string(),
                        text: "Adds # to # Fire Damage to Attacks".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.flat_cold_atk".to_string(),
                        text: "Adds # to # Cold Damage to Attacks".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.flat_phys_atk".to_string(),
                        text: "Adds # to # Physical Damage to Attacks".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.str".to_string(),
                        text: "+# to Strength".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                ],
            },
            TradeStatCategory {
                id: "pseudo".to_string(),
                label: "Pseudo".to_string(),
                entries: vec![TradeStatEntry {
                    id: "pseudo.pseudo_adds_damage_to_attacks".to_string(),
                    text: "Adds # to # Damage to Attacks".to_string(),
                    stat_type: "pseudo".to_string(),
                }],
            },
        ]);
        dict_with_pseudo.enrich_item(&mut ring_with_pseudo);
        crate::valuation::analyze_item(&mut ring_with_pseudo, &dict_with_pseudo);
        let sf2 = ring_with_pseudo.valuation.expect("val").smart_filters;
        assert!(sf2.use_pseudo_flat_attack_damage);
        assert_eq!(
            sf2.pseudo_flat_attack_damage_stat_id.as_deref(),
            Some("pseudo.pseudo_adds_damage_to_attacks")
        );
        assert_eq!(sf2.pseudo_flat_attack_damage_min, Some(41.0));
        for i in 0..3 {
            assert!(!sf2.modifier_plans[i].enabled);
            assert_eq!(
                sf2.modifier_plans[i].excluded_reason.as_deref(),
                Some("In Pseudo Flat Dmg")
            );
        }
        assert!(sf2.modifier_plans[3].enabled);
    }

    #[test]
    fn groups_caster_extra_damage_increased_spell_damage_and_attributes() {
        let wand_raw = r#"Item Class: Wands
Rarity: Rare
Storm Song
Attuned Wand
--------
Item Level: 81
--------
+4 to Level of all Lightning Spell Skills
85% increased Spell Damage
65% increased Lightning Damage
Gain 24% of Damage as Extra Cold Damage
Gain 22% of Damage as Extra Lightning Damage
+30 to Intelligence
+28 to Dexterity"#;

        let mut wand = parse_poe2_item(wand_raw).expect("valid wand");
        let dict = StatDictionary::from_categories(&[
            TradeStatCategory {
                id: "explicit".to_string(),
                label: "Explicit".to_string(),
                entries: vec![
                    TradeStatEntry {
                        id: "explicit.skills".to_string(),
                        text: "+# to Level of all Lightning Spell Skills".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.spell_dmg".to_string(),
                        text: "#% increased Spell Damage".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.light_dmg".to_string(),
                        text: "#% increased Lightning Damage".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.extra_cold".to_string(),
                        text: "Gain #% of Damage as Extra Cold Damage".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.extra_light".to_string(),
                        text: "Gain #% of Damage as Extra Lightning Damage".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.int".to_string(),
                        text: "+# to Intelligence".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                    TradeStatEntry {
                        id: "explicit.dex".to_string(),
                        text: "+# to Dexterity".to_string(),
                        stat_type: "explicit".to_string(),
                    },
                ],
            },
            TradeStatCategory {
                id: "pseudo".to_string(),
                label: "Pseudo".to_string(),
                entries: vec![TradeStatEntry {
                    id: "pseudo.pseudo_total_attributes".to_string(),
                    text: "+# total to Attributes".to_string(),
                    stat_type: "pseudo".to_string(),
                }],
            },
        ]);

        dict.enrich_item(&mut wand);
        crate::valuation::analyze_item(&mut wand, &dict);
        let sf = wand.valuation.expect("val").smart_filters;

        assert!((sf.total_caster_increased_damage - 150.0).abs() < 0.01);
        assert!((sf.total_damage_as_extra - 46.0).abs() < 0.01);
        assert!((sf.total_attributes - 58.0).abs() < 0.01);
        assert!(sf.use_pseudo_attributes);
        assert_eq!(
            sf.pseudo_attributes_stat_id.as_deref(),
            Some("pseudo.pseudo_total_attributes")
        );
        assert_eq!(sf.pseudo_attributes_min, Some(49.0));

        // Breakpoint + strongest Spell Dmg + strongest Extra Dmg enabled; secondaries grouped locally
        assert!(sf.modifier_plans[0].enabled); // +4 Skills
        assert!(sf.modifier_plans[1].enabled); // 85% Spell Dmg
        assert_eq!(
            sf.modifier_plans[2].excluded_reason.as_deref(),
            Some("In Local Spell Dmg")
        );
        assert!(sf.modifier_plans[3].enabled); // 24% Extra Cold
        assert_eq!(
            sf.modifier_plans[4].excluded_reason.as_deref(),
            Some("In Local Extra Dmg")
        );
        assert_eq!(
            sf.modifier_plans[5].excluded_reason.as_deref(),
            Some("In Pseudo Attr")
        );
        assert_eq!(
            sf.modifier_plans[6].excluded_reason.as_deref(),
            Some("In Pseudo Attr")
        );
    }
}
