use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::parser::{ItemRarity, ModifierKind, ParsedItem};
use crate::valuation::{CurrencyRates, EconomySnapshot};

use super::mod_pool::{
    build_mod_pool_for_item, estimate_existing_mod_ilvl, match_modifier_to_group, ModGroupDef,
};
use super::models::{CostBucket, ModSide, MonteCarloRequest, MonteCarloResult};
use super::route_solver::resolve_material;

struct FastRng {
    state: u64,
}

impl FastRng {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Self {
            state: if nanos == 0 { 0xCAFE_BABE_1234_5678 } else { nanos },
        }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    #[inline]
    fn gen_range(&mut self, n: usize) -> usize {
        if n <= 1 {
            return 0;
        }
        (self.next_u64() as usize) % n
    }
}

#[derive(Clone)]
struct SimSlotMod {
    group_idx: Option<usize>,
    side: ModSide,
    tier: u32,
    ilvl_req: u32,
    is_fractured: bool,
}

#[derive(Clone, Copy)]
struct TargetSpec {
    group_idx: usize,
    side: ModSide,
    max_tier: Option<u32>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn roll_mod_from_pool(
    rng: &mut FastRng,
    pool: &[ModGroupDef],
    occupied_flags: &[bool],
    ilvl: u32,
    side_filter: Option<ModSide>,
    mod_level_floor: u32,
    essence_filter: Option<&str>,
) -> Option<(usize, u32, u32)> {
    let mut total_w: u64 = 0;
    for (idx, g) in pool.iter().enumerate() {
        if g.is_desecrated || occupied_flags[idx] {
            continue;
        }
        if let Some(s) = side_filter {
            if g.side != s {
                continue;
            }
        }
        if let Some(ess) = essence_filter {
            let ok = g
                .essence_name
                .as_deref()
                .map(|e| e.eq_ignore_ascii_case(ess))
                .unwrap_or(false)
                || g.greater_essence_name
                    .as_deref()
                    .map(|e| e.eq_ignore_ascii_case(ess))
                    .unwrap_or(false);
            if !ok {
                continue;
            }
        }
        for tier in &g.tiers {
            if tier.min_ilvl <= ilvl && tier.min_ilvl >= mod_level_floor {
                total_w += tier.weight as u64;
            }
        }
    }
    if total_w == 0 {
        return None;
    }

    let mut roll = rng.next_u64() % total_w;
    for (idx, g) in pool.iter().enumerate() {
        if g.is_desecrated || occupied_flags[idx] {
            continue;
        }
        if let Some(s) = side_filter {
            if g.side != s {
                continue;
            }
        }
        if let Some(ess) = essence_filter {
            let ok = g
                .essence_name
                .as_deref()
                .map(|e| e.eq_ignore_ascii_case(ess))
                .unwrap_or(false)
                || g.greater_essence_name
                    .as_deref()
                    .map(|e| e.eq_ignore_ascii_case(ess))
                    .unwrap_or(false);
            if !ok {
                continue;
            }
        }
        for tier in &g.tiers {
            if tier.min_ilvl <= ilvl && tier.min_ilvl >= mod_level_floor {
                if roll < tier.weight as u64 {
                    return Some((idx, tier.tier, tier.min_ilvl));
                }
                roll -= tier.weight as u64;
            }
        }
    }
    None
}

fn targets_satisfied(mods: &[SimSlotMod], targets: &[TargetSpec]) -> bool {
    targets.iter().all(|t| {
        mods.iter().any(|m| {
            m.group_idx == Some(t.group_idx)
                && t.max_tier.map(|mt| m.tier <= mt).unwrap_or(true)
        })
    })
}

fn missing_target_side(mods: &[SimSlotMod], targets: &[TargetSpec]) -> Option<ModSide> {
    let mut need_p = false;
    let mut need_s = false;
    for t in targets {
        let hit = mods.iter().any(|m| {
            m.group_idx == Some(t.group_idx)
                && t.max_tier.map(|mt| m.tier <= mt).unwrap_or(true)
        });
        if !hit {
            match t.side {
                ModSide::Prefix => need_p = true,
                ModSide::Suffix => need_s = true,
            }
        }
    }
    match (need_p, need_s) {
        (true, false) => Some(ModSide::Prefix),
        (false, true) => Some(ModSide::Suffix),
        _ => None,
    }
}

/// Runs a fast Monte Carlo simulation (default 1,500 trials) to estimate median, mean, P25, and P90
/// crafting costs and step counts for hitting 1–3 target modifiers simultaneously.
pub fn run_monte_carlo_craft(
    item: &ParsedItem,
    req: &MonteCarloRequest,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Result<MonteCarloResult, String> {
    if item.flags.corrupted || item.flags.mirrored {
        return Err("Corrupted or Mirrored items cannot be simulated.".to_string());
    }
    if matches!(
        item.rarity,
        ItemRarity::Unique | ItemRarity::Currency | ItemRarity::Gem | ItemRarity::Quest
    ) {
        return Err("Only Normal, Magic, and Rare equipment can be simulated.".to_string());
    }
    if req.targets.is_empty() || req.targets.len() > 3 {
        return Err("Select between 1 and 3 target modifiers for Monte Carlo simulation.".to_string());
    }

    let pool = build_mod_pool_for_item(item);
    let ilvl = item.item_level.unwrap_or(82);
    let idx_by_id: HashMap<&str, usize> = pool
        .iter()
        .enumerate()
        .map(|(i, g)| (g.id.as_str(), i))
        .collect();

    let mut targets = Vec::new();
    let mut target_summaries = Vec::new();
    let mut warnings = Vec::new();

    for t in &req.targets {
        let Some(&g_idx) = idx_by_id.get(t.mod_group_id.as_str()) else {
            return Err(format!("Target modifier `{}` is not valid for this item.", t.mod_group_id));
        };
        let g = &pool[g_idx];
        if g.is_desecrated {
            return Err(format!(
                "`{}` is a Desecrated mod — use the single-mod Route Planner for Abyssal Desecration odds.",
                g.label
            ));
        }
        let has_tier = g
            .tiers
            .iter()
            .any(|tier| tier.min_ilvl <= ilvl && t.max_tier.map(|mt| tier.tier <= mt).unwrap_or(true));
        if !has_tier {
            return Err(format!(
                "Item Level {ilvl} cannot roll `{}` at the requested tier.",
                g.label
            ));
        }
        targets.push(TargetSpec {
            group_idx: g_idx,
            side: g.side,
            max_tier: t.max_tier,
        });
        let tier_txt = t
            .max_tier
            .map(|mt| if mt == 1 { "T1 Only".to_string() } else { format!("T1–T{mt}") })
            .unwrap_or_else(|| "Any Tier".to_string());
        target_summaries.push(format!("{} ({})", g.label, tier_txt));
    }

    // Build initial state from the user's item
    let mut initial_mods: Vec<SimSlotMod> = Vec::new();
    for m in &item.modifiers {
        if matches!(
            m.kind,
            ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
        ) {
            continue;
        }
        let g = match_modifier_to_group(m, &pool);
        let g_idx = g.and_then(|grp| idx_by_id.get(grp.id.as_str()).copied());
        let side = match m.kind {
            ModifierKind::Prefix => ModSide::Prefix,
            ModifierKind::Suffix => ModSide::Suffix,
            _ => g.map(|grp| grp.side).unwrap_or(ModSide::Prefix),
        };
        let req_lvl = estimate_existing_mod_ilvl(m, g, ilvl).unwrap_or(50);
        initial_mods.push(SimSlotMod {
            group_idx: g_idx,
            side,
            tier: m.tier.unwrap_or(3),
            ilvl_req: req_lvl,
            is_fractured: m.is_fractured,
        });
    }

    let strategy = req.strategy.trim().to_ascii_lowercase();
    let (strategy_label, mod_floor, use_omens, use_essence) = match strategy.as_str() {
        "greater_orbs" => ("Greater Orbs (iLvl 35+ Floor)", 35u32, false, false),
        "perfect_orbs" => ("Perfect Orbs (iLvl 50+ Floor)", 50u32, false, false),
        "omen_assisted" => ("Omen-Assisted (Side-Lock + Whittling)", 0u32, true, false),
        "essence_starter" => ("Essence Starter → Exalt / Chaos", 0u32, false, true),
        _ => ("Standard Currency (Exalt + Chaos)", 0u32, false, false),
    };

    // Pre-resolve unit currency costs once
    let c_trans = resolve_material("Orb of Transmutation", 1.0, economy, rates).unit_price_exalted;
    let c_aug = resolve_material("Orb of Augmentation", 1.0, economy, rates).unit_price_exalted;
    let c_regal = resolve_material(
        match mod_floor {
            35 => "Greater Regal Orb",
            50 => "Perfect Regal Orb",
            _ => "Regal Orb",
        },
        1.0,
        economy,
        rates,
    )
    .unit_price_exalted;
    let c_exalt = resolve_material(
        match mod_floor {
            35 => "Greater Exalted Orb",
            50 => "Perfect Exalted Orb",
            _ => "Exalted Orb",
        },
        1.0,
        economy,
        rates,
    )
    .unit_price_exalted;
    let c_chaos = resolve_material(
        match mod_floor {
            35 => "Greater Chaos Orb",
            50 => "Perfect Chaos Orb",
            _ => "Chaos Orb",
        },
        1.0,
        economy,
        rates,
    )
    .unit_price_exalted;
    let c_sin_ex = resolve_material("Omen of Sinistral Exaltation", 1.0, economy, rates).unit_price_exalted;
    let c_dex_ex = resolve_material("Omen of Dextral Exaltation", 1.0, economy, rates).unit_price_exalted;
    let c_whittle = resolve_material("Omen of Whittling", 1.0, economy, rates).unit_price_exalted;

    // Optional Essence cost for first target that has one
    let starter_essence = if use_essence {
        targets.iter().find_map(|t| {
            let g = &pool[t.group_idx];
            g.essence_name
                .clone()
                .zip(g.greater_essence_name.clone())
        })
    } else {
        None
    };
    let c_ess = starter_essence
        .as_ref()
        .map(|(e, _)| resolve_material(e, 1.0, economy, rates).unit_price_exalted)
        .unwrap_or(4.0);
    let c_g_ess = starter_essence
        .as_ref()
        .map(|(_, ge)| resolve_material(ge, 1.0, economy, rates).unit_price_exalted)
        .unwrap_or(20.0);

    let trials = req.trials.unwrap_or(1500).clamp(200, 3000);
    let max_steps_per_trial: usize = 260;

    let mut rng = FastRng::new();
    let mut costs: Vec<f64> = Vec::with_capacity(trials);
    let mut steps_vec: Vec<f64> = Vec::with_capacity(trials);
    let mut successes = 0usize;

    let mut occupied = vec![false; pool.len()];

    for _ in 0..trials {
        let mut rarity = item.rarity.clone();
        let mut mods = initial_mods.clone();
        let mut cost = 0.0f64;
        let mut steps = 0usize;

        while steps < max_steps_per_trial {
            if targets_satisfied(&mods, &targets) {
                successes += 1;
                break;
            }

            // Rebuild occupied bitmap
            occupied.fill(false);
            let mut p_cnt = 0usize;
            let mut s_cnt = 0usize;
            for m in &mods {
                if let Some(gi) = m.group_idx {
                    occupied[gi] = true;
                }
                match m.side {
                    ModSide::Prefix => p_cnt += 1,
                    ModSide::Suffix => s_cnt += 1,
                }
            }

            steps += 1;

            match rarity {
                ItemRarity::Normal => {
                    rarity = ItemRarity::Magic;
                    if let Some((ref ess_name, _)) = starter_essence {
                        cost += c_ess;
                        if let Some((gi, tier, req_l)) =
                            roll_mod_from_pool(&mut rng, &pool, &occupied, ilvl, None, 0, Some(ess_name))
                        {
                            mods.push(SimSlotMod {
                                group_idx: Some(gi),
                                side: pool[gi].side,
                                tier,
                                ilvl_req: req_l,
                                is_fractured: false,
                            });
                        }
                    } else {
                        cost += c_trans;
                        if let Some((gi, tier, req_l)) =
                            roll_mod_from_pool(&mut rng, &pool, &occupied, ilvl, None, 0, None)
                        {
                            mods.push(SimSlotMod {
                                group_idx: Some(gi),
                                side: pool[gi].side,
                                tier,
                                ilvl_req: req_l,
                                is_fractured: false,
                            });
                        }
                    }
                }
                ItemRarity::Magic => {
                    if mods.len() < 2 && starter_essence.is_none() {
                        cost += c_aug;
                        let side = if p_cnt == 0 {
                            Some(ModSide::Prefix)
                        } else {
                            Some(ModSide::Suffix)
                        };
                        if let Some((gi, tier, req_l)) =
                            roll_mod_from_pool(&mut rng, &pool, &occupied, ilvl, side, 0, None)
                        {
                            mods.push(SimSlotMod {
                                group_idx: Some(gi),
                                side: pool[gi].side,
                                tier,
                                ilvl_req: req_l,
                                is_fractured: false,
                            });
                        }
                    } else {
                        rarity = ItemRarity::Rare;
                        if let Some((_, ref g_ess)) = starter_essence {
                            cost += c_g_ess;
                            if let Some((gi, tier, req_l)) =
                                roll_mod_from_pool(&mut rng, &pool, &occupied, ilvl, None, 0, Some(g_ess))
                            {
                                mods.push(SimSlotMod {
                                    group_idx: Some(gi),
                                    side: pool[gi].side,
                                    tier,
                                    ilvl_req: req_l,
                                    is_fractured: false,
                                });
                            }
                        } else {
                            cost += c_regal;
                            if let Some((gi, tier, req_l)) =
                                roll_mod_from_pool(&mut rng, &pool, &occupied, ilvl, None, mod_floor, None)
                            {
                                mods.push(SimSlotMod {
                                    group_idx: Some(gi),
                                    side: pool[gi].side,
                                    tier,
                                    ilvl_req: req_l,
                                    is_fractured: false,
                                });
                            }
                        }
                    }
                }
                _ => {
                    // Rare crafting loop
                    let open_p = 3usize.saturating_sub(p_cnt);
                    let open_s = 3usize.saturating_sub(s_cnt);
                    let needed_side = missing_target_side(&mods, &targets);

                    let can_exalt_needed = match needed_side {
                        Some(ModSide::Prefix) => open_p > 0,
                        Some(ModSide::Suffix) => open_s > 0,
                        None => open_p > 0 || open_s > 0,
                    };

                    if can_exalt_needed {
                        let forced_side = if use_omens && open_p > 0 && open_s > 0 {
                            match needed_side {
                                Some(ModSide::Prefix) => {
                                    cost += c_sin_ex;
                                    Some(ModSide::Prefix)
                                }
                                Some(ModSide::Suffix) => {
                                    cost += c_dex_ex;
                                    Some(ModSide::Suffix)
                                }
                                None => None,
                            }
                        } else if open_p > 0 && open_s == 0 {
                            Some(ModSide::Prefix)
                        } else if open_s > 0 && open_p == 0 {
                            Some(ModSide::Suffix)
                        } else {
                            None
                        };
                        cost += c_exalt;
                        if let Some((gi, tier, req_l)) =
                            roll_mod_from_pool(&mut rng, &pool, &occupied, ilvl, forced_side, mod_floor, None)
                                .or_else(|| {
                                    roll_mod_from_pool(&mut rng, &pool, &occupied, ilvl, forced_side, 0, None)
                                })
                        {
                            mods.push(SimSlotMod {
                                group_idx: Some(gi),
                                side: pool[gi].side,
                                tier,
                                ilvl_req: req_l,
                                is_fractured: false,
                            });
                        }
                    } else {
                        // Replace 1 non-fractured mod via Chaos (or Omen of Whittling when enabled)
                        let removable_indices: Vec<usize> = mods
                            .iter()
                            .enumerate()
                            .filter(|(_, m)| !m.is_fractured)
                            .map(|(i, _)| i)
                            .collect();
                        if removable_indices.is_empty() {
                            break;
                        }

                        let remove_idx = if use_omens {
                            // Use Omen of Whittling if lowest-iLvl removable mod is NOT one of our satisfied targets
                            let lowest_i = *removable_indices
                                .iter()
                                .min_by_key(|&&i| mods[i].ilvl_req)
                                .unwrap();
                            let lowest_is_target = targets.iter().any(|t| {
                                mods[lowest_i].group_idx == Some(t.group_idx)
                                    && t.max_tier.map(|mt| mods[lowest_i].tier <= mt).unwrap_or(true)
                            });
                            if !lowest_is_target {
                                cost += c_whittle;
                                lowest_i
                            } else {
                                removable_indices[rng.gen_range(removable_indices.len())]
                            }
                        } else {
                            removable_indices[rng.gen_range(removable_indices.len())]
                        };

                        let removed = mods.remove(remove_idx);
                        if let Some(gi) = removed.group_idx {
                            occupied[gi] = false;
                        }
                        cost += c_chaos;

                        // Recount open sides after removal
                        let new_p = mods.iter().filter(|m| m.side == ModSide::Prefix).count();
                        let new_s = mods.iter().filter(|m| m.side == ModSide::Suffix).count();
                        let add_side = if new_p < 3 && new_s >= 3 {
                            Some(ModSide::Prefix)
                        } else if new_s < 3 && new_p >= 3 {
                            Some(ModSide::Suffix)
                        } else {
                            None
                        };
                        if let Some((gi, tier, req_l)) =
                            roll_mod_from_pool(&mut rng, &pool, &occupied, ilvl, add_side, mod_floor, None)
                                .or_else(|| {
                                    roll_mod_from_pool(&mut rng, &pool, &occupied, ilvl, add_side, 0, None)
                                })
                        {
                            mods.push(SimSlotMod {
                                group_idx: Some(gi),
                                side: pool[gi].side,
                                tier,
                                ilvl_req: req_l,
                                is_fractured: false,
                            });
                        }
                    }
                }
            }
        }

        if targets_satisfied(&mods, &targets) {
            costs.push(cost);
            steps_vec.push(steps as f64);
        }
    }

    let success_rate_pct = round1((successes as f64 / trials as f64) * 100.0);
    if successes == 0 {
        warnings.push(format!(
            "0/{trials} trials hit this exact combination within {max_steps_per_trial} steps. Try relaxing a tier filter (e.g., T1–T2 instead of T1 Only) or using Perfect Orbs / Omen-Assisted."
        ));
        return Ok(MonteCarloResult {
            trials_run: trials,
            successes: 0,
            success_rate_pct: 0.0,
            strategy_label: strategy_label.to_string(),
            target_summaries,
            median_cost_exalted: 0.0,
            median_cost_label: "N/A".to_string(),
            mean_cost_exalted: 0.0,
            mean_cost_label: "N/A".to_string(),
            p25_cost_exalted: 0.0,
            p25_cost_label: "N/A".to_string(),
            p90_cost_exalted: 0.0,
            p90_cost_label: "N/A".to_string(),
            median_steps: 0.0,
            mean_steps: 0.0,
            distribution: Vec::new(),
            warnings,
        });
    }

    if success_rate_pct < 70.0 {
        warnings.push(format!(
            "Only {success_rate_pct:.1}% of trials succeeded within {max_steps_per_trial} steps — true average cost for this combination is even higher than the completed-trial median."
        ));
    }

    costs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    steps_vec.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let p25 = percentile(&costs, 0.25);
    let p50 = percentile(&costs, 0.50);
    let p90 = percentile(&costs, 0.90);
    let mean = costs.iter().sum::<f64>() / costs.len() as f64;
    let med_steps = percentile(&steps_vec, 0.50);
    let mean_steps = steps_vec.iter().sum::<f64>() / steps_vec.len() as f64;

    // Build 5 clean histogram buckets up to P95
    let cap = percentile(&costs, 0.95).max(p50 * 1.5).max(1.0);
    let step_w = cap / 5.0;
    let mut distribution = Vec::with_capacity(5);
    for b in 0..5 {
        let lo = b as f64 * step_w;
        let hi = if b == 4 { f64::INFINITY } else { (b + 1) as f64 * step_w };
        let cnt = costs
            .iter()
            .filter(|&&c| c >= lo && (c < hi || (b == 4 && c >= lo)))
            .count();
        let label = if b == 4 {
            format!("{}+", rates.format_exalted(lo))
        } else {
            format!("{}–{}", rates.format_exalted(lo), rates.format_exalted(hi))
        };
        distribution.push(CostBucket {
            label,
            count: cnt,
            pct: round1((cnt as f64 / costs.len() as f64) * 100.0),
        });
    }

    Ok(MonteCarloResult {
        trials_run: trials,
        successes,
        success_rate_pct,
        strategy_label: strategy_label.to_string(),
        target_summaries,
        median_cost_exalted: round2(p50),
        median_cost_label: rates.format_exalted(p50),
        mean_cost_exalted: round2(mean),
        mean_cost_label: rates.format_exalted(mean),
        p25_cost_exalted: round2(p25),
        p25_cost_label: rates.format_exalted(p25),
        p90_cost_exalted: round2(p90),
        p90_cost_label: rates.format_exalted(p90),
        median_steps: round1(med_steps),
        mean_steps: round1(mean_steps),
        distribution,
        warnings,
    })
}
