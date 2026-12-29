use serde::{Deserialize, Serialize};

use crate::parser::{ItemRarity, ModifierKind, ParsedItem};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BaseAlertTier {
    ChaseChanceBase,
    ExceptionalBase,
    EndgameCraftingBase,
    CorruptedBaseWarning,
    StandardBase,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BasePotentialReport {
    pub tier: BaseAlertTier,
    pub badge: String,
    pub score: u8,
    pub chance_target_unique: Option<String>,
    pub ilvl_breakpoint: Option<u32>,
    pub is_exceptional_quality: bool,
    pub is_exceptional_sockets: bool,
    pub highlights: Vec<String>,
    pub crafting_tips: Vec<String>,
}

struct ChanceBaseEntry {
    base_type: &'static str,
    target_unique: &'static str,
    score: u8,
    note: &'static str,
}

const CHANCE_BASES: &[ChanceBaseEntry] = &[
    ChanceBaseEntry {
        base_type: "Stellar Amulet",
        target_unique: "Astramentis",
        score: 98,
        note: "Top-tier Orb of Chance base in PoE 2. Do not upgrade or corrupt before pricing!",
    },
    ChanceBaseEntry {
        base_type: "Heavy Belt",
        target_unique: "Headhunter",
        score: 96,
        note: "Prime Orb of Chance base for Headhunter (any iLvl works for Chance).",
    },
    ChanceBaseEntry {
        base_type: "Sapphire Ring",
        target_unique: "Dream Fragments",
        score: 92,
        note: "High-demand Orb of Chance base for Dream Fragments.",
    },
    ChanceBaseEntry {
        base_type: "Utility Belt",
        target_unique: "Ingenuity",
        score: 88,
        note: "Valuable white base (check league Chance eligibility / crafting demand).",
    },
    ChanceBaseEntry {
        base_type: "Furtive Wraps",
        target_unique: "Hand of Wisdom and Action",
        score: 90,
        note: "Sought-after base for endgame gloves & Chance/Essence crafting.",
    },
    ChanceBaseEntry {
        base_type: "Breach Ring",
        target_unique: "50% Quality Catalyst Ring",
        score: 90,
        note: "Breach Rings can reach 50% Catalyst Quality — high-iLvl clean bases are prime craft fuel.",
    },
    ChanceBaseEntry {
        base_type: "Solar Amulet",
        target_unique: "High-Spirit Crafting Base",
        score: 82,
        note: "Inherent Spirit implicit makes clean high-iLvl Solar Amulets valuable for Essence crafting.",
    },
    ChanceBaseEntry {
        base_type: "Gold Ring",
        target_unique: "Ventor's Gamble / Andvarius",
        score: 78,
        note: "Popular Orb of Chance and Rarity crafting base.",
    },
    ChanceBaseEntry {
        base_type: "Amethyst Ring",
        target_unique: "Ming's Heart / Chaos Res Base",
        score: 80,
        note: "Chaos Resistance implicit is heavily demanded for Chance & Essence crafting.",
    },
    ChanceBaseEntry {
        base_type: "Emerald Ring",
        target_unique: "Thief's Torment",
        score: 72,
        note: "Orb of Chance base for Thief's Torment.",
    },
    ChanceBaseEntry {
        base_type: "Pearl Ring",
        target_unique: "Polcirkeln / Cast Speed Base",
        score: 74,
        note: "Cast Speed implicit ring base in demand for caster crafts.",
    },
    ChanceBaseEntry {
        base_type: "Dualstring Bow",
        target_unique: "Additional Arrow Bow Base",
        score: 85,
        note: "Implicit 'Bow Attacks fire an additional Arrow' makes clean high-iLvl bases very valuable.",
    },
    ChanceBaseEntry {
        base_type: "Fine Bracers",
        target_unique: "Chase Gloves Base",
        score: 72,
        note: "Popular base for Essence crafting and Chance targets.",
    },
    ChanceBaseEntry {
        base_type: "Wrapped Greathelm",
        target_unique: "Atziri's Disdain",
        score: 76,
        note: "In-demand base for Energy Shield / Life builds.",
    },
];

/// Returns the normal Artificer's Orb maximum rune socket cap for a PoE 2 item class.
/// Anything strictly above this is either a drop-only Exceptional base (uncorrupted)
/// or a Vaal Orb Extra Socket hit (corrupted).
pub fn standard_max_sockets(item_class: &str, item_name: &str, base_type: &str) -> usize {
    if item_name.eq_ignore_ascii_case("Morior Invictus") {
        return 4;
    }
    if base_type.eq_ignore_ascii_case("Unset Ring") {
        return 1;
    }
    let cls = item_class.to_ascii_lowercase();
    if cls.contains("body armour")
        || cls.contains("two hand")
        || cls.contains("bow")
        || cls.contains("crossbow")
        || cls.contains("quartersta")
        || cls.contains("warsta")
    {
        return 2;
    }
    if cls.contains("helmet")
        || cls.contains("glove")
        || cls.contains("boot")
        || cls.contains("shield")
        || cls.contains("buckler")
        || cls.contains("foci")
        || cls.contains("focus")
        || cls.contains("one hand")
        || cls.contains("claw")
        || cls.contains("dagger")
        || cls.contains("flail")
        || cls.contains("spear")
    {
        return 1;
    }
    0
}

fn ilvl_crafting_breakpoint(ilvl: Option<u32>) -> Option<u32> {
    let lvl = ilvl?;
    if lvl >= 82 {
        Some(82)
    } else if lvl == 81 {
        Some(81)
    } else if lvl == 80 {
        Some(80)
    } else if lvl == 79 {
        Some(79)
    } else {
        None
    }
}

/// Evaluates whether an item (especially Normal / white or Magic) has crafting or Orb of Chance base value.
pub fn analyze_base_potential(item: &ParsedItem) -> Option<BasePotentialReport> {
    if matches!(
        item.rarity,
        ItemRarity::Unique | ItemRarity::Currency | ItemRarity::Gem | ItemRarity::Quest
    ) || super::archetypes::is_non_gear_endgame_class(&item.item_class)
    {
        return None;
    }

    let max_std_sockets = standard_max_sockets(&item.item_class, &item.name, &item.base_type);
    let is_exceptional_quality =
        item.quality.unwrap_or(0) > 20 && !item.flags.corrupted && !item.flags.mirrored;
    let is_exceptional_sockets = max_std_sockets > 0
        && item.sockets_count > max_std_sockets
        && !item.flags.corrupted
        && !item.flags.mirrored;
    let ilvl_bp = ilvl_crafting_breakpoint(item.item_level);

    let chance_entry = CHANCE_BASES
        .iter()
        .find(|c| c.base_type.eq_ignore_ascii_case(item.base_type.trim()));

    // For Rare items, only emit a BasePotentialReport when it has drop-only Exceptional anomalies.
    if item.rarity == ItemRarity::Rare && !is_exceptional_quality && !is_exceptional_sockets {
        return None;
    }

    let mut highlights = Vec::new();
    let mut crafting_tips = Vec::new();
    let mut score: u8 = 0;

    if item.rarity == ItemRarity::Normal && (item.flags.corrupted || item.flags.mirrored) {
        let state_label = if item.flags.mirrored {
            "Mirrored"
        } else {
            "Corrupted"
        };
        if let Some(c) = chance_entry {
            highlights.push(format!(
                "{state_label} {} cannot be Chanced into {} or crafted with Essences.",
                item.base_type, c.target_unique
            ));
        } else {
            highlights.push(format!(
                "{state_label} Normal items cannot be crafted with Essences, Transmutation, or Orb of Chance."
            ));
        }
        return Some(BasePotentialReport {
            tier: BaseAlertTier::CorruptedBaseWarning,
            badge: format!("{state_label} White Base (Uncraftable)"),
            score: 10,
            chance_target_unique: chance_entry.map(|c| c.target_unique.to_string()),
            ilvl_breakpoint: ilvl_bp,
            is_exceptional_quality: false,
            is_exceptional_sockets: false,
            highlights,
            crafting_tips,
        });
    }

    if is_exceptional_sockets {
        score = score.max(94);
        highlights.push(format!(
            "Uncorrupted Exceptional Base: {} Rune Sockets (standard Artificer cap is {}).",
            item.sockets_count, max_std_sockets
        ));
        crafting_tips.push(
            "Lock Min Rune Sockets & Uncorrupted in Trade2 — drop-only over-cap socket bases sell for high premium."
                .to_string(),
        );
    }

    if is_exceptional_quality {
        score = score.max(88);
        highlights.push(format!(
            "Superior Drop-Only Quality (+{}% > 20% standard cap).",
            item.quality.unwrap_or(0)
        ));
        crafting_tips.push(
            "Keep Min Quality enabled; >20% Quality multiplies base weapon DPS / armour defences."
                .to_string(),
        );
    }

    let mut chance_target_unique = None;
    if item.rarity == ItemRarity::Normal {
        if let Some(c) = chance_entry {
            score = score.max(c.score);
            chance_target_unique = Some(c.target_unique.to_string());
            highlights.push(format!(
                "High-Value White Base ({} → {}).",
                c.base_type, c.target_unique
            ));
            crafting_tips.push(c.note.to_string());
            crafting_tips.push(
                "Locked Rarity: Normal + Corrupted: No (PoE 2 has no Orb of Scouring, so bricked rares are not comparable)."
                    .to_string(),
            );
        }

        if let Some(bp) = ilvl_bp {
            let bp_score = match bp {
                82 => 84,
                81 => 76,
                80 => 65,
                _ => 55,
            };
            score = score.max(bp_score);
            highlights.push(format!(
                "Endgame iLvl {} Uncorrupted White Base (unlocks top-tier affix pools).",
                item.item_level.unwrap_or(bp)
            ));
            crafting_tips.push(
                "In PoE 2's no-Scouring economy, clean high-iLvl white bases are finite Essence + Omen craft fuel."
                    .to_string(),
            );
        }

        // Check high-percentile implicit roll on white base
        for m in &item.modifiers {
            if m.kind == ModifierKind::Implicit {
                if let Some(pct) = m.roll_percentile {
                    if pct >= 0.85 {
                        score = score.max(70);
                        highlights.push(format!(
                            "Top Implicit Roll ({:.0}%): {}",
                            pct * 100.0,
                            m.text
                        ));
                    }
                }
            }
        }
    } else if item.rarity == ItemRarity::Magic {
        let has_t1_or_t2 = item.modifiers.iter().any(|m| matches!(m.tier, Some(1 | 2)));
        if let Some(bp) = ilvl_bp {
            if has_t1_or_t2 {
                score = score.max(74);
                highlights.push(format!(
                    "Clean Magic iLvl {} base with T1/T2 affix — strong Greater Essence / Regal craft starter.",
                    item.item_level.unwrap_or(bp)
                ));
            }
        }
    }

    if item.rarity != ItemRarity::Normal && score < 50 {
        return None;
    }

    let (tier, badge) = if is_exceptional_sockets || is_exceptional_quality {
        (
            BaseAlertTier::ExceptionalBase,
            "Exceptional Crafting Base".to_string(),
        )
    } else if chance_target_unique.is_some() && score >= 85 {
        (
            BaseAlertTier::ChaseChanceBase,
            format!(
                "Chase Chance Base → {}",
                chance_target_unique.as_deref().unwrap_or("Unique")
            ),
        )
    } else if ilvl_bp.is_some() && score >= 65 {
        (
            BaseAlertTier::EndgameCraftingBase,
            format!("Endgame iLvl {} Crafting Base", ilvl_bp.unwrap_or(80)),
        )
    } else {
        (
            BaseAlertTier::StandardBase,
            "Normal Base (Rarity Locked)".to_string(),
        )
    };

    Some(BasePotentialReport {
        tier,
        badge,
        score: score.max(30),
        chance_target_unique,
        ilvl_breakpoint: ilvl_bp,
        is_exceptional_quality,
        is_exceptional_sockets,
        highlights,
        crafting_tips,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_poe2_item;

    #[test]
    fn detects_stellar_amulet_as_chase_chance_base() {
        let raw = r#"Item Class: Amulets
Rarity: Normal
Stellar Amulet
--------
Requirements:
Level: 25
--------
Item Level: 64
--------
+7 to all Attributes (implicit)"#;
        let item = parse_poe2_item(raw).expect("valid normal amulet");
        let report = analyze_base_potential(&item).expect("should report base potential");
        assert_eq!(report.tier, BaseAlertTier::ChaseChanceBase);
        assert_eq!(report.chance_target_unique.as_deref(), Some("Astramentis"));
        assert!(report.score >= 95);
    }

    #[test]
    fn detects_exceptional_two_socket_uncorrupted_helmet() {
        let raw = r#"Item Class: Helmets
Rarity: Normal
Expert Feathered Tiara
--------
Quality: +24% (augmented)
Energy Shield: 192 (augmented)
--------
Sockets: S S
--------
Item Level: 82"#;
        let item = parse_poe2_item(raw).expect("valid white helmet");
        let report = analyze_base_potential(&item).expect("should report exceptional base");
        assert_eq!(report.tier, BaseAlertTier::ExceptionalBase);
        assert!(report.is_exceptional_sockets);
        assert!(report.is_exceptional_quality);
        assert_eq!(report.ilvl_breakpoint, Some(82));
    }
}
