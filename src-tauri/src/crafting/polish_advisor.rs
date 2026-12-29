use crate::parser::{ItemRarity, ModifierKind, ParsedItem};
use crate::valuation::{CurrencyRates, EconomySnapshot};

use super::mod_pool::{classify_item_pool, DefenceProfile, ItemPoolClass};
use super::models::{
    CatalystSuggestion, EndgamePolishReport, SocketableSuggestion, VaalOutcome, VaalRiskReport,
};
use super::route_solver::resolve_material;

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn suggest_catalysts(
    item: &ParsedItem,
    class: ItemPoolClass,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Vec<CatalystSuggestion> {
    if !matches!(class, ItemPoolClass::Ring | ItemPoolClass::Amulet) {
        return Vec::new();
    }

    let catalog: &[(&str, &str, &[&str])] = &[
        ("Flesh Catalyst", "Life modifiers", &["maximum life", "life regeneration"]),
        ("Neural Catalyst", "Mana modifiers", &["maximum mana", "mana regeneration"]),
        ("Carapace Catalyst", "Defence modifiers (ES / Armour / Evasion)", &["energy shield", "armour", "evasion"]),
        ("Skittering Catalyst", "Speed modifiers (Cast / Attack Speed)", &["cast speed", "attack speed"]),
        ("Adaptive Catalyst", "Attribute modifiers (Str / Dex / Int / All)", &["strength", "dexterity", "intelligence", "all attributes"]),
        ("Reaver Catalyst", "Attack modifiers (Flat Attack Damage)", &["damage to attacks", "accuracy", "attack"]),
        ("Sibilant Catalyst", "Caster modifiers (Spell Damage / Cast)", &["spell damage", "spell skills", "cast speed"]),
        ("Chayula's Catalyst", "Chaos modifiers (Chaos Resistance / Damage)", &["chaos resistance", "chaos damage"]),
        ("Xoph's Catalyst", "Fire modifiers (Fire Res / Fire Damage)", &["fire resistance", "fire damage"]),
        ("Tul's Catalyst", "Cold modifiers (Cold Res / Cold Damage)", &["cold resistance", "cold damage"]),
        ("Esh's Catalyst", "Lightning modifiers (Lightning Res / Damage)", &["lightning resistance", "lightning damage"]),
    ];

    let mut scored: Vec<CatalystSuggestion> = Vec::new();
    for &(name, tag_desc, needles) in catalog {
        let mut matched: Vec<String> = Vec::new();
        for m in &item.modifiers {
            if matches!(m.kind, ModifierKind::Enchant | ModifierKind::Rune) {
                continue;
            }
            let norm = m.normalized_text.to_ascii_lowercase();
            if needles.iter().any(|n| norm.contains(n)) {
                matched.push(m.text.clone());
            }
        }
        if !matched.is_empty() {
            let mat = resolve_material(name, 20.0, economy, rates);
            scored.push(CatalystSuggestion {
                name: name.to_string(),
                scales_tag: tag_desc.to_string(),
                matched_mods_count: matched.len(),
                matched_mods: matched,
                cost_for_20_exalted: round2(mat.total_price_exalted),
                cost_for_20_label: rates.format_exalted(mat.total_price_exalted),
                note: "Apply 20× to reach +20% Quality (scales matching tags up to +20% before Vaaling).".to_string(),
            });
        }
    }

    scored.sort_by_key(|a| std::cmp::Reverse(a.matched_mods_count));
    scored.truncate(3);
    scored
}

fn suggest_socketables(
    item: &ParsedItem,
    class: ItemPoolClass,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> Vec<SocketableSuggestion> {
    if matches!(
        class,
        ItemPoolClass::Ring | ItemPoolClass::Amulet | ItemPoolClass::Belt | ItemPoolClass::Quiver | ItemPoolClass::Jewel
    ) {
        return Vec::new();
    }

    let def = DefenceProfile::from_item(item);
    let mut out = Vec::new();

    match class {
        ItemPoolClass::Bow
        | ItemPoolClass::Crossbow
        | ItemPoolClass::Trap
        | ItemPoolClass::MartialMelee => {
            let iron = resolve_material("Iron Rune", 1.0, economy, rates);
            out.push(SocketableSuggestion {
                name: "Iron Rune".to_string(),
                effect: "+20% increased Physical Damage (local, additive with % Phys affixes)".to_string(),
                unit_cost_exalted: iron.unit_price_exalted,
                unit_cost_label: rates.format_exalted(iron.unit_price_exalted),
                best_for: "Physical DPS martial weapons".to_string(),
            });
            let cita = resolve_material("Soul Core of Citaqualotl", 1.0, economy, rates);
            out.push(SocketableSuggestion {
                name: "Soul Core of Citaqualotl".to_string(),
                effect: "+30% increased Elemental Damage with Attacks".to_string(),
                unit_cost_exalted: cita.unit_price_exalted,
                unit_cost_label: rates.format_exalted(cita.unit_price_exalted),
                best_for: "Elemental bows, crossbows & attack weapons".to_string(),
            });
            let storm = resolve_material("Storm Rune", 1.0, economy, rates);
            out.push(SocketableSuggestion {
                name: "Storm / Glacial / Desert Rune".to_string(),
                effect: "Adds flat Lightning / Cold / Fire Damage to Attacks".to_string(),
                unit_cost_exalted: storm.unit_price_exalted,
                unit_cost_label: rates.format_exalted(storm.unit_price_exalted),
                best_for: "Budget elemental attack scaling".to_string(),
            });
        }
        ItemPoolClass::BodyArmour
        | ItemPoolClass::Helmet
        | ItemPoolClass::Gloves
        | ItemPoolClass::Boots
        | ItemPoolClass::Shield
        | ItemPoolClass::Focus => {
            if def.has_es || def.has_evasion || def.has_armour {
                let iron = resolve_material("Iron Rune", 1.0, economy, rates);
                out.push(SocketableSuggestion {
                    name: "Iron Rune".to_string(),
                    effect: "+20% increased Armour, Evasion & Energy Shield (local)".to_string(),
                    unit_cost_exalted: iron.unit_price_exalted,
                    unit_cost_label: rates.format_exalted(iron.unit_price_exalted),
                    best_for: "Maximizing flat + % defence scaling on high-roll armour".to_string(),
                });
            }
            let azcapa = resolve_material("Soul Core of Azcapa", 1.0, economy, rates);
            out.push(SocketableSuggestion {
                name: "Soul Core of Azcapa".to_string(),
                effect: "+15 Spirit (Weapon/Shield) or +10% Item Rarity (Armour)".to_string(),
                unit_cost_exalted: azcapa.unit_price_exalted,
                unit_cost_label: rates.format_exalted(azcapa.unit_price_exalted),
                best_for: "Endgame Spirit breakpoints & Magic Find".to_string(),
            });
            let tacati = resolve_material("Soul Core of Tacati", 1.0, economy, rates);
            out.push(SocketableSuggestion {
                name: "Soul Core of Tacati".to_string(),
                effect: "+7% to Chaos Resistance".to_string(),
                unit_cost_exalted: tacati.unit_price_exalted,
                unit_cost_label: rates.format_exalted(tacati.unit_price_exalted),
                best_for: "Capping endgame Chaos Resistance".to_string(),
            });
        }
        _ => {}
    }

    out
}

fn build_vaal_report(
    item: &ParsedItem,
    class: ItemPoolClass,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> VaalRiskReport {
    let vaal = resolve_material("Vaal Orb", 1.0, economy, rates);
    let omen = resolve_material("Omen of Corruption", 1.0, economy, rates);

    let mut checklist = Vec::new();
    let cur_q = item.quality.unwrap_or(0);
    if cur_q < 20 && !matches!(class, ItemPoolClass::Jewel | ItemPoolClass::Quiver | ItemPoolClass::Belt) {
        if matches!(class, ItemPoolClass::Ring | ItemPoolClass::Amulet) {
            checklist.push(format!("Apply Catalysts to +20% Quality first (currently +{cur_q}%)."));
        } else {
            checklist.push(format!("Polish Quality to +20% first (currently +{cur_q}%)."));
        }
    }
    let max_sockets = crate::valuation::base_advisor::standard_max_sockets(
        &item.item_class,
        &item.name,
        &item.base_type,
    );
    if max_sockets > 0 && item.sockets_count < max_sockets {
        checklist.push(format!(
            "Add max standard Rune Sockets ({} → {}) with Artificer's Orbs before Vaaling (Vaal can add +1 bonus socket!).",
            item.sockets_count, max_sockets
        ));
    }
    if matches!(item.rarity, ItemRarity::Normal | ItemRarity::Magic) {
        checklist.push(format!(
            "Upgrade this {:?} item to Rare and finish crafting its affixes before corrupting.",
            item.rarity
        ));
    }
    let open_p = item.open_prefixes.unwrap_or(0);
    let open_s = item.open_suffixes.unwrap_or(0);
    if item.rarity == ItemRarity::Rare && (open_p + open_s) > 0 {
        checklist.push(format!(
            "Fill remaining {} open affix slot(s) first — you cannot Exalt after corrupting.",
            open_p + open_s
        ));
    }

    let ready_to_vaal = !item.flags.corrupted && !item.flags.mirrored && checklist.is_empty();
    let supports_sockets = max_sockets > 0;
    let is_unique = item.rarity == ItemRarity::Unique;

    let recommendation = if item.flags.corrupted {
        "Already Corrupted — no further Vaal actions possible.".to_string()
    } else if !checklist.is_empty() {
        "HOLD — Finish the pre-Vaal checklist above before corrupting.".to_string()
    } else if supports_sockets {
        "READY TO VAAL — Use Omen of Corruption to eliminate the 25% 'No Change' roll when chasing +1 Socket or Corrupt Enchant.".to_string()
    } else {
        "READY TO VAAL — Use Omen of Corruption to eliminate the 25% 'No Change' roll when chasing a Corrupted Enchantment.".to_string()
    };

    let (bonus_label, bonus_detail, omen_bonus_detail) = match (supports_sockets, is_unique) {
        (true, true) => (
            "Extra Socket (+1) or Divine Over-Roll",
            "Can exceed standard max sockets (e.g., 3-socket Body/2H) or divine-stretch Unique rolls up to ×1.22.",
            "Best chase outcome on finished socketable Uniques.",
        ),
        (true, false) => (
            "Extra Socket (+1) / Over-Cap",
            "Can exceed standard max sockets (e.g., 3-socket Body Armour or 2H Weapon).",
            "Best chase outcome on finished Body Armours, Weapons & Helms.",
        ),
        (false, true) => (
            "Divine Over-Roll (Unique)",
            "Can divine-stretch Unique modifier values up to ×1.22 (no Rune sockets on this slot).",
            "High-variance chase outcome for roll-sensitive Uniques.",
        ),
        (false, false) => (
            "Corrupted Value Reroll / No Extra Socket",
            "This slot does not support standard Rune sockets — Vaaling focuses on Corrupted Enchantments instead.",
            "Note: This item class cannot roll +1 Rune Socket.",
        ),
    };

    let standard_outcomes = vec![
        VaalOutcome {
            label: "No Change (Corrupted Only)".to_string(),
            chance_pct: 25.0,
            sentiment: "neutral".to_string(),
            detail: "Item becomes Corrupted with no stat changes.".to_string(),
        },
        VaalOutcome {
            label: "Corrupted Enchantment".to_string(),
            chance_pct: 25.0,
            sentiment: "positive".to_string(),
            detail: "Adds a powerful Vaal Enchantment implicit to the item.".to_string(),
        },
        VaalOutcome {
            label: bonus_label.to_string(),
            chance_pct: 25.0,
            sentiment: if supports_sockets || is_unique {
                "positive".to_string()
            } else {
                "neutral".to_string()
            },
            detail: bonus_detail.to_string(),
        },
        VaalOutcome {
            label: "Reroll 1–3 Affixes (Brick Risk)".to_string(),
            chance_pct: 25.0,
            sentiment: "negative".to_string(),
            detail: "Replaces 1 to 3 non-fractured modifiers randomly — can ruin finished gear.".to_string(),
        },
    ];

    let omen_outcomes = vec![
        VaalOutcome {
            label: "Corrupted Enchantment".to_string(),
            chance_pct: 33.3,
            sentiment: "positive".to_string(),
            detail: "No Change removed — higher chance for a chase Vaal Enchantment.".to_string(),
        },
        VaalOutcome {
            label: bonus_label.to_string(),
            chance_pct: 33.3,
            sentiment: if supports_sockets || is_unique {
                "positive".to_string()
            } else {
                "neutral".to_string()
            },
            detail: omen_bonus_detail.to_string(),
        },
        VaalOutcome {
            label: "Reroll 1–3 Affixes (Brick Risk)".to_string(),
            chance_pct: 33.4,
            sentiment: "negative".to_string(),
            detail: "Brick risk rises from 25% → 33.4% when Omen of Corruption is active.".to_string(),
        },
    ];

    VaalRiskReport {
        ready_to_vaal,
        recommendation,
        pre_vaal_checklist: checklist,
        vaal_cost_exalted: vaal.unit_price_exalted,
        vaal_cost_label: rates.format_exalted(vaal.unit_price_exalted),
        omen_corruption_cost_exalted: omen.unit_price_exalted,
        omen_corruption_cost_label: rates.format_exalted(omen.unit_price_exalted),
        standard_outcomes,
        omen_outcomes,
    }
}

pub fn build_endgame_polish_report(
    item: &ParsedItem,
    economy: &EconomySnapshot,
    rates: &CurrencyRates,
) -> EndgamePolishReport {
    let class = classify_item_pool(item);
    EndgamePolishReport {
        catalysts: suggest_catalysts(item, class, economy, rates),
        socketables: suggest_socketables(item, class, economy, rates),
        vaal_risk: build_vaal_report(item, class, economy, rates),
    }
}
