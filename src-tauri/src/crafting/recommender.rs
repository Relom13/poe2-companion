use std::collections::HashSet;

use crate::parser::{ItemRarity, ModifierKind, ParsedItem, ParsedModifier};
use crate::valuation::archetypes::is_dead_or_filler_mod;
use crate::valuation::{CurrencyRates, EconomySnapshot};

use super::mod_pool::{
    classify_item_pool, estimate_existing_mod_ilvl, match_modifier_to_group, DefenceProfile,
    ItemPoolClass, ModGroupDef,
};
use super::models::{
    CraftingRecommendation, ExistingModAssessment, ModSide, RecommendationKind,
    RecommendationPriority,
};
use super::route_solver::{plan_add_routes, plan_remove_routes};

pub fn detect_item_archetype(item: &ParsedItem) -> String {
    let class = classify_item_pool(item);
    let def = DefenceProfile::from_item(item);
    match class {
        ItemPoolClass::BodyArmour | ItemPoolClass::Helmet | ItemPoolClass::Gloves | ItemPoolClass::Boots | ItemPoolClass::Shield => {
            if def.has_es && !def.has_armour && !def.has_evasion {
                "Pure Energy Shield Defence".to_string()
            } else if def.has_evasion && !def.has_armour && !def.has_es {
                "Pure Evasion Defence".to_string()
            } else if def.has_armour && !def.has_evasion && !def.has_es {
                "Pure Armour Defence".to_string()
            } else if def.has_es || def.has_evasion || def.has_armour {
                format!("Hybrid {} Defence", def.label())
            } else {
                "General Armour".to_string()
            }
        }
        ItemPoolClass::Focus => "Caster Energy Shield Off-Hand".to_string(),
        ItemPoolClass::Trap => "Trap Weapon".to_string(),
        ItemPoolClass::Bow | ItemPoolClass::Crossbow | ItemPoolClass::MartialMelee => {
            let has_phys = item.modifiers.iter().any(|m| {
                let n = m.normalized_text.to_ascii_lowercase();
                n.contains("physical damage")
            });
            let has_ele = item.modifiers.iter().any(|m| {
                let n = m.normalized_text.to_ascii_lowercase();
                n.contains("fire damage") || n.contains("cold damage") || n.contains("lightning damage")
            });
            if has_phys && !has_ele {
                "Physical Martial Weapon".to_string()
            } else if has_ele && !has_phys {
                "Elemental Martial Weapon".to_string()
            } else if has_phys && has_ele {
                "Hybrid Phys / Elemental Weapon".to_string()
            } else {
                "Martial Attack Weapon".to_string()
            }
        }
        ItemPoolClass::Wand | ItemPoolClass::Staff => "Spellcaster Weapon".to_string(),
        ItemPoolClass::Sceptre => "Minion / Aura Spirit Sceptre".to_string(),
        ItemPoolClass::Ring => "Utility / Damage & Resist Ring".to_string(),
        ItemPoolClass::Amulet => "Skill / Spirit / Scaling Amulet".to_string(),
        ItemPoolClass::Belt => "Life / Resist / Charm Belt".to_string(),
        ItemPoolClass::Quiver => "Bow Attack Scaling Quiver".to_string(),
        ItemPoolClass::Jewel => "Passive Socket Jewel".to_string(),
        ItemPoolClass::Unknown => "General Equipment".to_string(),
    }
}

fn is_breakpoint_mod(m: &ParsedModifier) -> bool {
    let n = m.normalized_text.to_ascii_lowercase();
    if n.contains("charm slot") {
        return m.primary_value.unwrap_or(0.0) >= 2.0;
    }
    n.contains("to level of all")
        || n.contains("to level of ")
        || n.contains("additional arrow")
        || n.contains("increased movement speed")
        || n.contains("to spirit")
}

/// Evaluates every explicit/prefix/suffix modifier currently on the item into Keep / Neutral / Remove.
pub fn assess_existing_mods(
    item: &ParsedItem,
    pool: &[ModGroupDef],
) -> Vec<ExistingModAssessment> {
    let ilvl = item.item_level.unwrap_or(82);

    // First pass: estimate ilvl requirement of all removable mods so we can flag the Whittling target
    let mut min_removable_ilvl = u32::MAX;
    let mut temp: Vec<(&ParsedModifier, Option<&ModGroupDef>, Option<u32>)> = Vec::new();
    for m in &item.modifiers {
        if matches!(
            m.kind,
            ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
        ) {
            continue;
        }
        let g = match_modifier_to_group(m, pool);
        let req = estimate_existing_mod_ilvl(m, g, ilvl);
        if !m.is_fractured {
            if let Some(r) = req {
                if r < min_removable_ilvl {
                    min_removable_ilvl = r;
                }
            }
        }
        temp.push((m, g, req));
    }

    temp.into_iter()
        .map(|(m, g, req)| {
            let side = match m.kind {
                ModifierKind::Prefix => Some(ModSide::Prefix),
                ModifierKind::Suffix => Some(ModSide::Suffix),
                _ => g.map(|grp| grp.side),
            };
            let is_dead = is_dead_or_filler_mod(&m.normalized_text);
            let is_bp = is_breakpoint_mod(m);
            let is_lowest = !m.is_fractured
                && req.map(|r| r <= min_removable_ilvl).unwrap_or(false)
                && min_removable_ilvl < u32::MAX;

            let (verdict, verdict_reason) = if m.is_fractured {
                (
                    "keep".to_string(),
                    "Fractured modifier — permanently locked and immune to Chaos/Annulment."
                        .to_string(),
                )
            } else if is_dead {
                (
                    "remove".to_string(),
                    "Low-demand filler modifier — occupies a valuable affix slot.".to_string(),
                )
            } else if is_bp && m.tier.map(|t| t <= 3).unwrap_or(true) {
                (
                    "keep".to_string(),
                    "High-impact breakpoint modifier — core value driver for this slot."
                        .to_string(),
                )
            } else if matches!(m.tier, Some(1 | 2)) {
                (
                    "keep".to_string(),
                    format!(
                        "Top-tier (T{}) roll — protect this modifier during crafting.",
                        m.tier.unwrap_or(1)
                    ),
                )
            } else if matches!(m.tier, Some(t) if t >= 5) {
                (
                    "remove".to_string(),
                    format!(
                        "Low tier (T{}) — prime candidate to remove or replace via Omen of Whittling / Annulment.",
                        m.tier.unwrap_or(5)
                    ),
                )
            } else if matches!(m.tier, Some(3)) {
                (
                    "keep".to_string(),
                    "Solid mid-high tier (T3) — worth keeping unless pursuing mirror-tier crafts."
                        .to_string(),
                )
            } else {
                (
                    "neutral".to_string(),
                    "Usable modifier — keep on budget crafts or replace later for endgame."
                        .to_string(),
                )
            };

            ExistingModAssessment {
                mod_id: m.id.clone(),
                text: m.text.clone(),
                side,
                tier: m.tier,
                matched_group_id: g.map(|grp| grp.id.clone()),
                estimated_ilvl_req: req,
                is_fractured: m.is_fractured,
                is_desecrated: m.kind == ModifierKind::Desecrated,
                is_lowest_ilvl_target: is_lowest,
                verdict,
                verdict_reason,
            }
        })
        .collect()
}

/// Computes dynamic synergy-boosted priority for each missing modifier group and returns
/// actionable Add, Remove, and Keep recommendations, tailored by optional `build_focus`.
pub fn build_recommendations(
    item: &ParsedItem,
    pool: &[ModGroupDef],
    occupied: &HashSet<String>,
    existing_assessments: &[ExistingModAssessment],
    build_focus: &str,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Vec<CraftingRecommendation> {
    if item.flags.corrupted
        || item.flags.mirrored
        || matches!(
            item.rarity,
            ItemRarity::Unique | ItemRarity::Currency | ItemRarity::Gem | ItemRarity::Quest
        )
    {
        return Vec::new();
    }

    let ilvl = item.item_level.unwrap_or(82);
    let mut recs: Vec<CraftingRecommendation> = Vec::new();

    // 1. REMOVE recommendations (dead/filler or low-tier removable mods)
    for ex in existing_assessments {
        if ex.verdict == "remove" && !ex.is_fractured {
            let remove_plan = plan_remove_routes(item, &ex.mod_id, economy, rates).ok();
            let best_route = remove_plan.as_ref().and_then(|p| {
                // Prefer deterministic Whittling if available, otherwise cheapest low-risk or first route
                p.routes
                    .iter()
                    .find(|r| r.id == "remove_whittling")
                    .or_else(|| p.routes.first())
            });
            let priority = if is_dead_or_filler_mod(&ex.text) || ex.tier.map(|t| t >= 6).unwrap_or(false) {
                RecommendationPriority::High
            } else {
                RecommendationPriority::Medium
            };
            recs.push(CraftingRecommendation {
                kind: RecommendationKind::Remove,
                priority,
                side: ex.side,
                mod_group_id: ex.matched_group_id.clone(),
                existing_mod_id: Some(ex.mod_id.clone()),
                mod_label: ex.text.clone(),
                reason: if ex.is_lowest_ilvl_target {
                    format!(
                        "{} Lowest-iLvl removable mod — Omen of Whittling can safely target it!",
                        ex.verdict_reason
                    )
                } else {
                    ex.verdict_reason.clone()
                },
                best_route_summary: best_route.map(|r| r.name.clone()),
                estimated_cost_label: best_route.map(|r| r.expected_cost_label.clone()),
                estimated_chance_pct: best_route.map(|r| r.success_chance_pct),
                is_fractured: false,
            });
        }
    }

    // 2. ADD recommendations (synergy-aware missing mods)
    let has_flat_es = occupied.contains("flat_es");
    let has_inc_es = occupied.contains("inc_es");
    let has_flat_phys = occupied.contains("flat_phys_dmg");
    let has_inc_phys = occupied.contains("inc_phys_dmg");
    let has_flat_ev = occupied.contains("flat_evasion");
    let has_inc_ev = occupied.contains("inc_evasion");
    let has_flat_ar = occupied.contains("flat_armour");
    let has_inc_ar = occupied.contains("inc_armour");
    let open_p = item.open_prefixes.unwrap_or(1);
    let open_s = item.open_suffixes.unwrap_or(1);

    let already_has_desecrated = item
        .modifiers
        .iter()
        .any(|m| m.kind == ModifierKind::Desecrated);

    let mut add_candidates: Vec<(&ModGroupDef, u16, String)> = Vec::new();
    for g in pool {
        if occupied.contains(&g.id) {
            continue;
        }
        // Desecrated mods require a Rare item and an item can hold at most 1 Desecrated modifier.
        if g.is_desecrated && (item.rarity != ItemRarity::Rare || already_has_desecrated) {
            continue;
        }
        // Must have at least 1 tier rollable at this iLvl
        if !g.tiers.iter().any(|t| t.min_ilvl <= ilvl) {
            continue;
        }
        if g.base_desirability < 65 {
            continue;
        }

        // Apply optional Build Focus filtering / boosting
        let focus = build_focus.trim().to_ascii_lowercase();
        if focus == "es_ci"
            && matches!(
                g.id.as_str(),
                "max_life" | "chaos_res" | "life_regen" | "hybrid_es_life" | "life_leech" | "life_on_kill"
            )
        {
            continue;
        }

        let mut score = g.base_desirability as u16;
        let mut reason = format!(
            "High-demand {} for this slot.",
            match g.side {
                ModSide::Prefix => "Prefix",
                ModSide::Suffix => "Suffix",
            }
        );

        match focus.as_str() {
            "es_ci" => {
                if g.tags.iter().any(|t| t == "energy_shield" || t == "spirit") || g.id == "intelligence" {
                    score += 22;
                    reason = "Core Energy Shield / CI scaling stat for your selected build focus.".to_string();
                }
            }
            "life" => {
                if g.id == "max_life" || g.id == "chaos_res" {
                    score += 20;
                    reason = "Core Life & Chaos survivability stat for your selected build focus.".to_string();
                }
            }
            "phys_attack" => {
                if g.tags.iter().any(|t| t == "physical" || t == "attack" || t == "critical") {
                    score += 18;
                    reason = "High-impact Physical Attack scaling for your selected build focus.".to_string();
                }
            }
            "ele_attack" => {
                if g.tags.iter().any(|t| t == "elemental" && g.tags.iter().any(|x| x == "attack" || x == "damage"))
                    || g.id == "attack_speed"
                    || g.id.contains("crit")
                {
                    score += 18;
                    reason = "High-impact Elemental Attack scaling for your selected build focus.".to_string();
                }
            }
            "spellcaster" => {
                if g.tags.iter().any(|t| t == "caster" || t == "mana" || t == "spirit") || g.id == "plus_spell_skills" {
                    score += 20;
                    reason = "Core Spellcaster DPS / resource scaling for your selected build focus.".to_string();
                }
            }
            "minions" => {
                if g.tags.iter().any(|t| t == "minion" || t == "spirit") {
                    score += 24;
                    reason = "Core Minion & Spirit scaling for your selected build focus.".to_string();
                }
            }
            _ => {}
        }

        // Multiplicative synergy boosts!
        if g.id == "inc_es" && has_flat_es {
            score += 25;
            reason = "Huge multiplicative synergy with your existing Flat Energy Shield!".to_string();
        } else if g.id == "flat_es" && has_inc_es {
            score += 25;
            reason = "Huge multiplicative synergy with your existing % Energy Shield!".to_string();
        } else if g.id == "inc_phys_dmg" && has_flat_phys {
            score += 25;
            reason = "Massive DPS multiplier paired with your existing Flat Physical Damage!".to_string();
        } else if g.id == "flat_phys_dmg" && has_inc_phys {
            score += 25;
            reason = "Massive DPS multiplier paired with your existing % Physical Damage!".to_string();
        } else if g.id == "inc_evasion" && has_flat_ev {
            score += 18;
            reason = "Scales multiplicatively with your existing Flat Evasion Rating.".to_string();
        } else if g.id == "flat_evasion" && has_inc_ev {
            score += 18;
            reason = "Scales multiplicatively with your existing % Evasion Rating.".to_string();
        } else if g.id == "inc_armour" && has_flat_ar {
            score += 18;
            reason = "Scales multiplicatively with your existing Flat Armour.".to_string();
        } else if g.id == "flat_armour" && has_inc_ar {
            score += 18;
            reason = "Scales multiplicatively with your existing % Armour.".to_string();
        } else if g.id == "movement_speed" {
            score += 25;
            reason = "Mandatory core stat on Boots — biggest value and gameplay upgrade.".to_string();
        } else if g.id.starts_with("plus_") {
            score += 20;
            reason = "Skill gem levels are the strongest DPS multiplier in PoE 2.".to_string();
        } else if g.id == "additional_arrows" {
            score += 22;
            reason = "Premium endgame Bow suffix — dramatically boosts clear and single-target.".to_string();
        } else if g.id == "spirit_flat" || g.id == "spirit_pct" {
            score += 16;
            reason = "Unlocks extra persistent buffs/auras — highly sought after in PoE 2.".to_string();
        } else if g.id == "chaos_res" {
            score += 8;
            reason = "Chaos Resistance is scarce and commands a strong premium in endgame.".to_string();
        }

        // Slight boost if the mod's side currently has an open slot
        let side_is_open = match g.side {
            ModSide::Prefix => open_p > 0,
            ModSide::Suffix => open_s > 0,
        };
        if side_is_open {
            score += 6;
        }

        add_candidates.push((g, score, reason));
    }

    add_candidates.sort_by(|a, b| b.1.cmp(&a.1));

    for (g, score, reason) in add_candidates.into_iter().take(5) {
        let plan = plan_add_routes(item, &g.id, None, economy, rates).ok();
        let best_route = plan.as_ref().and_then(|p| p.routes.first());
        let priority = if score >= 105 {
            RecommendationPriority::High
        } else if score >= 88 {
            RecommendationPriority::Medium
        } else {
            RecommendationPriority::Low
        };
        recs.push(CraftingRecommendation {
            kind: RecommendationKind::Add,
            priority,
            side: Some(g.side),
            mod_group_id: Some(g.id.clone()),
            existing_mod_id: None,
            mod_label: g.label.clone(),
            reason,
            best_route_summary: best_route.map(|r| r.name.clone()),
            estimated_cost_label: best_route.map(|r| r.expected_cost_label.clone()),
            estimated_chance_pct: best_route.map(|r| r.success_chance_pct),
            is_fractured: false,
        });
    }

    // 3. KEEP recommendations (top-tier / fractured anchors to protect)
    for ex in existing_assessments.iter().filter(|e| e.verdict == "keep").take(4) {
        recs.push(CraftingRecommendation {
            kind: RecommendationKind::Keep,
            priority: if ex.is_fractured || ex.tier == Some(1) {
                RecommendationPriority::High
            } else {
                RecommendationPriority::Medium
            },
            side: ex.side,
            mod_group_id: ex.matched_group_id.clone(),
            existing_mod_id: Some(ex.mod_id.clone()),
            mod_label: ex.text.clone(),
            reason: ex.verdict_reason.clone(),
            best_route_summary: None,
            estimated_cost_label: None,
            estimated_chance_pct: None,
            is_fractured: ex.is_fractured,
        });
    }

    recs
}
