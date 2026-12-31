use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::ggg_client::trade2::TradeListing;
use crate::parser::normalize_mod_text;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalScoringMod {
    pub normalized_text: String,
    pub value: f64,
    pub weight: f64,
    #[serde(default)]
    pub is_breakpoint: bool,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LocalScoringProfile {
    #[serde(default)]
    pub target_mods: Vec<LocalScoringMod>,
    #[serde(default)]
    pub total_elemental_res: f64,
    #[serde(default)]
    pub total_chaos_res: f64,
    #[serde(default)]
    pub total_attributes: f64,
    #[serde(default)]
    pub total_flat_attack_damage: f64,
    #[serde(default)]
    pub total_damage_as_extra: f64,
    #[serde(default)]
    pub total_caster_increased_damage: f64,
    #[serde(default)]
    pub total_dps: Option<f64>,
    #[serde(default)]
    pub armour: Option<u32>,
    #[serde(default)]
    pub evasion: Option<u32>,
    #[serde(default)]
    pub energy_shield: Option<u32>,
    #[serde(default)]
    pub spirit: Option<u32>,
}

fn is_elemental_res_norm(norm_lower: &str) -> Option<f64> {
    if norm_lower.contains("to all elemental resistances") {
        Some(3.0)
    } else if norm_lower.contains("to fire resistance")
        || norm_lower.contains("to cold resistance")
        || norm_lower.contains("to lightning resistance")
    {
        Some(1.0)
    } else {
        None
    }
}

fn is_chaos_res_norm(norm_lower: &str) -> bool {
    norm_lower.contains("to chaos resistance")
}

fn is_flat_attack_damage_norm(norm_lower: &str) -> bool {
    norm_lower.contains("adds # to #") && norm_lower.contains("damage to attacks")
}

fn is_damage_as_extra_norm(norm_lower: &str) -> bool {
    norm_lower.contains("damage as extra")
        && !norm_lower.contains("enemies")
        && !norm_lower.contains("monsters")
}

fn is_caster_increased_damage_norm(norm_lower: &str) -> bool {
    if norm_lower.contains("with attacks")
        || norm_lower.contains("with bow")
        || norm_lower.contains("minion")
        || norm_lower.contains("ally")
        || norm_lower.contains("allies")
        || norm_lower.contains("presence")
    {
        return false;
    }
    norm_lower.contains("increased spell damage")
        || norm_lower.contains("increased fire damage")
        || norm_lower.contains("increased cold damage")
        || norm_lower.contains("increased lightning damage")
        || norm_lower.contains("increased chaos damage")
        || norm_lower.contains("increased elemental damage")
}

fn is_attribute_norm(norm_lower: &str) -> Option<f64> {
    if norm_lower.contains("to all attributes") {
        Some(3.0)
    } else {
        let count = ["strength", "dexterity", "intelligence"]
            .iter()
            .filter(|attr| norm_lower.contains(**attr))
            .count();
        if count >= 2 {
            Some(2.0)
        } else if norm_lower.contains("to strength")
            || norm_lower.contains("to dexterity")
            || norm_lower.contains("to intelligence")
        {
            Some(1.0)
        } else {
            None
        }
    }
}

struct ListingExtractedProfile {
    mod_values: HashMap<String, f64>,
    ele_res: f64,
    chaos_res: f64,
    attributes: f64,
    flat_attack_dmg: f64,
    damage_as_extra: f64,
    caster_inc_dmg: f64,
}

fn extract_listing_mod_profile(listing: &TradeListing) -> ListingExtractedProfile {
    let mut mod_values: HashMap<String, f64> = HashMap::new();
    let mut ele_res = 0.0;
    let mut chaos_res = 0.0;
    let mut attributes = 0.0;
    let mut flat_attack_dmg = 0.0;
    let mut damage_as_extra = 0.0;
    let mut caster_inc_dmg = 0.0;

    // Exclude replaceable rune_mods so socketed runes do not artificially inflate similarity.
    let all_mods = listing
        .implicit_mods
        .iter()
        .chain(listing.enchant_mods.iter())
        .chain(listing.fractured_mods.iter())
        .chain(listing.explicit_mods.iter())
        .chain(listing.crafted_mods.iter())
        .chain(listing.desecrated_mods.iter());

    for m in all_mods {
        let (_, normalized, values, _, _) = normalize_mod_text(&m.text);
        if normalized.is_empty() {
            continue;
        }
        let norm_lower = normalized.to_ascii_lowercase();
        let primary = if values.len() == 2
            && norm_lower.contains("# to #")
            && norm_lower.contains("damage")
        {
            (values[0] + values[1]) / 2.0
        } else {
            values.first().copied().unwrap_or(1.0)
        };

        if let Some(mult) = is_elemental_res_norm(&norm_lower) {
            ele_res += primary * mult;
        } else if is_chaos_res_norm(&norm_lower) {
            chaos_res += primary;
        }
        if let Some(mult) = is_attribute_norm(&norm_lower) {
            attributes += primary * mult;
        }
        if is_flat_attack_damage_norm(&norm_lower) {
            flat_attack_dmg += primary;
        }
        if is_damage_as_extra_norm(&norm_lower) {
            damage_as_extra += primary;
        }
        if is_caster_increased_damage_norm(&norm_lower) {
            caster_inc_dmg += primary;
        }

        *mod_values.entry(norm_lower).or_insert(0.0) += primary;
    }

    ListingExtractedProfile {
        mod_values,
        ele_res,
        chaos_res,
        attributes,
        flat_attack_dmg,
        damage_as_extra,
        caster_inc_dmg,
    }
}

/// Scores every fetched listing locally (0.0..=100.0) against the user's full modifier profile,
/// including all 4-6 affixes, local Pseudo Elemental Resistances, Chaos Res, Attributes,
/// equipment totals, and exact breakpoints — with zero GGG API complexity limits.
pub fn score_listings_locally(listings: &mut [TradeListing], profile: &LocalScoringProfile) {
    let use_ele_res_bucket = profile.total_elemental_res >= 20.0;
    let use_attr_bucket = profile.total_attributes >= 30.0;
    let use_flat_attack_bucket = profile.total_flat_attack_damage >= 12.0;
    let use_extra_dmg_bucket = profile.total_damage_as_extra >= 15.0;
    let use_caster_inc_bucket = profile.total_caster_increased_damage >= 45.0;
    let has_any_signal = !profile.target_mods.is_empty()
        || use_ele_res_bucket
        || use_attr_bucket
        || use_flat_attack_bucket
        || use_extra_dmg_bucket
        || use_caster_inc_bucket
        || profile.total_chaos_res >= 15.0
        || profile.total_dps.unwrap_or(0.0) >= 80.0
        || profile.armour.unwrap_or(0) >= 100
        || profile.evasion.unwrap_or(0) >= 100
        || profile.energy_shield.unwrap_or(0) >= 60
        || profile.spirit.unwrap_or(0) >= 30;

    if !has_any_signal {
        return;
    }

    for listing in listings.iter_mut() {
        let extracted = extract_listing_mod_profile(listing);
        let mod_values = &extracted.mod_values;
        let listing_ele_res = extracted.ele_res;
        let listing_chaos_res = extracted.chaos_res;
        let listing_attrs = extracted.attributes;
        let listing_flat_attack_dmg = extracted.flat_attack_dmg;
        let listing_extra_dmg = extracted.damage_as_extra;
        let listing_caster_inc_dmg = extracted.caster_inc_dmg;

        let mut total_weight = 0.0f64;
        let mut earned_weight = 0.0f64;
        let mut missing_breakpoint = false;
        let mut matched_traits: Vec<String> = Vec::new();

        // 1. Score all non-elemental-res target affixes individually
        for target in &profile.target_mods {
            let norm_key = target.normalized_text.trim().to_ascii_lowercase();
            if norm_key.is_empty() {
                continue;
            }
            if use_ele_res_bucket && is_elemental_res_norm(&norm_key).is_some() {
                continue;
            }
            if use_attr_bucket && is_attribute_norm(&norm_key).is_some() {
                continue;
            }
            if use_flat_attack_bucket && is_flat_attack_damage_norm(&norm_key) {
                continue;
            }
            if use_extra_dmg_bucket && is_damage_as_extra_norm(&norm_key) {
                continue;
            }
            if use_caster_inc_bucket && is_caster_increased_damage_norm(&norm_key) {
                continue;
            }
            let w = target.weight.clamp(0.5, 4.0)
                * super::affix_db::spawn_weight_multiplier(&norm_key, Some(target.value));
            total_weight += w;

            if let Some(&l_val) = mod_values.get(&norm_key) {
                let ratio = if target.value < 0.0 {
                    if l_val >= target.value {
                        1.0
                    } else if l_val < 0.0 {
                        (target.value / l_val).clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                } else if target.value.abs() > 1e-6 {
                    (l_val / target.value).clamp(0.0, 1.05)
                } else {
                    1.0
                };
                if target.is_breakpoint && l_val + 1e-6 < target.value {
                    missing_breakpoint = true;
                    earned_weight += w * (ratio * 0.45);
                } else {
                    earned_weight += w * ratio.min(1.0);
                    if ratio >= 0.70 {
                        matched_traits.push(target.label.clone());
                    }
                }
            } else if target.is_breakpoint {
                missing_breakpoint = true;
            }
        }

        // 2. Local Pseudo Elemental Resistance bucket (Fire + Cold + Lightning + 3*All)
        if use_ele_res_bucket {
            let res_w = if profile.total_elemental_res >= 75.0 {
                2.2
            } else if profile.total_elemental_res >= 40.0 {
                1.6
            } else {
                1.0
            };
            total_weight += res_w;
            let ratio = (listing_ele_res / profile.total_elemental_res).clamp(0.0, 1.0);
            earned_weight += res_w * ratio;
            if listing_ele_res >= profile.total_elemental_res * 0.70 {
                matched_traits.push(format!("+{}% Ele Res", listing_ele_res.round() as i32));
            }
        }

        // 3. Chaos Resistance bucket (if not already scored as a target_mod)
        let chaos_already_scored = profile
            .target_mods
            .iter()
            .any(|m| is_chaos_res_norm(&m.normalized_text.to_ascii_lowercase()));
        if profile.total_chaos_res >= 15.0 && !chaos_already_scored {
            let cw = 1.2;
            total_weight += cw;
            let ratio = (listing_chaos_res / profile.total_chaos_res).clamp(0.0, 1.0);
            earned_weight += cw * ratio;
            if ratio >= 0.70 {
                matched_traits.push(format!("+{}% Chaos Res", listing_chaos_res.round() as i32));
            }
        }

        // 4. Total Attributes bucket (cross-attribute matching when total_attributes >= 30)
        if use_attr_bucket {
            let aw = 1.0;
            total_weight += aw;
            let ratio = (listing_attrs / profile.total_attributes).clamp(0.0, 1.0);
            earned_weight += aw * ratio;
            if ratio >= 0.70 {
                matched_traits.push(format!("+{} Attr", listing_attrs.round() as i32));
            }
        }

        // 4b. Total Flat Added Attack Damage bucket (cross-element + phys flat damage to attacks)
        if use_flat_attack_bucket {
            let fw = if profile.total_flat_attack_damage >= 45.0 {
                2.2
            } else if profile.total_flat_attack_damage >= 25.0 {
                1.7
            } else {
                1.2
            };
            total_weight += fw;
            let ratio = (listing_flat_attack_dmg / profile.total_flat_attack_damage).clamp(0.0, 1.0);
            earned_weight += fw * ratio;
            if ratio >= 0.70 {
                matched_traits.push(format!(
                    "+{} Flat Atk Dmg",
                    listing_flat_attack_dmg.round() as i32
                ));
            }
        }

        // 4c. Total Damage as Extra bucket (Fire / Cold / Lightning / Chaos extra damage)
        if use_extra_dmg_bucket {
            let ew = if profile.total_damage_as_extra >= 40.0 {
                2.2
            } else if profile.total_damage_as_extra >= 25.0 {
                1.7
            } else {
                1.3
            };
            total_weight += ew;
            let ratio = (listing_extra_dmg / profile.total_damage_as_extra).clamp(0.0, 1.0);
            earned_weight += ew * ratio;
            if ratio >= 0.70 {
                matched_traits.push(format!("+{}% Extra Dmg", listing_extra_dmg.round() as i32));
            }
        }

        // 4d. Total Caster Increased Damage bucket (Spell + Fire/Cold/Lightning/Chaos/Elemental on Wands/Staves/Foci)
        if use_caster_inc_bucket {
            let cw = if profile.total_caster_increased_damage >= 130.0 {
                2.2
            } else if profile.total_caster_increased_damage >= 80.0 {
                1.7
            } else {
                1.2
            };
            total_weight += cw;
            let ratio =
                (listing_caster_inc_dmg / profile.total_caster_increased_damage).clamp(0.0, 1.0);
            earned_weight += cw * ratio;
            if ratio >= 0.70 {
                matched_traits.push(format!(
                    "+{}% Spell/Ele Dmg",
                    listing_caster_inc_dmg.round() as i32
                ));
            }
        }

        // 5. Equipment totals (DPS, Armour, Evasion, Energy Shield, Spirit)
        // Avoid double-scoring local defence/spirit totals when target_mods already covers them.
        let ar_in_mods = profile.target_mods.iter().any(|m| {
            let n = m.normalized_text.to_ascii_lowercase();
            n.contains("to armour") || n.contains("increased armour")
        });
        let ev_in_mods = profile.target_mods.iter().any(|m| {
            let n = m.normalized_text.to_ascii_lowercase();
            n.contains("to evasion") || n.contains("increased evasion")
        });
        let es_in_mods = profile.target_mods.iter().any(|m| {
            let n = m.normalized_text.to_ascii_lowercase();
            n.contains("to maximum energy shield") || n.contains("increased energy shield")
        });
        let sp_in_mods = profile
            .target_mods
            .iter()
            .any(|m| m.normalized_text.to_ascii_lowercase().contains("to spirit"));

        if let Some(p_dps) = profile.total_dps.filter(|&v| v >= 80.0) {
            let w = 2.5;
            total_weight += w;
            if let Some(l_dps) = listing.total_dps {
                let ratio = (l_dps / p_dps).clamp(0.0, 1.0);
                earned_weight += w * ratio;
                if ratio >= 0.85 {
                    matched_traits.push(format!("{:.0} DPS", l_dps));
                }
            }
        }
        if !ar_in_mods {
            if let Some(p_ar) = profile.armour.filter(|&v| v >= 100) {
                let w = 1.8;
                total_weight += w;
                if let Some(l_ar) = listing.armour {
                    let ratio = (l_ar as f64 / p_ar as f64).clamp(0.0, 1.0);
                    earned_weight += w * ratio;
                }
            }
        }
        if !ev_in_mods {
            if let Some(p_ev) = profile.evasion.filter(|&v| v >= 100) {
                let w = 1.8;
                total_weight += w;
                if let Some(l_ev) = listing.evasion {
                    let ratio = (l_ev as f64 / p_ev as f64).clamp(0.0, 1.0);
                    earned_weight += w * ratio;
                }
            }
        }
        if !es_in_mods {
            if let Some(p_es) = profile.energy_shield.filter(|&v| v >= 60) {
                let w = 1.8;
                total_weight += w;
                if let Some(l_es) = listing.energy_shield {
                    let ratio = (l_es as f64 / p_es as f64).clamp(0.0, 1.0);
                    earned_weight += w * ratio;
                }
            }
        }
        if !sp_in_mods {
            if let Some(p_sp) = profile.spirit.filter(|&v| v >= 30) {
                let w = 2.0;
                total_weight += w;
                if let Some(l_sp) = listing.spirit {
                    let ratio = (l_sp as f64 / p_sp as f64).clamp(0.0, 1.0);
                    earned_weight += w * ratio;
                    if ratio >= 0.85 {
                        matched_traits.push(format!("{} Spirit", l_sp));
                    }
                }
            }
        }

        if total_weight > 0.0 {
            let mut score = (earned_weight / total_weight).clamp(0.0, 1.0);
            if missing_breakpoint {
                score *= 0.55;
            }
            listing.similarity_score = Some((score * 100.0).round());
            matched_traits.truncate(4);
            listing.matched_traits = matched_traits;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ggg_client::trade2::ListingMod;

    fn mock_listing_with_mods(id: &str, mods: &[&str]) -> TradeListing {
        TradeListing {
            id: id.to_string(),
            icon: None,
            price_amount: 10.0,
            price_currency: "exalted".to_string(),
            seller_account: format!("seller_{id}"),
            indexed_at: chrono::Utc::now().to_rfc3339(),
            item_name: "Test Ring".to_string(),
            base_type: "Sapphire Ring".to_string(),
            item_level: Some(80),
            quality: None,
            sockets_count: 0,
            socketed_runes: vec![],
            corrupted: false,
            is_instant_buyout: true,
            total_dps: None,
            physical_dps: None,
            elemental_dps: None,
            armour: None,
            evasion: None,
            energy_shield: None,
            spirit: None,
            properties: vec![],
            implicit_mods: vec![],
            enchant_mods: vec![],
            rune_mods: vec![],
            fractured_mods: vec![],
            explicit_mods: mods
                .iter()
                .map(|t| ListingMod {
                    text: (*t).to_string(),
                    tier: None,
                    name: None,
                    range: None,
                })
                .collect(),
            crafted_mods: vec![],
            desecrated_mods: vec![],
            exalted_equiv: None,
            outlier_tag: None,
            similarity_score: None,
            matched_traits: vec![],
        }
    }

    #[test]
    fn matches_equivalent_elemental_resistances_locally_without_pseudo_api() {
        let profile = LocalScoringProfile {
            target_mods: vec![
                LocalScoringMod {
                    normalized_text: "+# to maximum Life".to_string(),
                    value: 90.0,
                    weight: 1.5,
                    is_breakpoint: false,
                    label: "Life".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "#% increased Chaos Damage".to_string(),
                    value: 35.0,
                    weight: 1.5,
                    is_breakpoint: false,
                    label: "Chaos Dmg".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "+# to Intelligence".to_string(),
                    value: 32.0,
                    weight: 1.4,
                    is_breakpoint: false,
                    label: "Int".to_string(),
                },
            ],
            total_elemental_res: 90.0,
            ..Default::default()
        };

        // Comp A has Lightning + All Res (= 35 + 3*20 = 95% Ele Res) + all 3 target mods
        let comp_high = mock_listing_with_mods(
            "high",
            &[
                "+88 to maximum Life",
                "34% increased Chaos Damage",
                "+31 to Intelligence",
                "+35% to Lightning Resistance",
                "+20% to all Elemental Resistances",
            ],
        );
        // Comp B only matches 1 mod + zero resistances
        let comp_low = mock_listing_with_mods(
            "low",
            &["+82 to maximum Life", "+12% to Light Radius"],
        );

        let mut listings = vec![comp_high, comp_low];
        score_listings_locally(&mut listings, &profile);

        assert!(
            listings[0].similarity_score.unwrap() >= 90.0,
            "5-mod equivalent comp should score >= 90%, got {:?}",
            listings[0].similarity_score
        );
        assert!(
            listings[1].similarity_score.unwrap() < 40.0,
            "1-mod filler comp should score < 40%, got {:?}",
            listings[1].similarity_score
        );
    }

    #[test]
    fn penalizes_listings_missing_mandatory_breakpoint() {
        let profile = LocalScoringProfile {
            target_mods: vec![
                LocalScoringMod {
                    normalized_text: "+# to Level of all Spell Skills".to_string(),
                    value: 3.0,
                    weight: 2.5,
                    is_breakpoint: true,
                    label: "+3 Spell Skills".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "#% increased Cast Speed".to_string(),
                    value: 25.0,
                    weight: 1.5,
                    is_breakpoint: false,
                    label: "Cast Speed".to_string(),
                },
            ],
            ..Default::default()
        };

        let exact = mock_listing_with_mods(
            "exact",
            &["+3 to Level of all Spell Skills", "24% increased Cast Speed"],
        );
        let lower_bp = mock_listing_with_mods(
            "lower",
            &["+2 to Level of all Spell Skills", "25% increased Cast Speed"],
        );

        let mut listings = vec![exact, lower_bp];
        score_listings_locally(&mut listings, &profile);

        assert!(listings[0].similarity_score.unwrap() >= 95.0);
        assert!(
            listings[1].similarity_score.unwrap() < 50.0,
            "Missing +3 breakpoint should incur steep penalty, got {:?}",
            listings[1].similarity_score
        );
    }

    #[test]
    fn matches_dual_attribute_cross_attribute_and_handles_negative_rolls() {
        let profile = LocalScoringProfile {
            target_mods: vec![LocalScoringMod {
                normalized_text: "+# to Strength and Intelligence".to_string(),
                value: 18.0,
                weight: 1.5,
                is_breakpoint: false,
                label: "Str+Int".to_string(),
            }],
            total_attributes: 36.0,
            ..Default::default()
        };

        let dual = mock_listing_with_mods("dual", &["+18 to Strength and Intelligence"]);
        let single_equiv = mock_listing_with_mods("single", &["+36 to Dexterity"]);
        let mut listings = vec![dual, single_equiv];
        score_listings_locally(&mut listings, &profile);

        assert_eq!(listings[0].similarity_score, Some(100.0));
        assert_eq!(listings[1].similarity_score, Some(100.0));

        // Negative roll safety: more-negative rolls must score lower than target, not higher.
        let neg_profile = LocalScoringProfile {
            target_mods: vec![LocalScoringMod {
                normalized_text: "-#% to Fire Resistance".to_string(),
                value: -10.0,
                weight: 1.5,
                is_breakpoint: false,
                label: "-Fire Res".to_string(),
            }],
            ..Default::default()
        };
        let equal_neg = mock_listing_with_mods("eq", &["-10% to Fire Resistance"]);
        let worse_neg = mock_listing_with_mods("worse", &["-20% to Fire Resistance"]);
        let mut neg_listings = vec![equal_neg, worse_neg];
        score_listings_locally(&mut neg_listings, &neg_profile);

        assert_eq!(neg_listings[0].similarity_score, Some(100.0));
        assert_eq!(neg_listings[1].similarity_score, Some(50.0));
    }

    #[test]
    fn matches_cross_element_flat_attack_damage_in_local_bucket() {
        // Target ring: Fire (18.5) + Cold (7.0) + Phys (9.0) = 34.5 total flat attack dmg + 59% Ele Res + 32 Str
        let profile = LocalScoringProfile {
            target_mods: vec![
                LocalScoringMod {
                    normalized_text: "Adds # to # Fire damage to Attacks".to_string(),
                    value: 18.5,
                    weight: 1.25,
                    is_breakpoint: false,
                    label: "Fire Atk".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "Adds # to # Cold damage to Attacks".to_string(),
                    value: 7.0,
                    weight: 0.75,
                    is_breakpoint: false,
                    label: "Cold Atk".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "Adds # to # Physical Damage to Attacks".to_string(),
                    value: 9.0,
                    weight: 0.75,
                    is_breakpoint: false,
                    label: "Phys Atk".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "+# to Strength".to_string(),
                    value: 32.0,
                    weight: 1.6,
                    is_breakpoint: false,
                    label: "+32 Str".to_string(),
                },
            ],
            total_elemental_res: 59.0,
            total_attributes: 32.0,
            total_flat_attack_damage: 34.5,
            ..Default::default()
        };

        // Comp A has Lightning (25 avg) + Phys (10 avg) = 35 flat dmg + 60% Cold/Fire res + 32 Dex
        let comp_cross_element = mock_listing_with_mods(
            "cross_elem",
            &[
                "Adds 10 to 40 Lightning damage to Attacks",
                "Adds 8 to 12 Physical Damage to Attacks",
                "+30% to Cold Resistance",
                "+30% to Fire Resistance",
                "+32 to Dexterity",
            ],
        );
        // Comp B has no flat attack damage at all
        let comp_no_flat = mock_listing_with_mods(
            "no_flat",
            &[
                "+30% to Cold Resistance",
                "+30% to Fire Resistance",
                "+32 to Dexterity",
            ],
        );

        let mut listings = vec![comp_cross_element, comp_no_flat];
        score_listings_locally(&mut listings, &profile);

        assert!(
            listings[0].similarity_score.unwrap() >= 95.0,
            "Cross-element equivalent flat attack damage ring should score >= 95%, got {:?}",
            listings[0].similarity_score
        );
        assert!(
            listings[0]
                .matched_traits
                .iter()
                .any(|t| t.contains("Flat Atk Dmg")),
            "Expected Flat Atk Dmg trait, got {:?}",
            listings[0].matched_traits
        );
        assert!(
            listings[1].similarity_score.unwrap() < 70.0,
            "Ring missing flat attack damage should score < 70%, got {:?}",
            listings[1].similarity_score
        );
    }

    #[test]
    fn matches_cross_element_extra_damage_and_caster_increased_damage_locally() {
        let profile = LocalScoringProfile {
            target_mods: vec![
                LocalScoringMod {
                    normalized_text: "+# to Level of all Lightning Spell Skills".to_string(),
                    value: 4.0,
                    weight: 2.5,
                    is_breakpoint: true,
                    label: "+4 Lightning".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "#% increased Spell Damage".to_string(),
                    value: 85.0,
                    weight: 1.6,
                    is_breakpoint: false,
                    label: "85% Spell".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "#% increased Lightning Damage".to_string(),
                    value: 65.0,
                    weight: 1.25,
                    is_breakpoint: false,
                    label: "65% Light".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "Gain #% of Damage as Extra Cold Damage".to_string(),
                    value: 24.0,
                    weight: 1.6,
                    is_breakpoint: false,
                    label: "24% Extra Cold".to_string(),
                },
                LocalScoringMod {
                    normalized_text: "Gain #% of Damage as Extra Lightning Damage".to_string(),
                    value: 22.0,
                    weight: 1.6,
                    is_breakpoint: false,
                    label: "22% Extra Light".to_string(),
                },
            ],
            total_damage_as_extra: 46.0,
            total_caster_increased_damage: 150.0,
            ..Default::default()
        };

        let comp_equiv = mock_listing_with_mods(
            "equiv_wand",
            &[
                "+4 to Level of all Lightning Spell Skills",
                "150% increased Spell Damage",
                "Gain 24% of Damage as Extra Fire Damage",
                "Gain 22% of Damage as Extra Lightning Damage",
            ],
        );
        let comp_weak = mock_listing_with_mods(
            "weak_wand",
            &["+4 to Level of all Lightning Spell Skills", "+20 to maximum Mana"],
        );

        let mut listings = vec![comp_equiv, comp_weak];
        score_listings_locally(&mut listings, &profile);

        assert!(
            listings[0].similarity_score.unwrap() >= 95.0,
            "Equivalent caster wand should score >= 95%, got {:?}",
            listings[0].similarity_score
        );
        assert!(listings[0]
            .matched_traits
            .iter()
            .any(|t| t.contains("Extra Dmg")));
        assert!(listings[0]
            .matched_traits
            .iter()
            .any(|t| t.contains("Spell/Ele Dmg")));
        assert!(
            listings[1].similarity_score.unwrap() < 55.0,
            "Wand missing extra/spell damage should score < 55%, got {:?}",
            listings[1].similarity_score
        );
    }
}
