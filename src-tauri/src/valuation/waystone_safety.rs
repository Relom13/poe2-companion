use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::build_guide::models::Pob2Build;
use crate::parser::models::ParsedItem;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HazardMatch {
    pub id: String,
    pub label: String,
    pub severity: String,
    pub mod_text: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaystoneSafetyReport {
    pub verdict: String,
    pub rip_count: usize,
    pub caution_count: usize,
    pub reward_count: usize,
    pub build_context: Option<String>,
    pub matches: Vec<HazardMatch>,
}

fn re_percent() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(\d+(?:\.\d+)?)\s*%").expect("valid percent regex"))
}

fn is_waystone_like(item: &ParsedItem) -> bool {
    if item.waystone_tier.is_some() {
        return true;
    }
    let ic = item.item_class.trim().to_ascii_lowercase();
    ic == "waystones" || ic == "tablets" || ic == "inscribed ultimatum"
}

fn extract_percent(text: &str) -> Option<f64> {
    re_percent()
        .captures(text)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<f64>().ok())
}

fn format_build_context(build: &Pob2Build) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(chaos_res) = build.summary.chaos_res {
        parts.push(format!("Chaos Res {:.0}%", chaos_res));
    }
    match (build.summary.energy_shield, build.summary.life) {
        (Some(es), Some(life)) if es > life && es > 0.0 => {
            parts.push(format!("ES build ({:.0} ES / {:.0} Life)", es, life));
        }
        (Some(es), None) if es > 0.0 => {
            parts.push(format!("ES {:.0}", es));
        }
        _ => {}
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" · "))
    }
}

fn push_match(
    matches: &mut Vec<HazardMatch>,
    id: &str,
    label: &str,
    default_severity: &str,
    mod_text: &str,
    reason: String,
    custom_hazards: &[String],
) {
    let is_custom_rip = custom_hazards
        .iter()
        .any(|h| h.trim().eq_ignore_ascii_case(id));
    let severity = if is_custom_rip && default_severity != "reward" {
        "rip"
    } else {
        default_severity
    };
    let final_reason = if is_custom_rip && default_severity != "rip" && default_severity != "reward"
    {
        format!("{reason} (marked RIP in your settings)")
    } else {
        reason
    };

    matches.push(HazardMatch {
        id: id.to_string(),
        label: label.to_string(),
        severity: severity.to_string(),
        mod_text: mod_text.to_string(),
        reason: final_reason,
    });
}

/// Evaluates PoE 2 Waystones, Tablets, and Inscribed Ultimatums for RIP/caution hazards
/// and rewarding modifiers, optionally adjusting severity based on the active PoB2 build.
pub fn evaluate_waystone_safety(
    item: &ParsedItem,
    active_build: Option<&Pob2Build>,
    custom_hazards: &[String],
) -> Option<WaystoneSafetyReport> {
    if !is_waystone_like(item) {
        return None;
    }

    let chaos_res = active_build.and_then(|b| b.summary.chaos_res);
    let is_es_build = active_build
        .map(|b| match (b.summary.energy_shield, b.summary.life) {
            (Some(es), Some(life)) => es > life && es > 0.0,
            (Some(es), None) => es > 0.0,
            _ => false,
        })
        .unwrap_or(false);

    let mut matches: Vec<HazardMatch> = Vec::new();

    for m in &item.modifiers {
        let lower = m.text.to_ascii_lowercase();

        // --- RIP Hazards ---
        if lower.contains("cannot regenerate") {
            push_match(
                &mut matches,
                "cannot_regen",
                "No Regeneration",
                "rip",
                &m.text,
                "Disables Life/ES/Mana regeneration completely.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("penetrate")
            && (lower.contains("elemental resistance") || lower.contains("elemental resistances"))
        {
            push_match(
                &mut matches,
                "ele_penetration",
                "Elemental Penetration",
                "rip",
                &m.text,
                "Monsters bypass a large portion of capped elemental resistances.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("maximum player resistances") {
            push_match(
                &mut matches,
                "max_res",
                "Minus Max Resistances",
                "rip",
                &m.text,
                "Lowers your effective resistance cap and massively increases elemental hits."
                    .to_string(),
                custom_hazards,
            );
        }

        if lower.contains("less recovery rate") {
            let pct = extract_percent(&lower).unwrap_or(0.0);
            let is_rip = pct >= 40.0 || is_es_build;
            let severity = if is_rip { "rip" } else { "caution" };
            let reason = if is_es_build {
                "Severely cripples Energy Shield recharge/recovery on ES builds.".to_string()
            } else if pct >= 40.0 {
                format!("Heavy recovery penalty ({pct:.0}% less) makes sustained fights lethal.")
            } else {
                "Reduces Life, Mana, and Energy Shield recovery.".to_string()
            };
            push_match(
                &mut matches,
                "less_recovery",
                "Less Recovery Rate",
                severity,
                &m.text,
                reason,
                custom_hazards,
            );
        }

        if lower.contains("cannot leech") {
            push_match(
                &mut matches,
                "cannot_leech",
                "Cannot Leech",
                "rip",
                &m.text,
                "Shuts down leech-based sustain during combat.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("extra damage as chaos") || lower.contains("damage as extra chaos") {
            let is_rip = chaos_res.map(|r| r < 25.0).unwrap_or(false);
            let severity = if is_rip { "rip" } else { "caution" };
            let reason = match chaos_res {
                Some(r) if r < 25.0 => {
                    format!("Build Chaos Res is only {r:.0}% — extra chaos hits can one-shot.")
                }
                Some(r) => format!("Build Chaos Res is {r:.0}% (manageable, still watch DoTs)."),
                None => "Dangerous if your Chaos Resistance is below 25%.".to_string(),
            };
            push_match(
                &mut matches,
                "extra_chaos",
                "Extra Chaos Damage",
                severity,
                &m.text,
                reason,
                custom_hazards,
            );
        }

        // --- Caution Hazards ---
        if lower.contains("critical hit chance") || lower.contains("critical damage bonus") {
            push_match(
                &mut matches,
                "crit_mods",
                "Monster Crits",
                "caution",
                &m.text,
                "Spikes incoming burst damage from rare and boss monsters.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("temporal chains") {
            push_match(
                &mut matches,
                "temporal_chains",
                "Temporal Chains",
                "caution",
                &m.text,
                "Slows action speed, movement, and cooldowns.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("enfeeble") {
            push_match(
                &mut matches,
                "enfeeble",
                "Enfeeble",
                "caution",
                &m.text,
                "Reduces your damage output and crit effectiveness.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("elemental weakness") {
            push_match(
                &mut matches,
                "elemental_weakness",
                "Elemental Weakness",
                "caution",
                &m.text,
                "Lowers elemental resistances unless you are overcapped.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("shocked ground")
            || lower.contains("burning ground")
            || lower.contains("chilled ground")
        {
            push_match(
                &mut matches,
                "ground_effects",
                "Hazard Ground",
                "caution",
                &m.text,
                "Ground patches apply persistent debuffs or damage over time.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("additional projectiles") {
            push_match(
                &mut matches,
                "extra_projectiles",
                "Additional Projectiles",
                "caution",
                &m.text,
                "Projectiles can shotgun near walls or clustered packs.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("reduced armour")
            || lower.contains("reduced evasion")
            || lower.contains("less block")
        {
            push_match(
                &mut matches,
                "reduced_defences",
                "Reduced Defences",
                "caution",
                &m.text,
                "Weakens core mitigation layers (Armour, Evasion, or Block).".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("stun threshold") {
            push_match(
                &mut matches,
                "stun_threshold",
                "Stun Threshold",
                "caution",
                &m.text,
                "Alters stun reliability for either monsters or players.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("ailment threshold") {
            push_match(
                &mut matches,
                "ailment_threshold",
                "Ailment Threshold",
                "caution",
                &m.text,
                "Increases vulnerability to freeze, shock, ignite, or reduces yours.".to_string(),
                custom_hazards,
            );
        }

        // --- Rewarding Modifiers ---
        if lower.contains("waystone drop chance") {
            push_match(
                &mut matches,
                "waystone_drop",
                "Waystone Sustain",
                "reward",
                &m.text,
                "Boosts map sustain with more waystone drops.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("pack size") {
            push_match(
                &mut matches,
                "pack_size",
                "Pack Size",
                "reward",
                &m.text,
                "More monsters per pack for XP and loot density.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("item rarity") {
            push_match(
                &mut matches,
                "item_rarity",
                "Item Rarity",
                "reward",
                &m.text,
                "Increases chance for rare and unique drops.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("item quantity") {
            push_match(
                &mut matches,
                "item_quantity",
                "Item Quantity",
                "reward",
                &m.text,
                "Increases total number of dropped items and currency.".to_string(),
                custom_hazards,
            );
        }

        if lower.contains("rare monsters") {
            push_match(
                &mut matches,
                "rare_monsters",
                "Rare Monsters",
                "reward",
                &m.text,
                "Adds extra rare monsters for higher loot potential.".to_string(),
                custom_hazards,
            );
        }
    }

    let rip_count = matches.iter().filter(|m| m.severity == "rip").count();
    let caution_count = matches.iter().filter(|m| m.severity == "caution").count();
    let reward_count = matches.iter().filter(|m| m.severity == "reward").count();

    let verdict = if rip_count > 0 {
        "rip"
    } else if caution_count > 0 {
        "caution"
    } else {
        "safe"
    };

    Some(WaystoneSafetyReport {
        verdict: verdict.to_string(),
        rip_count,
        caution_count,
        reward_count,
        build_context: active_build.and_then(format_build_context),
        matches,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build_guide::models::BuildSummary;
    use crate::parser::parse_poe2_item;

    #[test]
    fn flags_rip_waystone_and_custom_hazard() {
        let raw = "\
Item Class: Waystones
Rarity: Rare
Grim Expanse
Waystone (Tier 15)
--------
Item Level: 80
--------
Players cannot Regenerate Life, Mana or Energy Shield
Monsters fire 2 additional Projectiles
+120% Waystone Drop Chance";

        let item = parse_poe2_item(raw).expect("parse waystone");
        let report = evaluate_waystone_safety(&item, None, &["extra_projectiles".to_string()])
            .expect("should return report");

        assert_eq!(report.verdict, "rip");
        assert_eq!(report.rip_count, 2);
        assert_eq!(report.reward_count, 1);
        assert!(report
            .matches
            .iter()
            .any(|m| m.id == "extra_projectiles" && m.severity == "rip"));
    }

    #[test]
    fn marks_safe_rewarding_waystone() {
        let raw = "\
Item Class: Waystones
Rarity: Rare
Golden Meadows
Waystone (Tier 14)
--------
Item Level: 79
--------
+30% Pack Size
+45% Item Rarity
+20% more Rare Monsters";

        let item = parse_poe2_item(raw).expect("parse waystone");
        let report = evaluate_waystone_safety(&item, None, &[]).expect("should return report");

        assert_eq!(report.verdict, "safe");
        assert_eq!(report.rip_count, 0);
        assert_eq!(report.caution_count, 0);
        assert_eq!(report.reward_count, 3);
    }

    #[test]
    fn elevates_extra_chaos_for_low_chaos_res_build() {
        let raw = "\
Item Class: Waystones
Rarity: Rare
Blighted Way
Waystone (Tier 15)
--------
Item Level: 81
--------
Monsters deal 25% of Damage as Extra Chaos";

        let low_chaos_build = Pob2Build {
            summary: BuildSummary {
                class_name: "Ranger".to_string(),
                chaos_res: Some(-10.0),
                ..Default::default()
            },
            skill_sets: Vec::new(),
            active_skill_set_id: None,
            tree_specs: Vec::new(),
            active_tree_spec: 0,
            item_sets: Vec::new(),
            active_item_set_id: None,
            notes: String::new(),
            source_format: "xml".to_string(),
            source_name: None,
        };

        let high_chaos_build = Pob2Build {
            summary: BuildSummary {
                class_name: "Witch".to_string(),
                chaos_res: Some(75.0),
                ..Default::default()
            },
            ..low_chaos_build.clone()
        };

        let item = parse_poe2_item(raw).expect("parse waystone");

        let rip_report = evaluate_waystone_safety(&item, Some(&low_chaos_build), &[])
            .expect("should return report");
        assert_eq!(rip_report.verdict, "rip");
        assert_eq!(rip_report.rip_count, 1);
        assert!(rip_report.build_context.as_deref().unwrap_or("").contains("Chaos Res -10%"));

        let caution_report = evaluate_waystone_safety(&item, Some(&high_chaos_build), &[])
            .expect("should return report");
        assert_eq!(caution_report.verdict, "caution");
        assert_eq!(caution_report.rip_count, 0);
        assert_eq!(caution_report.caution_count, 1);
    }

    #[test]
    fn returns_none_for_non_waystone() {
        let raw = "\
Item Class: Rings
Rarity: Rare
Doom Loop
Iron Ring
--------
Item Level: 75
--------
+40 to maximum Life";

        let item = parse_poe2_item(raw).expect("parse ring");
        assert!(evaluate_waystone_safety(&item, None, &[]).is_none());
    }
}
