use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::build_guide::models::{BuildItemSet, BuildItemSlot, Pob2Build};
use crate::parser::models::{ItemRarity, ModifierKind, ParsedItem, ParsedModifier};
use crate::parser::parse_poe2_item;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatDelta {
    pub label: String,
    pub current: f64,
    pub candidate: f64,
    pub delta: f64,
    pub unit: String,
    pub is_positive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotComparison {
    pub slot_name: String,
    pub equipped_name: String,
    pub equipped_base: String,
    pub equipped_rarity: String,
    pub verdict: String,
    pub deltas: Vec<StatDelta>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildUpgradeReport {
    pub build_title: String,
    pub build_class: String,
    pub comparisons: Vec<SlotComparison>,
    pub requirement_warnings: Vec<String>,
}

#[derive(Debug, Default, Clone)]
struct ExtractedStats {
    total_dps: f64,
    armour: f64,
    evasion: f64,
    energy_shield: f64,
    spirit: f64,
    life: f64,
    mana: f64,
    movement_speed: f64,
    fire_res: f64,
    cold_res: f64,
    lightning_res: f64,
    chaos_res: f64,
    strength: f64,
    dexterity: f64,
    intelligence: f64,
}

fn re_pob_tags() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\{[^}]*\}").expect("valid pob tag regex"))
}

fn re_signed_num() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"([+-]?\d+(?:\.\d+)?)").expect("valid signed num regex"))
}

fn re_first_num() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(\d+(?:\.\d+)?)").expect("valid first num regex"))
}

fn map_item_class_to_slots(item_class: &str) -> Option<&'static [&'static str]> {
    let lower = item_class.trim().to_ascii_lowercase();
    match lower.as_str() {
        "body armours" | "body armour" => Some(&["Body Armour"]),
        "helmets" | "helmet" => Some(&["Helmet"]),
        "gloves" => Some(&["Gloves"]),
        "boots" => Some(&["Boots"]),
        "belts" | "belt" => Some(&["Belt"]),
        "amulets" | "amulet" => Some(&["Amulet"]),
        "rings" | "ring" => Some(&["Ring 1", "Ring 2"]),
        "shields" | "shield" | "bucklers" | "buckler" | "foci" | "focus" | "quivers" | "quiver" => {
            Some(&["Weapon 2", "Offhand 1"])
        }
        "bows"
        | "crossbows"
        | "wands"
        | "staves"
        | "warstaves"
        | "sceptres"
        | "quarterstaves"
        | "spears"
        | "flails"
        | "claws"
        | "daggers"
        | "one hand swords"
        | "thrusting one hand swords"
        | "two hand swords"
        | "one hand axes"
        | "two hand axes"
        | "one hand maces"
        | "two hand maces" => Some(&["Weapon 1"]),
        _ => {
            if lower.contains("sword")
                || lower.contains("axe")
                || lower.contains("mace")
                || lower.contains("bow")
                || lower.contains("staff")
                || lower.contains("wand")
                || lower.contains("sceptre")
                || lower.contains("spear")
                || lower.contains("flail")
                || lower.contains("dagger")
                || lower.contains("claw")
            {
                Some(&["Weapon 1"])
            } else {
                None
            }
        }
    }
}

fn is_weapon_class(item_class: &str) -> bool {
    let lower = item_class.trim().to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "bows"
            | "crossbows"
            | "wands"
            | "staves"
            | "warstaves"
            | "sceptres"
            | "quarterstaves"
            | "spears"
            | "flails"
            | "claws"
            | "daggers"
            | "one hand swords"
            | "thrusting one hand swords"
            | "two hand swords"
            | "one hand axes"
            | "two hand axes"
            | "one hand maces"
            | "two hand maces"
    )
}

fn select_active_item_set(build: &Pob2Build) -> Option<&BuildItemSet> {
    if build.item_sets.is_empty() {
        return None;
    }
    if let Some(ref active_id) = build.active_item_set_id {
        if let Some(found) = build.item_sets.iter().find(|s| s.id == *active_id) {
            return Some(found);
        }
    }
    build.item_sets.first()
}

fn strip_pob_tags(line: &str) -> String {
    re_pob_tags().replace_all(line, "").trim().to_string()
}

/// Normalizes PoB2 raw item text so `parse_poe2_item` can parse it cleanly even when
/// PoB2 omits `Item Class:` or `--------` separators or attaches `{crafted}`/`{implicit}` tags.
fn normalize_pob_raw_text(raw: &str, fallback_item_class: &str) -> String {
    let mut cleaned_lines: Vec<String> = Vec::new();
    let mut has_item_class = false;
    let mut has_rarity = false;
    let mut has_separator = false;

    for raw_line in raw.replace("\r\n", "\n").lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower == "--------" {
            has_separator = true;
            cleaned_lines.push("--------".to_string());
            continue;
        }
        if lower.starts_with("unique id:")
            || lower.starts_with("selected variant:")
            || lower.starts_with("variant:")
            || lower.starts_with("prefix:")
            || lower.starts_with("suffix:")
            || lower.starts_with("catalyst:")
            || lower.starts_with("catalystquality:")
            || lower.starts_with("levelreq:")
            || lower.starts_with("crafted:")
            || lower.starts_with("implicits:")
            || lower.starts_with("league:")
        {
            if lower.starts_with("implicits:") && !has_separator {
                cleaned_lines.push("--------".to_string());
                has_separator = true;
            }
            continue;
        }

        if lower.starts_with("item class:") {
            has_item_class = true;
        } else if lower.starts_with("rarity:") {
            has_rarity = true;
        } else if lower.starts_with("evasion:") {
            // PoB2 sometimes uses "Evasion:" instead of "Evasion Rating:"
            let val = trimmed["evasion:".len()..].trim();
            cleaned_lines.push(format!("Evasion Rating: {val}"));
            continue;
        }

        let is_crafted = lower.contains("{crafted}");
        let is_implicit = lower.contains("{implicit}");
        let stripped = strip_pob_tags(trimmed);
        if stripped.is_empty() {
            continue;
        }

        // Convert leading PoB2 tags into trailing PoE 2 parser tags
        let mut line = stripped;
        if is_implicit && !line.contains("(implicit)") {
            line.push_str(" (implicit)");
        } else if is_crafted && !line.contains("(crafted)") {
            line.push_str(" (crafted)");
        }
        cleaned_lines.push(line);
    }

    let mut out = Vec::with_capacity(cleaned_lines.len() + 3);
    if !has_item_class && !fallback_item_class.is_empty() {
        out.push(format!("Item Class: {fallback_item_class}"));
    }
    if !has_rarity {
        out.push("Rarity: Rare".to_string());
    }
    out.extend(cleaned_lines);

    // If PoB2 omitted `--------`, insert a separator after the header block so
    // `parse_poe2_item` accepts the text.
    if !has_separator {
        let mut insert_at = 0usize;
        for (idx, line) in out.iter().enumerate() {
            let l = line.to_ascii_lowercase();
            if l.starts_with("item class:") || l.starts_with("rarity:") {
                insert_at = idx + 1;
            } else if idx < insert_at + 2
                && !line.contains(':')
                && !line.contains('%')
                && !re_first_num().is_match(line)
            {
                insert_at = idx + 1;
            } else {
                break;
            }
        }
        if insert_at > 0 && insert_at < out.len() {
            out.insert(insert_at, "--------".to_string());
        } else {
            out.push("--------".to_string());
        }
    }

    out.join("\n")
}

fn parse_equipped_slot(slot: &BuildItemSlot, candidate_item_class: &str) -> ParsedItem {
    let raw = slot.raw_text.trim();
    if !raw.is_empty() {
        let normalized = normalize_pob_raw_text(raw, candidate_item_class);
        if let Some(parsed) = parse_poe2_item(&normalized) {
            return parsed;
        }
    }

    // Fallback: construct minimal ParsedItem from slot metadata and key_mods
    let mut modifiers = Vec::new();
    for (idx, m) in slot.key_mods.iter().enumerate() {
        let cleaned = strip_pob_tags(m);
        if cleaned.is_empty() {
            continue;
        }
        modifiers.push(ParsedModifier {
            id: format!("pob_mod_{idx}"),
            kind: ModifierKind::Explicit,
            text: cleaned.clone(),
            normalized_text: cleaned,
            values: Vec::new(),
            primary_value: None,
            roll_min: None,
            roll_max: None,
            roll_percentile: None,
            is_over_rolled: false,
            is_unscalable: false,
            tier: None,
            mod_name: None,
            tags: Vec::new(),
            is_fractured: false,
            trade_stat_id: None,
            trade_stat_text: None,
        });
    }

    let rarity = match slot.rarity.trim().to_ascii_lowercase().as_str() {
        "unique" => ItemRarity::Unique,
        "rare" => ItemRarity::Rare,
        "magic" => ItemRarity::Magic,
        "normal" => ItemRarity::Normal,
        _ => ItemRarity::Unknown,
    };

    ParsedItem {
        id: slot.item_id.clone(),
        parsed_at: String::new(),
        raw_text: slot.raw_text.clone(),
        item_class: candidate_item_class.to_string(),
        rarity,
        name: slot.name.clone(),
        base_type: slot.base_type.clone(),
        item_level: None,
        quality: None,
        waystone_tier: None,
        stack_size: None,
        sockets_count: 0,
        weapon: Default::default(),
        defences: Default::default(),
        requirements: Default::default(),
        flags: Default::default(),
        modifiers,
        prefix_count: None,
        suffix_count: None,
        max_prefixes: None,
        max_suffixes: None,
        open_prefixes: None,
        open_suffixes: None,
        has_advanced_mod_info: false,
        valuation: None,
    }
}

fn first_signed_value(text: &str) -> Option<f64> {
    re_signed_num()
        .captures(text)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<f64>().ok())
}

fn extract_stats(item: &ParsedItem, fallback_raw_text: Option<&str>) -> ExtractedStats {
    let mut stats = ExtractedStats {
        total_dps: item.weapon.total_dps.unwrap_or(0.0),
        armour: item.defences.armour.unwrap_or(0) as f64,
        evasion: item.defences.evasion.unwrap_or(0) as f64,
        energy_shield: item.defences.energy_shield.unwrap_or(0) as f64,
        spirit: item.defences.spirit.unwrap_or(0) as f64,
        ..Default::default()
    };

    // Supplemental defence scan from PoB2 raw text if parser missed lines due to format quirks
    if let Some(raw) = fallback_raw_text {
        for line in raw.lines() {
            let trimmed = line.trim();
            if let Some((k, v)) = trimmed.split_once(':') {
                let key = k.trim().to_ascii_lowercase();
                if let Some(num) = re_first_num()
                    .find(v)
                    .and_then(|m| m.as_str().parse::<f64>().ok())
                {
                    match key.as_str() {
                        "armour" if stats.armour == 0.0 => stats.armour = num,
                        "evasion" | "evasion rating" if stats.evasion == 0.0 => stats.evasion = num,
                        "energy shield" if stats.energy_shield == 0.0 => stats.energy_shield = num,
                        "spirit" if stats.spirit == 0.0 => stats.spirit = num,
                        _ => {}
                    }
                }
            }
        }
    }

    for m in &item.modifiers {
        let lower = m.text.to_ascii_lowercase();
        let Some(val) = m.primary_value.or_else(|| first_signed_value(&m.text)) else {
            continue;
        };

        // Life / Mana / Spirit (flat)
        if lower.contains("to maximum life") {
            stats.life += val;
        } else if lower.contains("to maximum mana") {
            stats.mana += val;
        } else if lower.contains("to spirit") && !lower.contains("reservation") {
            stats.spirit += val;
        }

        // Movement Speed
        if lower.contains("movement speed") && lower.contains('%') {
            stats.movement_speed += val;
        }

        // Resistances
        if lower.contains("to all elemental resistances") {
            stats.fire_res += val;
            stats.cold_res += val;
            stats.lightning_res += val;
        } else {
            if lower.contains("fire and cold resistances") {
                stats.fire_res += val;
                stats.cold_res += val;
            } else if lower.contains("fire and lightning resistances") {
                stats.fire_res += val;
                stats.lightning_res += val;
            } else if lower.contains("cold and lightning resistances") {
                stats.cold_res += val;
                stats.lightning_res += val;
            } else if lower.contains("to fire resistance") {
                stats.fire_res += val;
            } else if lower.contains("to cold resistance") {
                stats.cold_res += val;
            } else if lower.contains("to lightning resistance") {
                stats.lightning_res += val;
            }
        }
        if lower.contains("to chaos resistance") {
            stats.chaos_res += val;
        }

        // Attributes
        if lower.contains("to all attributes") {
            stats.strength += val;
            stats.dexterity += val;
            stats.intelligence += val;
        } else if lower.contains("strength and dexterity") {
            stats.strength += val;
            stats.dexterity += val;
        } else if lower.contains("strength and intelligence") {
            stats.strength += val;
            stats.intelligence += val;
        } else if lower.contains("dexterity and intelligence") {
            stats.dexterity += val;
            stats.intelligence += val;
        } else if lower.contains("to strength") {
            stats.strength += val;
        } else if lower.contains("to dexterity") {
            stats.dexterity += val;
        } else if lower.contains("to intelligence") {
            stats.intelligence += val;
        }
    }

    stats
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn push_delta(deltas: &mut Vec<StatDelta>, label: &str, current: f64, candidate: f64, unit: &str) {
    let delta = round1(candidate - current);
    if delta.abs() < 0.05 {
        return;
    }
    deltas.push(StatDelta {
        label: label.to_string(),
        current: round1(current),
        candidate: round1(candidate),
        delta,
        unit: unit.to_string(),
        is_positive: delta > 0.0,
    });
}

fn compute_verdict(deltas: &[StatDelta], is_weapon: bool) -> String {
    let mut score = 0.0;
    for d in deltas {
        let weight = match d.label.as_str() {
            "Total DPS" => {
                if is_weapon {
                    0.5
                } else {
                    0.2
                }
            }
            "Life" => 0.35,
            "Energy Shield" => 0.2,
            "Mana" => 0.1,
            "Spirit" => 1.5,
            "Movement Speed" => 2.0,
            "Fire Res" | "Cold Res" | "Lightning Res" => 0.6,
            "Chaos Res" => 0.85,
            "Armour" | "Evasion" => 0.05,
            "Strength" | "Dexterity" | "Intelligence" => 0.3,
            _ => 0.1,
        };
        score += d.delta * weight;
    }

    if score >= 8.0 {
        "upgrade".to_string()
    } else if score <= -8.0 {
        "downgrade".to_string()
    } else {
        "sidegrade".to_string()
    }
}

fn check_res_drop_warning(
    warnings: &mut Vec<String>,
    label: &str,
    build_res: Option<f64>,
    current_item_res: f64,
    candidate_item_res: f64,
) {
    let delta = candidate_item_res - current_item_res;
    if delta >= 0.0 {
        return;
    }
    if let Some(current_total) = build_res {
        let projected = current_total + delta;
        if current_total >= 75.0 && projected < 75.0 {
            warnings.push(format!(
                "{label} drops below cap: {:.0}% → {:.0}% ({:+.0}%)",
                current_total, projected, delta
            ));
        }
    }
}

/// Compares a copied PoE 2 gear item against the matching slot(s) in the active PoB2 build.
/// Returns `None` for non-gear items (waystones, currency, gems, tablets, etc.) or if the
/// active build has no matching equipped slot.
pub fn compare_item_against_build(
    item: &ParsedItem,
    build_title: &str,
    build: &Pob2Build,
) -> Option<BuildUpgradeReport> {
    let candidate_slots = map_item_class_to_slots(&item.item_class)?;
    let item_set = select_active_item_set(build)?;

    let matching_slots: Vec<&BuildItemSlot> = candidate_slots
        .iter()
        .filter_map(|target| {
            item_set
                .slots
                .iter()
                .find(|s| s.slot.trim().eq_ignore_ascii_case(target))
        })
        .collect();

    if matching_slots.is_empty() {
        return None;
    }

    let candidate_stats = extract_stats(item, Some(&item.raw_text));
    let is_weapon = is_weapon_class(&item.item_class);

    let mut requirement_warnings = Vec::new();
    if let Some(req_level) = item.requirements.level {
        if build.summary.level > 0 && req_level > build.summary.level {
            requirement_warnings.push(format!(
                "Requires Level {} (build is Level {})",
                req_level, build.summary.level
            ));
        }
    }

    let mut comparisons = Vec::with_capacity(matching_slots.len());
    for slot in matching_slots {
        let equipped = parse_equipped_slot(slot, &item.item_class);
        let equipped_stats = extract_stats(&equipped, Some(&slot.raw_text));

        let mut deltas = Vec::new();
        push_delta(&mut deltas, "Total DPS", equipped_stats.total_dps, candidate_stats.total_dps, "");
        push_delta(&mut deltas, "Armour", equipped_stats.armour, candidate_stats.armour, "");
        push_delta(&mut deltas, "Evasion", equipped_stats.evasion, candidate_stats.evasion, "");
        push_delta(&mut deltas, "Energy Shield", equipped_stats.energy_shield, candidate_stats.energy_shield, "");
        push_delta(&mut deltas, "Spirit", equipped_stats.spirit, candidate_stats.spirit, "");
        push_delta(&mut deltas, "Life", equipped_stats.life, candidate_stats.life, "");
        push_delta(&mut deltas, "Mana", equipped_stats.mana, candidate_stats.mana, "");
        push_delta(&mut deltas, "Movement Speed", equipped_stats.movement_speed, candidate_stats.movement_speed, "%");
        push_delta(&mut deltas, "Fire Res", equipped_stats.fire_res, candidate_stats.fire_res, "%");
        push_delta(&mut deltas, "Cold Res", equipped_stats.cold_res, candidate_stats.cold_res, "%");
        push_delta(&mut deltas, "Lightning Res", equipped_stats.lightning_res, candidate_stats.lightning_res, "%");
        push_delta(&mut deltas, "Chaos Res", equipped_stats.chaos_res, candidate_stats.chaos_res, "%");
        push_delta(&mut deltas, "Strength", equipped_stats.strength, candidate_stats.strength, "");
        push_delta(&mut deltas, "Dexterity", equipped_stats.dexterity, candidate_stats.dexterity, "");
        push_delta(&mut deltas, "Intelligence", equipped_stats.intelligence, candidate_stats.intelligence, "");

        let mut warnings = Vec::new();
        check_res_drop_warning(
            &mut warnings,
            "Fire Res",
            build.summary.fire_res,
            equipped_stats.fire_res,
            candidate_stats.fire_res,
        );
        check_res_drop_warning(
            &mut warnings,
            "Cold Res",
            build.summary.cold_res,
            equipped_stats.cold_res,
            candidate_stats.cold_res,
        );
        check_res_drop_warning(
            &mut warnings,
            "Lightning Res",
            build.summary.lightning_res,
            equipped_stats.lightning_res,
            candidate_stats.lightning_res,
        );
        check_res_drop_warning(
            &mut warnings,
            "Chaos Res",
            build.summary.chaos_res,
            equipped_stats.chaos_res,
            candidate_stats.chaos_res,
        );

        let verdict = compute_verdict(&deltas, is_weapon);
        comparisons.push(SlotComparison {
            slot_name: slot.slot.clone(),
            equipped_name: if slot.name.trim().is_empty() {
                slot.base_type.clone()
            } else {
                slot.name.clone()
            },
            equipped_base: slot.base_type.clone(),
            equipped_rarity: slot.rarity.clone(),
            verdict,
            deltas,
            warnings,
        });
    }

    let build_class = if !build.summary.ascend_class_name.trim().is_empty() {
        build.summary.ascend_class_name.clone()
    } else {
        build.summary.class_name.clone()
    };

    Some(BuildUpgradeReport {
        build_title: build_title.to_string(),
        build_class,
        comparisons,
        requirement_warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build_guide::models::BuildSummary;

    fn sample_build(slots: Vec<BuildItemSlot>, summary: BuildSummary) -> Pob2Build {
        Pob2Build {
            summary,
            skill_sets: Vec::new(),
            active_skill_set_id: None,
            tree_specs: Vec::new(),
            active_tree_spec: 0,
            item_sets: vec![BuildItemSet {
                id: "1".to_string(),
                title: "Default".to_string(),
                slots,
            }],
            active_item_set_id: Some("1".to_string()),
            notes: String::new(),
            source_format: "xml".to_string(),
            source_name: None,
        }
    }

    #[test]
    fn detects_weapon_dps_upgrade() {
        let old_bow_raw = "\
Rarity: Rare
Old Fang
Dualstring Bow
Physical Damage: 50-100
Attacks per Second: 1.2
Implicits: 0
+20 to Dexterity";

        let new_bow_raw = "\
Item Class: Bows
Rarity: Rare
Storm Song
Dualstring Bow
--------
Physical Damage: 120-240
Attacks per Second: 1.5
--------
Requirements:
Level: 65
--------
Item Level: 78
--------
+30 to Dexterity";

        let build = sample_build(
            vec![BuildItemSlot {
                slot: "Weapon 1".to_string(),
                item_id: "1".to_string(),
                name: "Old Fang".to_string(),
                base_type: "Dualstring Bow".to_string(),
                rarity: "Rare".to_string(),
                key_mods: vec!["+20 to Dexterity".to_string()],
                raw_text: old_bow_raw.to_string(),
            }],
            BuildSummary {
                class_name: "Ranger".to_string(),
                ascend_class_name: "Deadeye".to_string(),
                level: 70,
                ..Default::default()
            },
        );

        let candidate = parse_poe2_item(new_bow_raw).expect("parse candidate bow");
        let report = compare_item_against_build(&candidate, "Deadeye LA", &build)
            .expect("should return report");

        assert_eq!(report.comparisons.len(), 1);
        let cmp = &report.comparisons[0];
        assert_eq!(cmp.slot_name, "Weapon 1");
        assert_eq!(cmp.verdict, "upgrade");
        let dps = cmp.deltas.iter().find(|d| d.label == "Total DPS").expect("dps delta");
        assert!(dps.is_positive);
        assert!(dps.delta > 150.0);
        assert!(report.requirement_warnings.is_empty());
    }

    #[test]
    fn warns_when_ring_swap_drops_resistance_below_cap() {
        let old_ring_raw = "\
Rarity: Rare
Ruby Band
Ruby Ring
Implicits: 0
+42% to Fire Resistance
+65 to maximum Life";

        let new_ring_raw = "\
Item Class: Rings
Rarity: Rare
Hollow Signet
Iron Ring
--------
Requirements:
Level: 80
--------
Item Level: 82
--------
+10% to Fire Resistance
+50 to maximum Life";

        let build = sample_build(
            vec![BuildItemSlot {
                slot: "Ring 1".to_string(),
                item_id: "2".to_string(),
                name: "Ruby Band".to_string(),
                base_type: "Ruby Ring".to_string(),
                rarity: "Rare".to_string(),
                key_mods: vec!["+42% to Fire Resistance".to_string()],
                raw_text: old_ring_raw.to_string(),
            }],
            BuildSummary {
                class_name: "Witch".to_string(),
                ascend_class_name: "Infernalist".to_string(),
                level: 72,
                fire_res: Some(80.0),
                ..Default::default()
            },
        );

        let candidate = parse_poe2_item(new_ring_raw).expect("parse candidate ring");
        let report = compare_item_against_build(&candidate, "Infernalist", &build)
            .expect("should return report");

        assert_eq!(report.comparisons.len(), 1);
        let cmp = &report.comparisons[0];
        assert_eq!(cmp.verdict, "downgrade");
        assert!(cmp.warnings.iter().any(|w| w.contains("Fire Res drops below cap")));
        assert!(report
            .requirement_warnings
            .iter()
            .any(|w| w.contains("Requires Level 80")));
    }

    #[test]
    fn returns_none_for_non_gear_item() {
        let waystone_raw = "\
Item Class: Waystones
Rarity: Rare
Shattered Path
Waystone (Tier 15)
--------
Item Level: 80
--------
Monsters deal 25% of Damage as Extra Chaos";

        let build = sample_build(Vec::new(), BuildSummary::default());
        let item = parse_poe2_item(waystone_raw).expect("parse waystone");
        assert!(compare_item_against_build(&item, "Any Build", &build).is_none());
    }
}
