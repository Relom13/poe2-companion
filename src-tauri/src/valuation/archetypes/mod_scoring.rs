#![allow(clippy::if_same_then_else)]

use crate::parser::{ParsedItem, ParsedModifier};

pub(super) fn is_local_weapon_damage_mod(m: &ParsedModifier) -> bool {
    let norm = m.normalized_text.to_ascii_lowercase();
    norm.contains("adds # to # physical damage")
        || norm.contains("adds # to # fire damage")
        || norm.contains("adds # to # cold damage")
        || norm.contains("adds # to # lightning damage")
        || norm.contains("adds # to # chaos damage")
        || norm.contains("#% increased physical damage")
        || norm.contains("#% increased attack speed")
}

pub(super) fn is_local_defence_mod(m: &ParsedModifier) -> bool {
    let norm = m.normalized_text.to_ascii_lowercase();
    norm.contains("increased armour")
        || norm.contains("increased evasion")
        || norm.contains("increased energy shield")
        || norm.contains("to armour")
        || norm.contains("to evasion rating")
        || norm.contains("to maximum energy shield")
}

pub(crate) fn is_elemental_res_mod(m: &ParsedModifier) -> Option<f64> {
    let norm = m.normalized_text.to_ascii_lowercase();
    let val = m.primary_value?;
    if norm.contains("to all elemental resistances") {
        Some(val * 3.0)
    } else if norm.contains("to fire resistance")
        || norm.contains("to cold resistance")
        || norm.contains("to lightning resistance")
    {
        Some(val)
    } else {
        None
    }
}

pub(crate) fn is_chaos_res_mod(m: &ParsedModifier) -> Option<f64> {
    let norm = m.normalized_text.to_ascii_lowercase();
    if norm.contains("to chaos resistance") {
        m.primary_value
    } else {
        None
    }
}

pub(crate) fn is_flat_attack_damage_mod(m: &ParsedModifier) -> Option<f64> {
    let norm = m.normalized_text.to_ascii_lowercase();
    if norm.contains("adds # to #") && norm.contains("damage to attacks") {
        m.primary_value
    } else {
        None
    }
}

pub(crate) fn is_damage_as_extra_mod(m: &ParsedModifier) -> Option<f64> {
    let norm = m.normalized_text.to_ascii_lowercase();
    if norm.contains("damage as extra") && !norm.contains("enemies") && !norm.contains("monsters") {
        m.primary_value
    } else {
        None
    }
}

pub(crate) fn is_caster_increased_damage_mod(m: &ParsedModifier) -> Option<f64> {
    let norm = m.normalized_text.to_ascii_lowercase();
    if norm.contains("with attacks")
        || norm.contains("with bow")
        || norm.contains("minion")
        || norm.contains("ally")
        || norm.contains("allies")
        || norm.contains("presence")
    {
        return None;
    }
    if norm.contains("increased spell damage")
        || norm.contains("increased fire damage")
        || norm.contains("increased cold damage")
        || norm.contains("increased lightning damage")
        || norm.contains("increased chaos damage")
        || norm.contains("increased elemental damage")
    {
        m.primary_value
    } else {
        None
    }
}

pub(crate) fn is_attribute_mod(m: &ParsedModifier) -> Option<f64> {
    let norm = m.normalized_text.to_ascii_lowercase();
    let val = m.primary_value?;
    if norm.contains("to all attributes") {
        Some(val * 3.0)
    } else if norm.contains("to strength and ")
        || norm.contains("to dexterity and ")
        || norm.contains("to intelligence and ")
    {
        Some(val * 2.0)
    } else if norm == "+# to strength"
        || norm == "+# to dexterity"
        || norm == "+# to intelligence"
    {
        Some(val)
    } else {
        None
    }
}

/// Returns `true` for low-demand dead/filler modifiers that should receive zero priority
/// and weight in Rare valuation and crafting-potential checks.
pub fn is_dead_or_filler_mod(normalized_text: &str) -> bool {
    let norm = normalized_text.to_ascii_lowercase();
    [
        "life regeneration per second",
        "thorns damage",
        "light radius",
        "attribute requirements",
        "stun threshold",
        "ailment threshold",
        "charm effect duration",
        "charm charges",
        "minions have #% increased area of effect",
        "per enemy killed",
        "per enemy hit",
        "flask charges",
    ]
    .iter()
    .any(|needle| norm.contains(needle))
}

pub(crate) fn is_exact_breakpoint_mod(m: &ParsedModifier) -> bool {
    let norm = m.normalized_text.to_ascii_lowercase();
    if norm.contains("charm slot") {
        return m.primary_value.unwrap_or(0.0) >= 2.0;
    }
    norm.contains("to level of all")
        || norm.contains("to level of ")
        || norm.contains("additional arrow")
        || norm.contains("additional projectile")
        || norm.contains("increased movement speed")
}

/// Returns the commercial per-unit weight of a Rare modifier for Weighted Similarity Auto-Pricing.
/// Returns 0.0 for dead/low-tier filler mods so they never pollute similarity scoring.
pub(crate) fn auto_price_unit_weight(m: &ParsedModifier, is_jewel: bool) -> f64 {
    if is_dead_or_filler_mod(&m.normalized_text) {
        return 0.0;
    }
    let norm = m.normalized_text.to_ascii_lowercase();
    let val = m.primary_value.unwrap_or(0.0);
    if val <= 0.0 {
        return 0.0;
    }

    if is_jewel {
        return if norm.contains("maximum energy shield")
            || norm.contains("critical damage bonus")
            || norm.contains("critical hit chance")
            || norm.contains("attack speed")
            || norm.contains("cast speed")
            || norm.contains("skill speed")
            || norm.contains("spirit")
            || norm.contains("reservation")
            || norm.contains("damage")
            || norm.contains("minion")
        {
            2.5
        } else {
            1.0
        };
    }

    // Dead low-tier filler mods (T6+) contribute 0 weight unless they are resistances/fractured
    if let Some(t) = m.tier {
        if t >= 6 && !m.is_fractured {
            return 0.0;
        }
    }

    if norm.contains("to spirit") {
        2.6
    } else if norm.contains("to chaos resistance") {
        1.8
    } else if norm.contains("to all attributes") {
        5.4
    } else if norm.contains("to strength and ")
        || norm.contains("to dexterity and ")
        || norm.contains("to intelligence and ")
    {
        3.6
    } else if norm == "+# to strength"
        || norm == "+# to dexterity"
        || norm == "+# to intelligence"
    {
        1.8
    } else if norm.contains("to maximum life") {
        0.9
    } else if norm.contains("to maximum mana") {
        0.65
    } else if norm.contains("increased rarity of items found") {
        2.2
    } else if norm.contains("+#% to critical hit chance") && val >= 2.0 {
        4.0
    } else if (norm.contains("increased critical hit chance")
        || norm.contains("critical hit chance for spells"))
        && val >= 25.0
    {
        1.6
    } else if norm.contains("adds # to #")
        && norm.contains("damage to attacks")
        && val >= 12.0
    {
        1.8
    } else if norm.contains("increased maximum energy shield") && val >= 15.0 {
        2.2
    } else if norm.contains("to maximum energy shield") && val >= 30.0 {
        1.1
    } else if norm.contains("increased skill speed") && val >= 8.0 {
        3.2
    } else if norm.contains("increased projectile speed") && val >= 20.0 {
        1.2
    } else if norm.contains("increased damage with bow skills") && val >= 25.0 {
        1.3
    } else if norm.contains("minions deal #% increased damage") && val >= 25.0 {
        1.3
    } else if norm.contains("increased mana regeneration rate") && val >= 35.0 {
        1.0
    } else if norm.contains("increased attack speed") || norm.contains("increased cast speed") {
        3.5
    } else if norm.contains("critical damage bonus") {
        2.2
    } else if norm.contains("damage as extra") {
        2.8
    } else if norm.contains("increased spell damage")
        || norm.contains("increased elemental damage with attacks")
    {
        1.1
    } else if norm.contains("increased chaos damage")
        || norm.contains("increased lightning damage")
        || norm.contains("increased cold damage")
        || norm.contains("increased fire damage")
    {
        1.4
    } else if matches!(m.tier, Some(1 | 2)) {
        1.2
    } else if matches!(m.tier, Some(3 | 4)) {
        0.6
    } else {
        0.0
    }
}

/// Scores a modifier's commercial priority on a Rare item (0 = dead/low-tier mod that should NOT be auto-checked).
pub(crate) fn rare_mod_priority_score(
    m: &ParsedModifier,
    is_jewel: bool,
    is_caster_weapon: bool,
) -> u8 {
    let norm = m.normalized_text.to_ascii_lowercase();
    let val = m.primary_value.unwrap_or(0.0);

    if is_exact_breakpoint_mod(m) {
        return 100;
    }
    if is_dead_or_filler_mod(&m.normalized_text) {
        return 0;
    }

    // On Rare Jewels, small % rolls (5-18%) are top-tier and have no T1-T9 tier tag.
    if is_jewel {
        if norm.contains("maximum energy shield")
            || norm.contains("critical damage bonus")
            || norm.contains("critical hit chance")
            || norm.contains("attack speed")
            || norm.contains("cast speed")
            || norm.contains("skill speed")
            || norm.contains("reservation")
            || norm.contains("spirit")
            || norm.contains("damage")
            || norm.contains("ailment")
            || norm.contains("minion")
        {
            return 80;
        }
        return 45;
    }

    // Reject low-tier dead rolls when Ctrl+Alt+C Tier info is present (T1 is best, T5+ is weak filler)
    if let Some(t) = m.tier {
        if t >= 5 {
            return 0;
        }
    }

    if norm.contains("to spirit") && val >= 25.0 {
        return 92;
    }
    if norm.contains("+#% to critical hit chance") && val >= 2.0 {
        return 90;
    }
    if is_caster_weapon {
        if norm.contains("damage as extra") && val >= 18.0 {
            return 90;
        }
        if norm.contains("increased spell damage") && val >= 55.0 {
            return 86;
        }
        if norm.contains("allies in your presence") && val >= 25.0 {
            return 84;
        }
        if norm.contains("increased cast speed") && val >= 14.0 {
            return 82;
        }
    }

    if norm.contains("to maximum life") && val >= 55.0 {
        return 85;
    }
    if norm.contains("increased maximum energy shield") && val >= 15.0 {
        return 84;
    }
    if norm.contains("adds # to #")
        && norm.contains("damage to attacks")
        && val >= 12.0
    {
        return 82;
    }
    if norm.contains("critical damage bonus") && val >= 15.0 {
        return 82;
    }
    if norm.contains("increased skill speed") && val >= 8.0 {
        return 80;
    }
    if norm.contains("to all elemental resistances") && val >= 12.0 {
        return 80;
    }
    if norm.contains("to maximum energy shield") && val >= 30.0 {
        return 78;
    }
    if (norm.contains("increased critical hit chance")
        || norm.contains("critical hit chance for spells"))
        && val >= 25.0
    {
        return 78;
    }
    if norm.contains("minions deal #% increased damage") && val >= 25.0 {
        return 78;
    }
    if norm.contains("to maximum mana") && val >= 65.0 {
        return 76;
    }
    if norm.contains("increased damage with bow skills") && val >= 25.0 {
        return 76;
    }
    if norm.contains("increased cast speed") && val >= 10.0 {
        return 78;
    }
    if norm.contains("increased attack speed") && val >= 10.0 {
        return 78;
    }
    if norm.contains("increased mana regeneration rate") && val >= 35.0 {
        return 75;
    }
    if norm.contains("increased rarity of items found") && val >= 18.0 {
        return 75;
    }
    if norm.contains("increased projectile speed") && val >= 20.0 {
        return 74;
    }
    if (norm.contains("to fire resistance")
        || norm.contains("to cold resistance")
        || norm.contains("to lightning resistance"))
        && val >= 30.0
    {
        return 73;
    }
    if norm.contains("to chaos resistance") && val >= 13.0 {
        return 77;
    }
    if norm.contains("damage as extra") && val >= 15.0 {
        return 80;
    }
    if norm.contains("increased spell damage") && val >= 45.0 {
        return 75;
    }
    if norm.contains("increased elemental damage with attacks") && val >= 25.0 {
        return 75;
    }
    if norm.contains("to all attributes") && val >= 10.0 {
        return 80;
    }
    if is_attribute_mod(m).is_some() && val >= 25.0 {
        return 72;
    }
    if matches!(m.tier, Some(1)) {
        return 70;
    }
    0
}

fn movement_speed_breakpoint(val: f64) -> f64 {
    for &step in &[35.0, 30.0, 25.0, 20.0, 15.0, 10.0] {
        if val >= step {
            return step;
        }
    }
    val.floor()
}

pub(super) fn recommended_min_for_mod(m: &ParsedModifier) -> (Option<f64>, bool) {
    let Some(val) = m.primary_value else {
        return (None, false);
    };
    let norm = m.normalized_text.to_ascii_lowercase();

    if norm.contains("increased movement speed") {
        return (Some(movement_speed_breakpoint(val)), true);
    }
    if is_exact_breakpoint_mod(m) {
        return (Some(val.floor()), true);
    }
    if val < 0.0 {
        let relaxed = (val * 1.15).floor().min(val);
        return (Some(relaxed), false);
    }
    if m.is_over_rolled {
        // Preserve near-exact roll on Vaal over-rolled mods so we never fall back into normal range!
        let is_inverted = match (m.roll_min, m.roll_max) {
            (Some(rmin), Some(rmax)) => rmin > rmax + 1e-6,
            _ => false,
        };
        if is_inverted {
            // For inverted ranges (e.g. `52(75-60)% reduced ...`), lower is better so a `min` floor is backwards.
            return (None, true);
        }
        let min_v = if let Some(rmax) = m.roll_max {
            (val * 0.97).max(rmax + 1.0).floor()
        } else {
            (val * 0.97).floor()
        };
        return (Some(min_v), true);
    }
    let mult = if rare_mod_priority_score(m, false, false) >= 75 {
        0.90
    } else {
        0.85
    };
    let rounded = (val * mult).floor();
    (Some(if rounded > 0.0 { rounded } else { val }), false)
}

/// Computes projected +20% Quality weapon DPS for uncorrupted weapons below 20% quality.
pub(super) fn estimate_20q_dps(item: &ParsedItem) -> Option<f64> {
    if item.flags.corrupted {
        return None;
    }
    let pdps = item.weapon.physical_dps?;
    let total = item.weapon.total_dps?;
    let current_q = item.quality.unwrap_or(0).max(0) as f64;
    if current_q >= 20.0 || pdps <= 0.0 {
        return None;
    }
    let non_phys = (total - pdps).max(0.0);
    let scaled_pdps = pdps * (1.20 / (1.0 + current_q / 100.0));
    Some(((scaled_pdps + non_phys) * 10.0).round() / 10.0)
}

/// Returns `true` for Pinnacle / Boss Variant Uniques whose market value swings 10x-100x
/// depending on rolled variant modifiers rather than generic base floor.
pub(crate) fn is_boss_variant_unique(item_name: &str) -> bool {
    let lower = item_name.trim().to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "morior invictus"
            | "against the darkness"
            | "prism of belief"
            | "from nothing"
            | "megalomaniac"
            | "controlled metamorphosis"
            | "heroic tragedy"
            | "grand spectrum"
            | "heart of the well"
    )
}

/// Evaluates whether a modifier defines the price variant of a Boss Variant Unique.
/// Returns `(should_enable, recommended_min, is_breakpoint)`.
pub(crate) fn is_variant_defining_mod(
    item_name: &str,
    m: &ParsedModifier,
) -> (bool, Option<f64>, bool) {
    if m.kind == crate::parser::ModifierKind::Rune {
        return (false, None, false);
    }
    let name = item_name.trim().to_ascii_lowercase();
    let norm = m.normalized_text.to_ascii_lowercase();

    match name.as_str() {
        "morior invictus" => {
            if matches!(
                m.kind,
                crate::parser::ModifierKind::Explicit | crate::parser::ModifierKind::Fractured
            ) && (norm.contains("per socketed") || norm.contains("socketed rune"))
            {
                (true, m.primary_value.map(|v| v.floor()), true)
            } else {
                (false, None, false)
            }
        }
        "against the darkness" => {
            if norm.contains("passives in radius") || norm.contains("passive skills in radius") {
                let rec = m
                    .primary_value
                    .map(|v| if v <= 6.0 { v.floor() } else { (v * 0.9).floor() });
                (true, rec, true)
            } else {
                (false, None, false)
            }
        }
        "prism of belief" => {
            if norm.contains("to level of all") {
                (true, m.primary_value.map(|v| v.floor()), true)
            } else {
                (false, None, false)
            }
        }
        "from nothing" => {
            if norm.contains("passives in radius of")
                || norm.contains("passive skills in radius of")
                || norm.contains("can be allocated")
            {
                (true, None, true)
            } else {
                (false, None, false)
            }
        }
        "megalomaniac" => {
            if norm.contains("allocates ") {
                (true, None, true)
            } else {
                (false, None, false)
            }
        }
        "controlled metamorphosis" => {
            if norm.contains("affects passives in") || norm.contains("affects passive skills in") {
                (true, None, true)
            } else if norm.contains("resistance") {
                if let Some(val) = m.primary_value {
                    if val >= -10.0 {
                        let relaxed = if val < 0.0 {
                            (val * 1.15).floor().min(val)
                        } else {
                            (val * 0.85).floor()
                        };
                        return (true, Some(relaxed), false);
                    }
                }
                (false, None, false)
            } else {
                (false, None, false)
            }
        }
        "heroic tragedy" | "grand spectrum" | "heart of the well" => {
            if matches!(
                m.kind,
                crate::parser::ModifierKind::Explicit | crate::parser::ModifierKind::Implicit
            ) {
                let (rec, bp) = recommended_min_for_mod(m);
                (true, rec, bp)
            } else {
                (false, None, false)
            }
        }
        _ => (false, None, false),
    }
}

/// Scores a Precursor Tablet modifier (80..=96 for rewarding mods, 0 for low-impact filler).
pub(crate) fn score_tablet_mod(m: &ParsedModifier) -> u8 {
    let norm = m.normalized_text.to_ascii_lowercase();
    if norm.contains("additional breach") {
        96
    } else if norm.contains("quantity of items found in your maps") {
        95
    } else if norm.contains("increased pack size") {
        90
    } else if norm.contains("breach")
        && (norm.contains("splinter")
            || norm.contains("monster")
            || norm.contains("clasp")
            || norm.contains("density"))
    {
        88
    } else if norm.contains("irradiated") {
        88
    } else if norm.contains("ritual")
        || norm.contains("deferral")
        || norm.contains("reroll")
        || norm.contains("tribute")
    {
        86
    } else if norm.contains("expedition") || norm.contains("logbook") || norm.contains("runic") {
        86
    } else if norm.contains("delirium") || norm.contains("simulacrum") {
        86
    } else if norm.contains("rarity of items found in your maps") {
        84
    } else if norm.contains("experience") {
        82
    } else if norm.contains("gold found") {
        80
    } else {
        0
    }
}

/// Scores a Waystone modifier (positive reward / Delirium mods only; 0 for dangerous rip mods).
pub(crate) fn score_waystone_mod(m: &ParsedModifier) -> u8 {
    let norm = m.normalized_text.to_ascii_lowercase();
    let val = m.primary_value.unwrap_or(0.0);

    // Never auto-filter for dangerous rip / monster-buff modifiers
    if [
        "player",
        "penetrates",
        "additional",
        "crit",
        "speed",
        "damage",
        "curses",
    ]
    .iter()
    .any(|bad| norm.contains(bad))
    {
        return 0;
    }

    if norm.contains("delirious") {
        95
    } else if norm.contains("quantity of items") {
        92
    } else if norm.contains("rarity of items found") && val >= 45.0 {
        88
    } else if norm.contains("pack size") && val >= 18.0 {
        86
    } else if norm.contains("rare monsters") && val >= 25.0 {
        85
    } else if norm.contains("splinters") {
        85
    } else if norm.contains("experience") {
        80
    } else if norm.contains("magic monsters") && val >= 35.0 {
        78
    } else {
        0
    }
}
