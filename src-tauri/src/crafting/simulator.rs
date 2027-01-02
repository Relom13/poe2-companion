use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::parser::{ItemRarity, ModifierKind, ParsedItem, ParsedModifier};
use crate::valuation::{CurrencyRates, EconomySnapshot};

use super::mod_pool::{
    build_mod_pool_for_item, classify_item_pool, desecrated_bone_for_class,
    estimate_existing_mod_ilvl, match_modifier_to_group, ModGroupDef,
};
use super::models::{
    CraftSimAction, CraftSimResponse, CraftSimStepOutcome, CraftingModTier, ModSide,
};
use super::route_solver::{occupied_group_ids, resolve_material};

static RNG_COUNTER: AtomicU64 = AtomicU64::new(1);

struct FastRng {
    state: u64,
}

impl FastRng {
    fn from_entropy() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let c = RNG_COUNTER.fetch_add(1, Ordering::Relaxed);
        let seed = nanos ^ c.wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ 0x94D0_49BB_1331_11EB;
        Self {
            state: if seed == 0 { 0xCAFE_BABE_1234_5678 } else { seed },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn gen_range(&mut self, upper_exclusive: usize) -> usize {
        if upper_exclusive <= 1 {
            return 0;
        }
        (self.next_u64() as usize) % upper_exclusive
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn recount_slots(item: &mut ParsedItem, pool: &[ModGroupDef]) {
    let (max_p, max_s) = match item.rarity {
        ItemRarity::Normal => (0u8, 0u8),
        _ => super::max_affixes_for_item(classify_item_pool(item), &item.rarity),
    };
    let mut p_cnt = 0u8;
    let mut s_cnt = 0u8;
    let mut unknown_explicit = 0u8;
    for m in &item.modifiers {
        match m.kind {
            ModifierKind::Prefix => p_cnt = p_cnt.saturating_add(1),
            ModifierKind::Suffix => s_cnt = s_cnt.saturating_add(1),
            ModifierKind::Desecrated => {
                // Count desecrated based on tag if available, else prefix
                if m.tags.iter().any(|t| t == "suffix") {
                    s_cnt = s_cnt.saturating_add(1);
                } else {
                    p_cnt = p_cnt.saturating_add(1);
                }
            }
            ModifierKind::Explicit => {
                if let Some(g) = match_modifier_to_group(m, pool) {
                    match g.side {
                        ModSide::Prefix => p_cnt = p_cnt.saturating_add(1),
                        ModSide::Suffix => s_cnt = s_cnt.saturating_add(1),
                    }
                } else {
                    unknown_explicit = unknown_explicit.saturating_add(1);
                }
            }
            _ => {}
        }
    }
    // Distribute any unmatched plain Ctrl+C explicit mods across whichever side still has room
    while unknown_explicit > 0 {
        if p_cnt <= s_cnt && p_cnt < max_p {
            p_cnt += 1;
        } else if s_cnt < max_s {
            s_cnt += 1;
        } else if p_cnt < max_p {
            p_cnt += 1;
        } else {
            break;
        }
        unknown_explicit -= 1;
    }
    item.max_prefixes = Some(max_p);
    item.max_suffixes = Some(max_s);
    item.prefix_count = Some(p_cnt);
    item.suffix_count = Some(s_cnt);
    item.open_prefixes = Some(max_p.saturating_sub(p_cnt));
    item.open_suffixes = Some(max_s.saturating_sub(s_cnt));
    item.has_advanced_mod_info = true;
}

#[allow(clippy::too_many_arguments)]
fn pick_weighted_mod<'a>(
    rng: &mut FastRng,
    pool: &'a [ModGroupDef],
    occupied: &HashSet<String>,
    ilvl: u32,
    side_filter: Option<ModSide>,
    mod_level_floor: u32,
    essence_filter: Option<&str>,
    desecrated_only: bool,
) -> Option<(&'a ModGroupDef, &'a CraftingModTier)> {
    let mut candidates: Vec<(&ModGroupDef, &CraftingModTier, u32)> = Vec::new();
    let mut total_weight: u64 = 0;

    for g in pool {
        if g.is_desecrated != desecrated_only {
            continue;
        }
        if occupied.contains(&g.id) {
            continue;
        }
        if let Some(side) = side_filter {
            if g.side != side {
                continue;
            }
        }
        if let Some(ess) = essence_filter {
            let matches = g
                .essence_name
                .as_deref()
                .map(|e| e.eq_ignore_ascii_case(ess))
                .unwrap_or(false)
                || g.greater_essence_name
                    .as_deref()
                    .map(|e| e.eq_ignore_ascii_case(ess))
                    .unwrap_or(false);
            if !matches {
                continue;
            }
        }
        let max_unlocked_ilvl = g
            .tiers
            .iter()
            .filter(|t| t.min_ilvl <= ilvl)
            .map(|t| t.min_ilvl)
            .max()
            .unwrap_or(0);
        let effective_floor = mod_level_floor.min(max_unlocked_ilvl);
        for tier in &g.tiers {
            if tier.min_ilvl <= ilvl && tier.min_ilvl >= effective_floor {
                candidates.push((g, tier, tier.weight));
                total_weight += tier.weight as u64;
            }
        }
    }

    if total_weight == 0 || candidates.is_empty() {
        return None;
    }

    let mut roll = rng.next_u64() % total_weight;
    for (g, tier, w) in candidates {
        if roll < w as u64 {
            return Some((g, tier));
        }
        roll -= w as u64;
    }
    None
}

fn make_parsed_mod(
    group: &ModGroupDef,
    tier: &CraftingModTier,
    as_desecrated: bool,
    step_idx: usize,
    sub_idx: usize,
) -> ParsedModifier {
    let kind = if as_desecrated {
        ModifierKind::Desecrated
    } else {
        match group.side {
            ModSide::Prefix => ModifierKind::Prefix,
            ModSide::Suffix => ModifierKind::Suffix,
        }
    };
    let mut tags = group.tags.clone();
    if as_desecrated {
        tags.push(match group.side {
            ModSide::Prefix => "prefix".to_string(),
            ModSide::Suffix => "suffix".to_string(),
        });
    }
    let display_text = format!("{} [{}]", group.label, tier.roll_range);
    ParsedModifier {
        id: format!("sim-{step_idx}-{sub_idx}-{}", group.id),
        kind,
        text: display_text,
        normalized_text: group.stat_template.clone(),
        values: Vec::new(),
        primary_value: None,
        roll_min: None,
        roll_max: None,
        roll_percentile: Some(0.5),
        is_over_rolled: false,
        is_unscalable: false,
        tier: Some(tier.tier),
        mod_name: Some(tier.name.clone()),
        tags,
        is_fractured: false,
        trade_stat_id: None,
        trade_stat_text: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn add_one_mod(
    rng: &mut FastRng,
    item: &mut ParsedItem,
    pool: &[ModGroupDef],
    forced_side: Option<ModSide>,
    mod_level_floor: u32,
    essence_filter: Option<&str>,
    as_desecrated: bool,
    step_idx: usize,
    sub_idx: usize,
) -> Option<String> {
    recount_slots(item, pool);
    let open_p = item.open_prefixes.unwrap_or(0);
    let open_s = item.open_suffixes.unwrap_or(0);

    let effective_side = match forced_side {
        Some(ModSide::Prefix) if open_p > 0 => Some(ModSide::Prefix),
        Some(ModSide::Suffix) if open_s > 0 => Some(ModSide::Suffix),
        Some(_) => return None,
        None => {
            if open_p > 0 && open_s > 0 {
                None
            } else if open_p > 0 {
                Some(ModSide::Prefix)
            } else if open_s > 0 {
                Some(ModSide::Suffix)
            } else {
                return None;
            }
        }
    };

    let occupied = occupied_group_ids(item, pool);
    let ilvl = item.item_level.unwrap_or(82);

    let picked = pick_weighted_mod(
        rng,
        pool,
        &occupied,
        ilvl,
        effective_side,
        mod_level_floor,
        essence_filter,
        as_desecrated,
    )
    .or_else(|| {
        // Fallback without floor if all remaining tiers are below floor
        pick_weighted_mod(
            rng,
            pool,
            &occupied,
            ilvl,
            effective_side,
            0,
            essence_filter,
            as_desecrated,
        )
    })?;

    let (g, tier) = picked;
    let new_mod = make_parsed_mod(g, tier, as_desecrated, step_idx, sub_idx);
    let label = format!(
        "{} (T{} {} · {})",
        g.label,
        tier.tier,
        match g.side {
            ModSide::Prefix => "Prefix",
            ModSide::Suffix => "Suffix",
        },
        tier.roll_range
    );
    item.modifiers.push(new_mod);
    recount_slots(item, pool);
    Some(label)
}

fn remove_one_mod(
    rng: &mut FastRng,
    item: &mut ParsedItem,
    pool: &[ModGroupDef],
    side_filter: Option<ModSide>,
    lowest_ilvl_only: bool,
    desecrated_only: bool,
) -> Option<String> {
    let ilvl = item.item_level.unwrap_or(82);
    let mut eligible_indices: Vec<(usize, u32)> = Vec::new();

    for (idx, m) in item.modifiers.iter().enumerate() {
        if m.is_fractured {
            continue;
        }
        if matches!(
            m.kind,
            ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
        ) {
            continue;
        }
        if desecrated_only && m.kind != ModifierKind::Desecrated {
            continue;
        }
        if let Some(side) = side_filter {
            let matches_side = match (m.kind.clone(), side) {
                (ModifierKind::Prefix, ModSide::Prefix) => true,
                (ModifierKind::Suffix, ModSide::Suffix) => true,
                (ModifierKind::Desecrated, ModSide::Prefix) => !m.tags.iter().any(|t| t == "suffix"),
                (ModifierKind::Desecrated, ModSide::Suffix) => m.tags.iter().any(|t| t == "suffix"),
                (ModifierKind::Explicit, s) => {
                    match_modifier_to_group(m, pool).map(|g| g.side) == Some(s)
                }
                _ => false,
            };
            if !matches_side {
                continue;
            }
        }
        let g = match_modifier_to_group(m, pool);
        let req = estimate_existing_mod_ilvl(m, g, ilvl).unwrap_or(50);
        eligible_indices.push((idx, req));
    }

    if eligible_indices.is_empty() {
        return None;
    }

    let remove_idx = if lowest_ilvl_only {
        eligible_indices
            .iter()
            .min_by_key(|(_, req)| *req)
            .map(|(i, _)| *i)?
    } else {
        let pick = rng.gen_range(eligible_indices.len());
        eligible_indices[pick].0
    };

    let removed = item.modifiers.remove(remove_idx);
    recount_slots(item, pool);
    Some(removed.text)
}

/// Executes 1 interactive crafting step on a virtual copy of the item using real PoE 2 weights and live market costs.
pub fn simulate_craft_step(
    item: &ParsedItem,
    action: &CraftSimAction,
    step_index: usize,
    previous_total_cost_exalted: f64,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Result<CraftSimResponse, String> {
    if item.flags.corrupted || item.flags.mirrored {
        return Err("Corrupted or Mirrored items cannot be modified in the crafting simulator.".to_string());
    }
    if matches!(
        item.rarity,
        ItemRarity::Unique | ItemRarity::Currency | ItemRarity::Gem | ItemRarity::Quest
    ) {
        return Err("Only Normal, Magic, and Rare equipment can be simulated.".to_string());
    }

    let mut next = item.clone();
    let pool = build_mod_pool_for_item(&next);
    if pool.is_empty() {
        return Err(
            "No crafting modifier pool is available for this item class yet.".to_string(),
        );
    }
    recount_slots(&mut next, &pool);
    let mut rng = FastRng::from_entropy();

    let mut materials = Vec::new();
    let mut added_mods = Vec::new();
    let mut removed_mods = Vec::new();
    let action_label: String;
    let summary: String;
    let mut succeeded = true;

    match action.action_id.as_str() {
        "transmute" => {
            if next.rarity != ItemRarity::Normal {
                return Err("Orb of Transmutation requires a Normal item.".to_string());
            }
            action_label = "Orb of Transmutation".to_string();
            materials.push(resolve_material("Orb of Transmutation", 1.0, economy, rates));
            next.rarity = ItemRarity::Magic;
            recount_slots(&mut next, &pool);
            if let Some(m) = add_one_mod(&mut rng, &mut next, &pool, None, 0, None, false, step_index, 0) {
                added_mods.push(m);
            }
            summary = "Upgraded Normal → Magic with 1 modifier.".to_string();
        }
        "augment" => {
            if next.rarity != ItemRarity::Magic {
                return Err("Orb of Augmentation requires a Magic item.".to_string());
            }
            if next.open_prefixes.unwrap_or(0) == 0 && next.open_suffixes.unwrap_or(0) == 0 {
                return Err("Magic item already has 2 modifiers (1 Prefix and 1 Suffix).".to_string());
            }
            action_label = "Orb of Augmentation".to_string();
            materials.push(resolve_material("Orb of Augmentation", 1.0, economy, rates));
            if let Some(m) = add_one_mod(&mut rng, &mut next, &pool, None, 0, None, false, step_index, 0) {
                added_mods.push(m);
                summary = "Added 1 modifier to open Magic slot.".to_string();
            } else {
                succeeded = false;
                summary = "No eligible modifier available for the open Magic slot.".to_string();
            }
        }
        "regal" | "greater_regal" | "perfect_regal" => {
            if next.rarity != ItemRarity::Magic {
                return Err("Regal Orb requires a Magic item.".to_string());
            }
            let (orb_name, floor) = match action.action_id.as_str() {
                "greater_regal" => ("Greater Regal Orb", 35u32),
                "perfect_regal" => ("Perfect Regal Orb", 50u32),
                _ => ("Regal Orb", 0u32),
            };
            action_label = orb_name.to_string();
            materials.push(resolve_material(orb_name, 1.0, economy, rates));
            next.rarity = ItemRarity::Rare;
            recount_slots(&mut next, &pool);
            if let Some(m) = add_one_mod(&mut rng, &mut next, &pool, None, floor, None, false, step_index, 0) {
                added_mods.push(m);
                summary = format!("Upgraded Magic → Rare with {orb_name} (preserved existing mods + added 1).");
            } else {
                succeeded = false;
                summary = format!("Upgraded Magic → Rare with {orb_name}, but no eligible mod could be added.");
            }
        }
        "alchemy" => {
            if !matches!(next.rarity, ItemRarity::Normal | ItemRarity::Magic) {
                return Err("Orb of Alchemy requires a Normal or Magic item.".to_string());
            }
            let was_magic = next.rarity == ItemRarity::Magic;
            action_label = "Orb of Alchemy".to_string();
            materials.push(resolve_material("Orb of Alchemy", 1.0, economy, rates));
            if was_magic {
                let mut kept = Vec::with_capacity(next.modifiers.len());
                for m in next.modifiers.drain(..) {
                    if m.is_fractured
                        || matches!(
                            m.kind,
                            ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
                        )
                    {
                        kept.push(m);
                    } else {
                        removed_mods.push(m.text);
                    }
                }
                next.modifiers = kept;
            }
            next.rarity = ItemRarity::Rare;
            recount_slots(&mut next, &pool);
            for (i, side) in [
                Some(ModSide::Prefix),
                Some(ModSide::Prefix),
                Some(ModSide::Suffix),
                Some(ModSide::Suffix),
            ]
            .into_iter()
            .enumerate()
            {
                if let Some(m) = add_one_mod(&mut rng, &mut next, &pool, side, 0, None, false, step_index, i) {
                    added_mods.push(m);
                }
            }
            summary = if was_magic {
                format!(
                    "Wiped {} Magic mod(s) and upgraded Magic → Rare with {} fresh modifiers.",
                    removed_mods.len(),
                    added_mods.len()
                )
            } else {
                format!("Upgraded Normal → Rare with {} modifiers.", added_mods.len())
            };
        }
        "essence" | "greater_essence" => {
            if next.rarity != ItemRarity::Magic {
                return Err("In PoE 2 0.3.0+, Essences and Greater Essences require a Magic item (Magic → Rare).".to_string());
            }
            let default_ess = if action.action_id == "greater_essence" {
                "Greater Essence of Speed"
            } else {
                "Essence of Speed"
            };
            let ess_name = action
                .essence_name
                .clone()
                .unwrap_or_else(|| default_ess.to_string());
            action_label = ess_name.clone();
            materials.push(resolve_material(&ess_name, 1.0, economy, rates));
            next.rarity = ItemRarity::Rare;
            recount_slots(&mut next, &pool);
            if let Some(m) = add_one_mod(&mut rng, &mut next, &pool, None, 0, Some(&ess_name), false, step_index, 0) {
                added_mods.push(m);
                summary = format!("Upgraded Magic → Rare with guaranteed {ess_name} tag.");
            } else {
                succeeded = false;
                summary = format!("No available modifier matched {ess_name} on this item.");
            }
        }
        "perfect_essence" => {
            if next.rarity != ItemRarity::Rare {
                return Err("Perfect Essence requires a Rare item (PoE 2 0.3.0+ replacement mechanic).".to_string());
            }
            let p_ess = action
                .essence_name
                .clone()
                .unwrap_or_else(|| "Perfect Essence of Speed".to_string());
            let lookup_name = p_ess.replacen("Perfect Essence", "Greater Essence", 1);
            action_label = p_ess.clone();
            materials.push(resolve_material(&p_ess, 1.0, economy, rates));

            if let Some(rem) = remove_one_mod(&mut rng, &mut next, &pool, None, false, false) {
                removed_mods.push(rem);
                if let Some(add) = add_one_mod(&mut rng, &mut next, &pool, None, 0, Some(&lookup_name), false, step_index, 0) {
                    added_mods.push(add);
                    summary = format!("Replaced 1 mod with guaranteed {p_ess} tag.");
                } else {
                    succeeded = false;
                    summary = format!("Removed 1 mod, but no eligible {p_ess} mod was available to add.");
                }
            } else {
                return Err("No eligible non-fractured modifier available to replace with Perfect Essence.".to_string());
            }
        }
        "fracturing_orb" => {
            if next.rarity != ItemRarity::Rare {
                return Err("Fracturing Orb requires a Rare item.".to_string());
            }
            if next.modifiers.iter().any(|m| m.is_fractured) {
                return Err("This item already has a Fractured modifier.".to_string());
            }
            let eligible: Vec<usize> = next
                .modifiers
                .iter()
                .enumerate()
                .filter(|(_, m)| {
                    matches!(
                        m.kind,
                        ModifierKind::Prefix | ModifierKind::Suffix | ModifierKind::Explicit
                    )
                })
                .map(|(i, _)| i)
                .collect();
            if eligible.len() < 4 {
                return Err(format!(
                    "Fracturing Orb requires at least 4 non-desecrated explicit modifiers (currently {}).",
                    eligible.len()
                ));
            }
            action_label = "Fracturing Orb".to_string();
            materials.push(resolve_material("Fracturing Orb", 1.0, economy, rates));
            let pick = eligible[rng.gen_range(eligible.len())];
            next.modifiers[pick].is_fractured = true;
            let locked_text = next.modifiers[pick].text.clone();
            added_mods.push(format!("Fractured (locked): {locked_text}"));
            summary = format!("Fractured and permanently locked: {locked_text}");
        }
        "exalt" | "greater_exalt" | "perfect_exalt" | "omen_sinistral_exalt" | "omen_dextral_exalt" | "omen_greater_exalt" => {
            if next.rarity != ItemRarity::Rare {
                return Err("Exalted Orb requires a Rare item.".to_string());
            }
            let open_p = next.open_prefixes.unwrap_or(0);
            let open_s = next.open_suffixes.unwrap_or(0);
            let forced_side = match action.action_id.as_str() {
                "omen_sinistral_exalt" => Some(ModSide::Prefix),
                "omen_dextral_exalt" => Some(ModSide::Suffix),
                _ => None,
            };
            if forced_side == Some(ModSide::Prefix) && open_p == 0 {
                return Err("No open Prefix slots remaining.".to_string());
            }
            if forced_side == Some(ModSide::Suffix) && open_s == 0 {
                return Err("No open Suffix slots remaining.".to_string());
            }
            if open_p == 0 && open_s == 0 {
                return Err("No open affix slots remaining (item is 6/6).".to_string());
            }

            let (orb_name, floor, rolls) = match action.action_id.as_str() {
                "greater_exalt" => ("Greater Exalted Orb", 35u32, 1usize),
                "perfect_exalt" => ("Perfect Exalted Orb", 50u32, 1usize),
                "omen_greater_exalt" => ("Exalted Orb", 0u32, 2usize),
                _ => ("Exalted Orb", 0u32, 1usize),
            };
            if action.action_id == "omen_sinistral_exalt" {
                materials.push(resolve_material("Omen of Sinistral Exaltation", 1.0, economy, rates));
                action_label = "Omen of Sinistral Exaltation + Exalted Orb".to_string();
            } else if action.action_id == "omen_dextral_exalt" {
                materials.push(resolve_material("Omen of Dextral Exaltation", 1.0, economy, rates));
                action_label = "Omen of Dextral Exaltation + Exalted Orb".to_string();
            } else if action.action_id == "omen_greater_exalt" {
                materials.push(resolve_material("Omen of Greater Exaltation", 1.0, economy, rates));
                action_label = "Omen of Greater Exaltation + Exalted Orb".to_string();
            } else {
                action_label = orb_name.to_string();
            }
            materials.push(resolve_material(orb_name, 1.0, economy, rates));

            for i in 0..rolls {
                if let Some(m) = add_one_mod(&mut rng, &mut next, &pool, forced_side, floor, None, false, step_index, i) {
                    added_mods.push(m);
                }
            }
            summary = format!("Slammed {} new modifier(s) with {action_label}.", added_mods.len());
        }
        "chaos" | "greater_chaos" | "perfect_chaos" | "omen_whittling" | "omen_sinistral_erasure" | "omen_dextral_erasure" => {
            if next.rarity != ItemRarity::Rare {
                return Err("Chaos Orb requires a Rare item.".to_string());
            }
            let (orb_name, floor) = match action.action_id.as_str() {
                "greater_chaos" => ("Greater Chaos Orb", 35u32),
                "perfect_chaos" => ("Perfect Chaos Orb", 50u32),
                _ => ("Chaos Orb", 0u32),
            };
            let (side_rem, lowest_only) = match action.action_id.as_str() {
                "omen_whittling" => {
                    materials.push(resolve_material("Omen of Whittling", 1.0, economy, rates));
                    action_label = "Omen of Whittling + Chaos Orb".to_string();
                    (None, true)
                }
                "omen_sinistral_erasure" => {
                    materials.push(resolve_material("Omen of Sinistral Erasure", 1.0, economy, rates));
                    action_label = "Omen of Sinistral Erasure + Chaos Orb".to_string();
                    (Some(ModSide::Prefix), false)
                }
                "omen_dextral_erasure" => {
                    materials.push(resolve_material("Omen of Dextral Erasure", 1.0, economy, rates));
                    action_label = "Omen of Dextral Erasure + Chaos Orb".to_string();
                    (Some(ModSide::Suffix), false)
                }
                _ => {
                    action_label = orb_name.to_string();
                    (None, false)
                }
            };
            materials.push(resolve_material(orb_name, 1.0, economy, rates));

            if let Some(rem) = remove_one_mod(&mut rng, &mut next, &pool, side_rem, lowest_only, false) {
                removed_mods.push(rem);
                if let Some(add) = add_one_mod(&mut rng, &mut next, &pool, None, floor, None, false, step_index, 0) {
                    added_mods.push(add);
                }
                summary = format!("Replaced 1 modifier using {action_label}.");
            } else {
                return Err("No eligible non-fractured modifier available to remove.".to_string());
            }
        }
        "annul" | "omen_sinistral_annul" | "omen_dextral_annul" | "omen_light_annul" => {
            if !matches!(next.rarity, ItemRarity::Magic | ItemRarity::Rare) {
                return Err("Orb of Annulment requires a Magic or Rare item.".to_string());
            }
            let (side_rem, desecrated_only) = match action.action_id.as_str() {
                "omen_sinistral_annul" => {
                    materials.push(resolve_material("Omen of Sinistral Annulment", 1.0, economy, rates));
                    action_label = "Omen of Sinistral Annulment + Orb of Annulment".to_string();
                    (Some(ModSide::Prefix), false)
                }
                "omen_dextral_annul" => {
                    materials.push(resolve_material("Omen of Dextral Annulment", 1.0, economy, rates));
                    action_label = "Omen of Dextral Annulment + Orb of Annulment".to_string();
                    (Some(ModSide::Suffix), false)
                }
                "omen_light_annul" => {
                    materials.push(resolve_material("Omen of Light", 1.0, economy, rates));
                    action_label = "Omen of Light + Orb of Annulment".to_string();
                    (None, true)
                }
                _ => {
                    action_label = "Orb of Annulment".to_string();
                    (None, false)
                }
            };
            materials.push(resolve_material("Orb of Annulment", 1.0, economy, rates));

            if let Some(rem) = remove_one_mod(&mut rng, &mut next, &pool, side_rem, false, desecrated_only) {
                removed_mods.push(rem);
                summary = format!("Removed 1 modifier using {action_label}.");
            } else if desecrated_only {
                return Err("This item has no Desecrated modifier for Omen of Light to remove.".to_string());
            } else {
                return Err("No eligible non-fractured modifier available to annul.".to_string());
            }
        }
        "desecrate" | "omen_sinistral_desecrate" | "omen_dextral_desecrate" => {
            if next.rarity != ItemRarity::Rare {
                return Err("Abyssal Desecration requires a Rare item.".to_string());
            }
            if next.modifiers.iter().any(|m| m.kind == ModifierKind::Desecrated) {
                return Err("Item already has a Desecrated modifier. Strip it first with Omen of Light + Annulment.".to_string());
            }
            let bone = desecrated_bone_for_class(classify_item_pool(&next));
            let forced_side = match action.action_id.as_str() {
                "omen_sinistral_desecrate" => {
                    materials.push(resolve_material("Omen of Sinistral Necromancy", 1.0, economy, rates));
                    action_label = format!("Omen of Sinistral Necromancy + {bone}");
                    Some(ModSide::Prefix)
                }
                "omen_dextral_desecrate" => {
                    materials.push(resolve_material("Omen of Dextral Necromancy", 1.0, economy, rates));
                    action_label = format!("Omen of Dextral Necromancy + {bone}");
                    Some(ModSide::Suffix)
                }
                _ => {
                    action_label = format!("{bone} (Desecrate)");
                    None
                }
            };
            materials.push(resolve_material(bone, 1.0, economy, rates));

            // If item has no open slot on target side, remove a random mod first
            let needs_slot = match forced_side {
                Some(ModSide::Prefix) => next.open_prefixes.unwrap_or(0) == 0,
                Some(ModSide::Suffix) => next.open_suffixes.unwrap_or(0) == 0,
                None => next.open_prefixes.unwrap_or(0) == 0 && next.open_suffixes.unwrap_or(0) == 0,
            };
            if needs_slot {
                if let Some(rem) = remove_one_mod(&mut rng, &mut next, &pool, forced_side, false, false) {
                    removed_mods.push(rem);
                }
            }

            if let Some(add) = add_one_mod(&mut rng, &mut next, &pool, forced_side, 0, None, true, step_index, 0) {
                added_mods.push(add);
                summary = format!("Unveiled an Abyssal Desecrated modifier using {action_label}.");
            } else if let Some(add) = add_one_mod(&mut rng, &mut next, &pool, forced_side, 0, None, false, step_index, 0) {
                added_mods.push(add);
                summary = format!("Added a modifier via {action_label}.");
            } else {
                succeeded = false;
                summary = "No open slot or eligible Desecrated modifier available.".to_string();
            }
        }
        other => return Err(format!("Unknown crafting simulator action `{other}`.")),
    }

    let step_cost: f64 = materials.iter().map(|m| m.total_price_exalted).sum();
    let total_cost = round2(previous_total_cost_exalted + step_cost);

    Ok(CraftSimResponse {
        updated_item: next,
        outcome: CraftSimStepOutcome {
            step_index,
            action_label,
            materials,
            step_cost_exalted: round2(step_cost),
            step_cost_label: rates.format_exalted(step_cost),
            added_mods,
            removed_mods,
            summary,
            succeeded,
        },
        total_cost_exalted: total_cost,
        total_cost_label: rates.format_exalted(total_cost),
    })
}
