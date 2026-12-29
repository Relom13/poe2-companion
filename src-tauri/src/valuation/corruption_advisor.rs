use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::ggg_client::trade2_api::TradeListing;
use crate::parser::{ItemRarity, ModifierKind, ParsedItem};

use super::base_advisor::standard_max_sockets;
use super::currency_rates::CurrencyRates;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverRollTarget {
    pub mod_text: String,
    pub current_value: f64,
    pub normal_max: Option<f64>,
    pub vaal_over_roll_max: f64,
    pub already_over_rolled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorruptionPotentialReport {
    pub is_corrupted: bool,
    pub has_high_upside: bool,
    pub badge: String,
    pub already_hit_jackpots: Vec<String>,
    pub extra_socket_target: Option<String>,
    pub over_roll_targets: Vec<OverRollTarget>,
    pub slot_enchants: Vec<String>,
    pub guidance_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorruptedTraitSummary {
    pub trait_label: String,
    pub category: String, // "socket" | "enchant" | "implicit"
    pub match_count: usize,
    pub sample_size: usize,
    pub min_price_label: String,
    pub max_price_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorruptedJackpotInspection {
    pub item_name: String,
    pub total_corrupted_high_tier: u64,
    pub sampled_count: usize,
    pub trade_url: String,
    pub price_range_label: Option<String>,
    pub top_traits: Vec<CorruptedTraitSummary>,
    pub cached: bool,
}

fn slot_vaal_enchants(item_class: &str) -> Vec<&'static str> {
    let cls = item_class.to_ascii_lowercase();
    if cls.contains("bow") || cls.contains("quiver") || cls.contains("crossbow") {
        vec![
            "Bow Attacks fire an additional Arrow",
            "+% increased Attack Speed / Critical Hit Chance",
            "+1 to Level of all Projectile Skills",
        ]
    } else if cls.contains("helmet") {
        vec![
            "+1 to Level of all Minion / Spell / Projectile Skills",
            "+# to Spirit",
            "% increased Maximum Energy Shield / Mana",
        ]
    } else if cls.contains("body armour") {
        vec![
            "+1 to Level of all Skill Gems",
            "+# to Spirit",
            "% additional Physical Damage Reduction / Reduced Crit Damage",
        ]
    } else if cls.contains("glove") {
        vec![
            "+1 to Level of Melee / Projectile Skills",
            "+% increased Attack or Cast Speed",
            "% increased Critical Damage Bonus",
        ]
    } else if cls.contains("boot") {
        vec![
            "+% increased Movement Speed (stacks on base MS)",
            "% increased Defences / Resistances",
            "Reduced Slowing Potency of Debuffs",
        ]
    } else if cls.contains("amulet") {
        vec![
            "+1 to Level of all Skills / Projectile / Spell / Minion",
            "+# to Spirit",
            "% increased Attributes / Rarity",
        ]
    } else if cls.contains("ring") {
        vec![
            "% increased Strength / Dexterity / Intelligence",
            "% increased Skill Speed / Cast Speed",
            "+% to all Elemental Resistances / Chaos Resistance",
        ]
    } else if cls.contains("belt") {
        vec![
            "% increased Charm Effect / Additional Charm Slot",
            "+% to Maximum Life / Mana / Elemental Resistances",
            "Over-rolled explicit modifier (>1.00x normal cap, up to 1.22x)",
        ]
    } else if cls.contains("shield") || cls.contains("buckler") || cls.contains("foci") || cls.contains("focus") {
        vec![
            "+# to Spirit",
            "+1 to Level of all Spell / Minion Skills",
            "% increased Block Chance / Maximum Energy Shield",
        ]
    } else if cls.contains("jewel") {
        vec![
            "Corrupted Blood cannot be inflicted on you",
            "% increased Spirit / Reservation Efficiency",
            "% increased Critical Hit Chance / Attack or Cast Speed",
        ]
    } else {
        vec![
            "+1 to Level of all Skills",
            "% increased Attack / Cast Speed or Critical Chance",
            "Over-rolled explicit modifier (up to x1.22 with Vaal Orb)",
        ]
    }
}

/// Builds an offline Vaal Corruption Potential report for Unique items
/// (and any already-corrupted item that hit an over-cap roll or extra socket).
pub fn build_corruption_report(item: &ParsedItem) -> Option<CorruptionPotentialReport> {
    let std_sockets = standard_max_sockets(&item.item_class, &item.name, &item.base_type);
    let has_extra_socket = std_sockets > 0 && item.sockets_count > std_sockets;
    let has_over_roll = item.modifiers.iter().any(|m| m.is_over_rolled);

    if item.rarity != ItemRarity::Unique && !(item.flags.corrupted && (has_extra_socket || has_over_roll)) {
        return None;
    }

    let mut already_hit_jackpots = Vec::new();
    if item.flags.corrupted {
        if has_extra_socket {
            already_hit_jackpots.push(format!(
                "Extra Vaal Rune Socket ({} sockets vs {} normal cap)",
                item.sockets_count, std_sockets
            ));
        }
        for m in &item.modifiers {
            if m.kind == ModifierKind::Enchant {
                already_hit_jackpots.push(format!("Corrupted Enchant: {}", m.text));
            }
            if m.is_over_rolled {
                if let (Some(val), Some(rmax)) = (m.primary_value, m.roll_max) {
                    let is_inverted = m.roll_min.is_some_and(|rmin| rmin > rmax + 1e-6);
                    if is_inverted {
                        already_hit_jackpots.push(format!(
                            "Vaal Over-Roll ({val} < normal best {rmax}): {}",
                            m.text
                        ));
                    } else {
                        already_hit_jackpots.push(format!(
                            "Vaal Over-Roll ({val} > normal max {rmax}): {}",
                            m.text
                        ));
                    }
                } else {
                    already_hit_jackpots.push(format!("Vaal Over-Roll: {}", m.text));
                }
            }
        }
    }

    let mut over_roll_targets = Vec::new();
    for m in &item.modifiers {
        if m.is_unscalable
            || matches!(
                m.kind,
                ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
            )
        {
            continue;
        }
        let Some(val) = m.primary_value else {
            continue;
        };
        if val <= 0.0 {
            continue;
        }
        let base_cap = m.roll_max.unwrap_or(val);
        let is_inverted = m.roll_min.is_some_and(|rmin| rmin > base_cap + 1e-6);
        let vaal_cap = if is_inverted {
            ((base_cap * 0.78) * 10.0).round() / 10.0
        } else {
            ((base_cap * 1.22) * 10.0).round() / 10.0
        };
        if (vaal_cap - base_cap).abs() >= 1.0 {
            over_roll_targets.push(OverRollTarget {
                mod_text: m.text.clone(),
                current_value: val,
                normal_max: m.roll_max,
                vaal_over_roll_max: vaal_cap,
                already_over_rolled: m.is_over_rolled,
            });
        }
    }
    over_roll_targets.truncate(3);

    let extra_socket_target = if std_sockets > 0 && !has_extra_socket {
        Some(format!(
            "{} -> {} Rune Sockets (+1 Extra Socket via Vaal Orb)",
            std_sockets,
            std_sockets + 1
        ))
    } else {
        None
    };

    let slot_enchants: Vec<String> = slot_vaal_enchants(&item.item_class)
        .into_iter()
        .map(String::from)
        .collect();

    let has_high_upside =
        !already_hit_jackpots.is_empty() || extra_socket_target.is_some() || !over_roll_targets.is_empty();

    let badge = if item.flags.corrupted {
        if !already_hit_jackpots.is_empty() {
            "Corrupted Jackpot Detected".to_string()
        } else {
            "Corrupted Unique".to_string()
        }
    } else {
        "Vaal Corruption Potential".to_string()
    };

    let guidance_note = if item.flags.corrupted {
        if !already_hit_jackpots.is_empty() {
            "Auto-enabled over-cap rolls, corrupted enchants, and extra sockets in your Trade2 filters so this item is not underpriced against 1 Exalt bricks."
                .to_string()
        } else {
            "Standard corrupted outcome. Comparing against corrupted listings."
                .to_string()
        }
    } else {
        "Clean Uniques are priced with Corrupted: No. Use 'Inspect Corrupted Jackpots' (1 query) to see which Vaal outcomes sell for Divines in this league."
            .to_string()
    };

    Some(CorruptionPotentialReport {
        is_corrupted: item.flags.corrupted,
        has_high_upside,
        badge,
        already_hit_jackpots,
        extra_socket_target,
        over_roll_targets,
        slot_enchants,
        guidance_note,
    })
}

/// Empirically summarizes what makes the top expensive corrupted listings of a Unique valuable.
#[allow(clippy::too_many_arguments)]
pub fn summarize_corrupted_jackpots(
    item_name: &str,
    item_class: &str,
    base_type: &str,
    total: u64,
    trade_url: String,
    cached: bool,
    listings: &[TradeListing],
    rates: &CurrencyRates,
) -> CorruptedJackpotInspection {
    let std_sockets = standard_max_sockets(item_class, item_name, base_type);
    let sample_size = listings.len();

    let mut prices_ex: Vec<f64> = Vec::new();
    let mut socket_prices: Vec<f64> = Vec::new();
    let mut socket_max_seen: usize = 0;
    let mut enchant_map: HashMap<String, Vec<f64>> = HashMap::new();

    for l in listings {
        let ex = rates
            .to_exalted(l.price_amount, &l.price_currency)
            .unwrap_or(l.price_amount);
        prices_ex.push(ex);

        if std_sockets > 0 && l.sockets_count > std_sockets {
            socket_prices.push(ex);
            socket_max_seen = socket_max_seen.max(l.sockets_count);
        }

        for enc in &l.enchant_mods {
            enchant_map.entry(enc.text.clone()).or_default().push(ex);
        }
    }

    prices_ex.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let price_range_label = if !prices_ex.is_empty() {
        let lo = rates.format_exalted(prices_ex[0]);
        let hi = rates.format_exalted(prices_ex[prices_ex.len() - 1]);
        if lo == hi {
            Some(lo)
        } else {
            Some(format!("{lo} – {hi}"))
        }
    } else {
        None
    };

    let mut top_traits: Vec<CorruptedTraitSummary> = Vec::new();
    if !socket_prices.is_empty() {
        socket_prices.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        top_traits.push(CorruptedTraitSummary {
            trait_label: format!(
                "{} Rune Sockets (+{} over standard cap)",
                socket_max_seen,
                socket_max_seen.saturating_sub(std_sockets)
            ),
            category: "socket".to_string(),
            match_count: socket_prices.len(),
            sample_size,
            min_price_label: rates.format_exalted(socket_prices[0]),
            max_price_label: rates.format_exalted(socket_prices[socket_prices.len() - 1]),
        });
    }

    let mut enchants_sorted: Vec<(String, Vec<f64>)> = enchant_map.into_iter().collect();
    enchants_sorted.sort_by_key(|a| std::cmp::Reverse(a.1.len()));

    for (text, mut vals) in enchants_sorted.into_iter().take(5) {
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        top_traits.push(CorruptedTraitSummary {
            trait_label: text,
            category: "enchant".to_string(),
            match_count: vals.len(),
            sample_size,
            min_price_label: rates.format_exalted(vals[0]),
            max_price_label: rates.format_exalted(vals[vals.len() - 1]),
        });
    }

    CorruptedJackpotInspection {
        item_name: item_name.to_string(),
        total_corrupted_high_tier: total,
        sampled_count: sample_size,
        trade_url,
        price_range_label,
        top_traits,
        cached,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_poe2_item;

    #[test]
    fn detects_over_rolled_corrupted_unique_bow() {
        let raw = r#"Item Class: Bows
Rarity: Unique
Widowhail
Crude Bow
--------
Sockets: S S S
--------
Item Level: 72
--------
Bow Attacks fire an additional Arrow (enchant)
--------
{ Unique Modifier }
285(150-250)% increased bonuses gained from Equipped Quiver
--------
Corrupted"#;
        let item = parse_poe2_item(raw).expect("should parse corrupted Widowhail");
        let report = build_corruption_report(&item).expect("should report corruption jackpots");
        assert!(report.is_corrupted);
        assert_eq!(report.badge, "Corrupted Jackpot Detected");
        assert!(report.already_hit_jackpots.len() >= 3);
        assert!(report.over_roll_targets[0].already_over_rolled);
    }

    #[test]
    fn does_not_flag_in_range_inverted_mod_as_corrupted_jackpot() {
        let raw = r#"Item Class: Rings
Rarity: Unique
Blackflame
Amethyst Ring
--------
Item Level: 61
--------
{ Implicit Modifier }
+7(7-13)% to Chaos Resistance (implicit)
--------
{ Unique Modifier }
30(15-30)% increased Mana Regeneration Rate
{ Unique Modifier }
86(80-100)% increased Ignite Magnitude
{ Unique Modifier }
69(75-60)% reduced Ignite Duration on Enemies
--------
Corrupted"#;
        let item = parse_poe2_item(raw).expect("should parse corrupted Blackflame");
        let report = build_corruption_report(&item).expect("should build corruption report");
        assert!(report.is_corrupted);
        assert!(report.already_hit_jackpots.is_empty());
        assert_ne!(report.badge, "Corrupted Jackpot Detected");
    }
}
