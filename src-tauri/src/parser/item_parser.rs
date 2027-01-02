use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::OnceLock;

use chrono::Utc;
use regex::Regex;

use super::models::{
    DamageRange, DefenceStats, ItemFlags, ItemRarity, ItemRequirements, ModifierKind, ParsedItem,
    ParsedModifier, WeaponStats,
};

fn re_adv_header() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"^\{\s*(?:(?:Master\s+Crafted|Desecrated|Fractured|Corrupted|Soul\s+Core)\s+)?(Prefix|Suffix|Implicit|Enchant|Rune|Unique|Corrupted|Desecrated|Fractured|Crafted|Soul\s+Core)?\s*(?:Modifier)?\s*(?:"([^"]*)")?\s*(?:\(Tier:\s*(\d+)\))?\s*(?:[—–-]\s*([^}]*))?\s*\}$"#,
        )
        .expect("valid adv header regex")
    })
}

fn re_glossary_pipe() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\[([^\]|]+)\|([^\]]+)\]").expect("valid glossary pipe regex")
    })
}

fn re_glossary_plain() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\[([^\]]+)\]").expect("valid glossary plain regex"))
}

fn re_number_with_opt_range() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"([+-]?\d+(?:\.\d+)?)(?:\(([+-]?\d+(?:\.\d+)?)-([+-]?\d+(?:\.\d+)?)\))?")
            .expect("valid number with optional range regex")
    })
}

fn re_damage_pair() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(\d+(?:\.\d+)?)-(\d+(?:\.\d+)?)(?:\s*\((fire|cold|lightning|chaos|augmented)\))?")
            .expect("valid damage pair regex")
    })
}

fn re_first_uint() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(\d+)").expect("valid uint regex"))
}

fn re_first_float() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(\d+(?:\.\d+)?)").expect("valid float regex"))
}

/// Infers a PoE 2 `Item Class` from its `base_type` when clipboard text omits `Item Class:`.
pub fn infer_item_class_from_base_type(base_type: &str) -> Option<&'static str> {
    let b = base_type.trim().to_ascii_lowercase();
    if b.is_empty() {
        return None;
    }
    if b.contains("precursor tablet") {
        Some("Tablets")
    } else if b.contains("waystone") {
        Some("Waystones")
    } else if b.contains("inscribed ultimatum") {
        Some("Inscribed Ultimatum")
    } else if b.contains("djinn barya") {
        Some("Trial Coins")
    } else if b.contains("breachstone")
        || b.contains("simulacrum")
        || b.contains("crisis fragment")
        || b == "cowardly fate"
        || b == "deadly fate"
        || b == "victorious fate"
        || b.contains("audience with the king")
    {
        Some("Pinnacle Keys")
    } else if b.starts_with("distilled ") {
        Some("Delirium Distilled")
    } else if b.contains("soul core") {
        Some("Soul Cores")
    } else if b.ends_with(" rune") || b.contains(" rune ") || b.starts_with("lesser ") && b.contains("rune") || b.starts_with("greater ") && b.contains("rune") {
        Some("Runes")
    } else if b.starts_with("omen of ") || b == "omen" {
        Some("Omens")
    } else if b.contains("essence of ") || b.ends_with(" essence") {
        Some("Essences")
    } else if b.starts_with("uncut ") && b.contains("gem") {
        Some("Uncut Gems")
    } else if b.contains("logbook") {
        Some("Expedition Logbooks")
    } else if b.contains("relic") {
        Some("Relics")
    } else if b.ends_with(" charm") || b == "charm" {
        Some("Charms")
    } else if b.ends_with(" flask") || b == "flask" {
        Some("Flasks")
    } else if b.ends_with(" catalyst") {
        Some("Catalysts")
    } else if b == "belt" || b.ends_with(" belt") || b.ends_with(" sash") {
        Some("Belts")
    } else if b == "focus" || b.ends_with(" focus") {
        Some("Foci")
    } else if b.ends_with(" ring") || b.ends_with(" hoop") {
        Some("Rings")
    } else if b.ends_with(" amulet") || b.ends_with(" talisman") {
        Some("Amulets")
    } else if b.ends_with(" quiver") {
        Some("Quivers")
    } else if b.ends_with(" buckler") {
        Some("Bucklers")
    } else if b.ends_with(" shield") || b.ends_with(" targe") || b.ends_with(" crest") {
        Some("Shields")
    } else if b.ends_with(" quarterstaff") {
        Some("Quarterstaves")
    } else if b.ends_with(" crossbow") {
        Some("Crossbows")
    } else if b.ends_with(" bow") {
        Some("Bows")
    } else if b.ends_with(" wand") {
        Some("Wands")
    } else if b.ends_with(" sceptre") {
        Some("Sceptres")
    } else if b.ends_with(" staff") {
        Some("Staves")
    } else if b.ends_with(" spear") {
        Some("Spears")
    } else if b.ends_with(" flail") {
        Some("Flails")
    } else if b.ends_with(" claw") {
        Some("Claws")
    } else if b.ends_with(" dagger") {
        Some("Daggers")
    } else if b.ends_with(" mace")
        || b.ends_with(" hammer")
        || b.ends_with(" maul")
        || b.ends_with(" club")
    {
        Some("One Hand Maces")
    } else if b.ends_with(" sword") || b.ends_with(" blade") {
        Some("One Hand Swords")
    } else if b.ends_with(" axe") || b.ends_with(" cleaver") || b.ends_with(" hatchet") {
        Some("One Hand Axes")
    } else if b == "trap" || b.ends_with(" trap") {
        Some("Traps")
    } else if b.contains(" jewel") || b == "jewel" {
        Some("Jewels")
    } else if b.ends_with(" greaves")
        || b.ends_with(" boots")
        || b.ends_with(" shoes")
        || b.ends_with(" slippers")
        || b.ends_with(" sandals")
        || b.ends_with(" sabatons")
        || b.ends_with(" leggings")
    {
        Some("Boots")
    } else if b.ends_with(" gauntlets")
        || b.ends_with(" gloves")
        || b.ends_with(" mitts")
        || b.ends_with(" wraps")
        || b.ends_with(" bracers")
        || b.ends_with(" cuffs")
    {
        Some("Gloves")
    } else if b.ends_with(" helmet")
        || b.ends_with(" greathelm")
        || b.ends_with(" tiara")
        || b.ends_with(" circlet")
        || b.ends_with(" crown")
        || b.ends_with(" hood")
        || b.ends_with(" mask")
        || b.ends_with(" cap")
        || b.ends_with(" visage")
        || b.ends_with(" bascinet")
        || b.ends_with(" helm")
    {
        Some("Helmets")
    } else if b.ends_with(" robe")
        || b.ends_with(" plate")
        || b.ends_with(" mail")
        || b.ends_with(" garb")
        || b.ends_with(" tunic")
        || b.ends_with(" vest")
        || b.ends_with(" brigandine")
        || b.ends_with(" jacket")
        || b.ends_with(" armour")
        || b.ends_with(" cuirass")
        || b.ends_with(" raiment")
        || b.ends_with(" mantle")
        || b.ends_with(" coat")
    {
        Some("Body Armours")
    } else {
        None
    }
}

/// Fast passive check to decide if clipboard text looks like a PoE 2 item.
/// Any non-PoE 2 clipboard content (passwords, links, prose) is immediately ignored.
pub fn is_poe2_item_text(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.len() < 20 || trimmed.len() > 16_000 {
        return false;
    }
    let has_header = trimmed.starts_with("Item Class:") || trimmed.starts_with("Rarity:");
    has_header && trimmed.contains("--------")
}

/// Normalize a modifier line by stripping advanced roll ranges like `39(30-39)` -> `39`
/// and replacing numbers with `#` to match Trade2 stat templates.
pub fn normalize_mod_text(raw_line: &str) -> (String, String, Vec<f64>, Option<f64>, Option<f64>) {
    let mut s = raw_line.trim();
    loop {
        let before = s;
        for suffix in [
            "(implicit)",
            "(enchant)",
            "(rune)",
            "(fractured)",
            "(crafted)",
            "(desecrated)",
            "(unscalable)",
            "(augmented)",
            "— Unscalable Value",
            "— unscalable value",
            "- Unscalable Value",
            "- unscalable value",
            "– Unscalable Value",
            "– unscalable value",
        ] {
            if let Some(stripped) = s.strip_suffix(suffix) {
                s = stripped.trim_end();
            }
        }
        if s == before {
            break;
        }
    }
    // Strip PoE 2 inline glossary brackets BEFORE number extraction:
    // `[Keyword|Display Text]` -> `Display Text`, then `[Keyword]` -> `Keyword`.
    let degoss_1 = re_glossary_pipe().replace_all(s, "$2");
    let cleaned = re_glossary_plain().replace_all(&degoss_1, "$1").trim().to_string();

    struct ParsedToken {
        val: f64,
        range: Option<(f64, f64)>,
    }

    let mut tokens: Vec<ParsedToken> = Vec::new();
    let mut values = Vec::new();
    let mut display_text = String::with_capacity(cleaned.len());
    let mut normalized = String::with_capacity(cleaned.len());
    let mut last_end = 0usize;
    let cleaned_bytes = cleaned.as_bytes();

    for caps in re_number_with_opt_range().captures_iter(&cleaned) {
        let Some(full) = caps.get(0) else {
            continue;
        };
        let prefix = &cleaned[last_end..full.start()];
        display_text.push_str(prefix);
        normalized.push_str(prefix);

        let mut num_str = caps.get(1).map(|m| m.as_str()).unwrap_or("0");
        // In hyphenated ranges like `15-25`, the regex matches `-25` as the second number.
        // If immediately preceded by a digit or `)`, treat `-` as a literal separator.
        if num_str.starts_with('-')
            && full.start() > 0
            && (cleaned_bytes[full.start() - 1].is_ascii_digit()
                || cleaned_bytes[full.start() - 1] == b')')
        {
            display_text.push('-');
            normalized.push('-');
            num_str = &num_str[1..];
        }

        let val = num_str.parse::<f64>().unwrap_or(0.0);
        let range = match (caps.get(2), caps.get(3)) {
            (Some(lo), Some(hi)) => lo
                .as_str()
                .parse::<f64>()
                .ok()
                .zip(hi.as_str().parse::<f64>().ok()),
            _ => None,
        };

        tokens.push(ParsedToken { val, range });
        values.push(val);
        display_text.push_str(num_str);
        if num_str.starts_with('+') {
            normalized.push_str("+#");
        } else if num_str.starts_with('-') {
            normalized.push_str("-#");
        } else {
            normalized.push('#');
        }
        last_end = full.end();
    }

    let suffix = &cleaned[last_end..];
    display_text.push_str(suffix);
    normalized.push_str(suffix);

    let (roll_min, roll_max) = if tokens.len() == 2
        && is_dual_range_mod(&normalized)
        && tokens.iter().any(|t| t.range.is_some())
    {
        let (lo0, hi0) = tokens[0].range.unwrap_or((tokens[0].val, tokens[0].val));
        let (lo1, hi1) = tokens[1].range.unwrap_or((tokens[1].val, tokens[1].val));
        let avg_min = ((lo0 + lo1) / 2.0 * 10.0).round() / 10.0;
        let avg_max = ((hi0 + hi1) / 2.0 * 10.0).round() / 10.0;
        (Some(avg_min), Some(avg_max))
    } else if let Some((lo, hi)) = tokens.first().and_then(|t| t.range) {
        (Some(lo), Some(hi))
    } else {
        (None, None)
    };

    (display_text, normalized, values, roll_min, roll_max)
}

fn is_dual_range_mod(normalized: &str) -> bool {
    let lower = normalized.to_ascii_lowercase();
    lower.contains("# to #") && (lower.contains("damage") || lower.starts_with("adds "))
}

fn compute_primary_value(normalized: &str, values: &[f64]) -> Option<f64> {
    if values.len() == 2 && is_dual_range_mod(normalized) {
        let avg = (values[0] + values[1]) / 2.0;
        Some((avg * 10.0).round() / 10.0)
    } else {
        values.first().copied()
    }
}

pub(crate) fn compute_roll_metrics(
    primary_value: Option<f64>,
    roll_min: Option<f64>,
    roll_max: Option<f64>,
) -> (Option<f64>, bool) {
    let (Some(val), Some(rmin), Some(rmax)) = (primary_value, roll_min, roll_max) else {
        return (None, false);
    };
    let span = rmax - rmin;
    if span > 1e-6 {
        // Normal ascending range (rmin < rmax): higher is better.
        // Only values strictly above rmax are Vaal over-rolls; values below rmin are under-rolls (bricks).
        let pct = (val - rmin) / span;
        let is_over = val > rmax + 1e-6;
        (Some((pct * 1000.0).round() / 1000.0), is_over)
    } else if span < -1e-6 {
        // Inverted descending range (rmin > rmax, e.g. `69(75-60)% reduced Ignite Duration`):
        // PoE 2 displays worst-best, so values strictly below rmax are Vaal over-rolls,
        // while values inside [rmax, rmin] are normal rolls and values above rmin are under-rolls.
        let pct = (val - rmin) / span;
        let is_over = val < rmax - 1e-6;
        (Some((pct * 1000.0).round() / 1000.0), is_over)
    } else {
        let is_over = val > rmax + 1e-6;
        let pct = if is_over && rmax.abs() > 1e-6 {
            Some((val / rmax * 1000.0).round() / 1000.0)
        } else {
            Some(1.0)
        };
        (pct, is_over)
    }
}

fn hash_text(text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn parse_rarity(val: &str) -> ItemRarity {
    match val.trim().to_ascii_lowercase().as_str() {
        "normal" => ItemRarity::Normal,
        "magic" => ItemRarity::Magic,
        "rare" => ItemRarity::Rare,
        "unique" => ItemRarity::Unique,
        "currency" => ItemRarity::Currency,
        "gem" => ItemRarity::Gem,
        "quest" => ItemRarity::Quest,
        _ => ItemRarity::Unknown,
    }
}

fn re_waystone_tier_in_name() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)waystone\s*\(\s*tier\s*(\d+)\s*\)").expect("valid waystone tier regex")
    })
}

/// Extracts the numeric Waystone tier from a base type or header string like `"Waystone (Tier 15)"`.
pub fn extract_waystone_tier_from_text(text: &str) -> Option<u32> {
    re_waystone_tier_in_name()
        .captures(text)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<u32>().ok())
}

fn contains_on_word_boundaries(haystack_lower: &str, needle_lower: &str) -> bool {
    let bytes = haystack_lower.as_bytes();
    let mut start = 0usize;
    while let Some(rel) = haystack_lower[start..].find(needle_lower) {
        let pos = start + rel;
        let end = pos + needle_lower.len();
        let left_ok = pos == 0 || !bytes[pos - 1].is_ascii_alphanumeric();
        let right_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if left_ok && right_ok {
            return true;
        }
        start = pos + 1;
    }
    false
}

/// Extracts a canonical base type from a single-line Magic/Normal item header
/// (e.g. `"Bountiful Breach Precursor Tablet of Plenty"` -> `"Breach Precursor Tablet"`).
pub fn extract_canonical_magic_base(raw_single_line: &str) -> Option<String> {
    let line = raw_single_line.trim();
    if line.is_empty() {
        return None;
    }
    let lower = line.to_ascii_lowercase();

    // Precursor Tablets (longest-first so specific tablet types win over generic)
    const TABLET_BASES: &[&str] = &[
        "Breach Precursor Tablet",
        "Ritual Precursor Tablet",
        "Delirium Precursor Tablet",
        "Expedition Precursor Tablet",
        "Overseer Precursor Tablet",
        "Precursor Tablet",
    ];
    for &tablet in TABLET_BASES {
        if lower.contains(&tablet.to_ascii_lowercase()) {
            return Some(tablet.to_string());
        }
    }

    // Waystones (normalize to "Waystone (Tier N)")
    if let Some(tier) = extract_waystone_tier_from_text(line) {
        return Some(format!("Waystone (Tier {tier})"));
    }

    // Known Special / Chance Equipment Bases (longest-first, word boundary match)
    const SPECIAL_BASES: &[&str] = &[
        "Wrapped Greathelm",
        "Dualstring Bow",
        "Stellar Amulet",
        "Amethyst Ring",
        "Sapphire Ring",
        "Emerald Ring",
        "Furtive Wraps",
        "Utility Belt",
        "Solar Amulet",
        "Fine Bracers",
        "Breach Ring",
        "Unset Ring",
        "Heavy Belt",
        "Pearl Ring",
        "Gold Ring",
    ];
    for &base in SPECIAL_BASES {
        if contains_on_word_boundaries(&lower, &base.to_ascii_lowercase()) {
            return Some(base.to_string());
        }
    }

    None
}

/// Strips PoE 2 drop-prefix words (`"Exceptional "`, `"Superior "`) from a base type
/// so GGG Trade2 receives the canonical base type (e.g. `"Exceptional Rambler Jacket"` -> `"Rambler Jacket"`).
pub fn strip_base_type_prefixes(raw: &str) -> &str {
    let mut s = raw.trim();
    loop {
        if let Some(rest) = s.strip_prefix("Exceptional ") {
            s = rest.trim_start();
        } else if let Some(rest) = s.strip_prefix("Superior ") {
            s = rest.trim_start();
        } else {
            break;
        }
    }
    s
}

/// Strips exact Prefix / Suffix modifier names (from `Ctrl+Alt+C` advanced headers)
/// from a single-line Magic item name to recover the exact Trade2 base type.
/// Example: `"Humming Masterwork Trap of Pyrotechnics"` with prefix `"Humming"`
/// and suffix `"of Pyrotechnics"` -> `"Masterwork Trap"`.
fn strip_magic_affix_names(raw_name: &str, modifiers: &[ParsedModifier]) -> Option<String> {
    let mut current = raw_name.trim();
    if current.is_empty() {
        return None;
    }
    let original = current;

    for m in modifiers {
        let Some(ref raw_affix) = m.mod_name else {
            continue;
        };
        let affix = raw_affix.trim();
        if affix.is_empty() || affix.len() >= current.len() {
            continue;
        }
        match m.kind {
            ModifierKind::Prefix => {
                if current.is_char_boundary(affix.len())
                    && current[..affix.len()].eq_ignore_ascii_case(affix)
                    && current[affix.len()..]
                        .chars()
                        .next()
                        .map(|c| c.is_ascii_whitespace())
                        .unwrap_or(false)
                {
                    let rest = current[affix.len()..].trim_start();
                    if !rest.is_empty() {
                        current = rest;
                    }
                }
            }
            ModifierKind::Suffix => {
                let start = current.len() - affix.len();
                if current.is_char_boundary(start)
                    && current[start..].eq_ignore_ascii_case(affix)
                    && current[..start]
                        .chars()
                        .next_back()
                        .map(|c| c.is_ascii_whitespace())
                        .unwrap_or(false)
                {
                    let rest = current[..start].trim_end();
                    if !rest.is_empty() {
                        current = rest;
                    }
                }
            }
            _ => {}
        }
    }

    if current != original && !current.is_empty() {
        Some(current.to_string())
    } else {
        None
    }
}

fn is_non_mod_section(section: &str) -> bool {
    let first = section.lines().next().unwrap_or("").trim();
    if first.is_empty() {
        return true;
    }
    let lower = first.to_ascii_lowercase();
    first.starts_with("You cannot use this item")
        || first.starts_with("Place into an allocated")
        || first.starts_with("Right click")
        || first.starts_with("Can only be")
        || first.starts_with("Note:")
        || first.starts_with("Shift click")
        || first.starts_with("Travel to this Map")
        || first.starts_with("Corrupted")
        || first.starts_with("Unidentified")
        || first.starts_with("Mirrored")
        || first.starts_with("Sanitised")
        || first.starts_with("Sanctified")
        || first.starts_with("Split")
        || lower.contains("can be used in a map device")
        || lower.contains("can be used in a personal map device")
        || lower.contains("place into an empty")
        || lower.contains("completed tower")
        || lower.starts_with("right click to")
        || lower.starts_with("travel to this")
}

fn is_flavor_text_section(section: &str, rarity: &ItemRarity) -> bool {
    if *rarity != ItemRarity::Unique {
        return false;
    }
    let lines: Vec<&str> = section.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    !lines.is_empty()
        && lines.iter().all(|l| {
            !l.starts_with('{')
                && !l.contains('+')
                && !l.contains('%')
                && !l.contains("(enchant)")
                && !l.contains("(implicit)")
                && !l.contains("(rune)")
                && !l.contains("(fractured)")
                && !l.contains("(crafted)")
                && !l.contains("(desecrated)")
                && !re_first_uint().is_match(l)
        })
}

fn max_affix_slots(item_class: &str, rarity: &ItemRarity) -> (Option<u8>, Option<u8>) {
    match rarity {
        ItemRarity::Magic => (Some(1), Some(1)),
        ItemRarity::Rare => {
            if item_class.to_ascii_lowercase().contains("jewel") {
                (Some(2), Some(2))
            } else {
                (Some(3), Some(3))
            }
        }
        _ => (None, None),
    }
}

fn parse_damage_line(val: &str, weapon: &mut WeaponStats, label: &str) {
    if label == "Physical Damage" {
        if let Some(cap) = re_damage_pair().captures(val) {
            if let (Some(min), Some(max)) = (
                cap.get(1).and_then(|m| m.as_str().parse::<f64>().ok()),
                cap.get(2).and_then(|m| m.as_str().parse::<f64>().ok()),
            ) {
                weapon.physical_damage = Some(DamageRange { min, max });
            }
        }
    } else if label == "Elemental Damage" {
        for cap in re_damage_pair().captures_iter(val) {
            let min = cap.get(1).and_then(|m| m.as_str().parse::<f64>().ok());
            let max = cap.get(2).and_then(|m| m.as_str().parse::<f64>().ok());
            let elem = cap.get(3).map(|m| m.as_str()).unwrap_or("");
            if let (Some(min), Some(max)) = (min, max) {
                let target = match elem {
                    "fire" => &mut weapon.fire_damage,
                    "cold" => &mut weapon.cold_damage,
                    "lightning" => &mut weapon.lightning_damage,
                    "chaos" => &mut weapon.chaos_damage,
                    // Untagged or `(augmented)` elemental pairs must never be dropped.
                    "" | "augmented" => &mut weapon.extra_elemental_damage,
                    _ => &mut weapon.extra_elemental_damage,
                };
                match target {
                    Some(existing) => {
                        existing.min += min;
                        existing.max += max;
                    }
                    None => *target = Some(DamageRange { min, max }),
                }
            }
        }
    } else if label == "Fire Damage" || label == "Cold Damage" || label == "Lightning Damage" || label == "Chaos Damage" {
        if let Some(cap) = re_damage_pair().captures(val) {
            if let (Some(min), Some(max)) = (
                cap.get(1).and_then(|m| m.as_str().parse::<f64>().ok()),
                cap.get(2).and_then(|m| m.as_str().parse::<f64>().ok()),
            ) {
                let range = Some(DamageRange { min, max });
                match label {
                    "Fire Damage" => weapon.fire_damage = range,
                    "Cold Damage" => weapon.cold_damage = range,
                    "Lightning Damage" => weapon.lightning_damage = range,
                    "Chaos Damage" => weapon.chaos_damage = range,
                    _ => {}
                }
            }
        }
    }
}

fn compute_dps(weapon: &mut WeaponStats) {
    let Some(aps) = weapon.attacks_per_second else {
        return;
    };
    let round1 = |v: f64| (v * 10.0).round() / 10.0;

    let pdps = weapon
        .physical_damage
        .as_ref()
        .map(|d| d.average() * aps)
        .unwrap_or(0.0);
    let edps = [
        weapon.fire_damage.as_ref(),
        weapon.cold_damage.as_ref(),
        weapon.lightning_damage.as_ref(),
        weapon.extra_elemental_damage.as_ref(),
    ]
    .into_iter()
    .flatten()
    .map(|d| d.average() * aps)
    .sum::<f64>();
    let cdps = weapon
        .chaos_damage
        .as_ref()
        .map(|d| d.average() * aps)
        .unwrap_or(0.0);

    if pdps > 0.0 {
        weapon.physical_dps = Some(round1(pdps));
    }
    if edps > 0.0 {
        weapon.elemental_dps = Some(round1(edps));
    }
    if cdps > 0.0 {
        weapon.chaos_dps = Some(round1(cdps));
    }
    let total = pdps + edps + cdps;
    if total > 0.0 {
        weapon.total_dps = Some(round1(total));
    }
}

#[derive(Debug, Default)]
struct PendingAdvHeader {
    kind: Option<ModifierKind>,
    mod_name: Option<String>,
    tier: Option<u32>,
    tags: Vec<String>,
}

/// Parses an English Path of Exile 2 clipboard item text (`Ctrl+C` or `Ctrl+Alt+C`).
pub fn parse_poe2_item(raw_text: &str) -> Option<ParsedItem> {
    let normalized_nl = raw_text.replace("\r\n", "\n").trim().to_string();
    if !is_poe2_item_text(&normalized_nl) {
        return None;
    }

    let sections: Vec<&str> = normalized_nl
        .split("--------")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    if sections.is_empty() {
        return None;
    }

    let mut item_class = String::from("Unknown");
    let mut rarity = ItemRarity::Unknown;
    let mut name = String::new();
    let mut base_type = String::new();

    let header_lines: Vec<&str> = sections[0]
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();

    let mut name_lines = Vec::new();
    for line in header_lines {
        if let Some(val) = line.strip_prefix("Item Class:") {
            item_class = val.trim().to_string();
        } else if let Some(val) = line.strip_prefix("Rarity:") {
            rarity = parse_rarity(val);
        } else {
            name_lines.push(line);
        }
    }

    let single_line_header = name_lines.len() == 1;
    match name_lines.len() {
        0 => {}
        1 => {
            name = name_lines[0].to_string();
            base_type = extract_canonical_magic_base(name_lines[0])
                .unwrap_or_else(|| name_lines[0].to_string());
        }
        _ => {
            name = name_lines[0].to_string();
            base_type = name_lines[1].to_string();
        }
    }

    if item_class == "Unknown" && !base_type.is_empty() {
        if let Some(inferred) = infer_item_class_from_base_type(&base_type) {
            item_class = inferred.to_string();
        }
    }

    let mut item_level = None;
    let mut quality = None;
    let mut waystone_tier = None;
    let mut stack_size = None;
    let mut sockets_count = 0usize;
    let mut weapon = WeaponStats::default();
    let mut defences = DefenceStats::default();
    let mut requirements = ItemRequirements::default();
    let mut flags = ItemFlags::default();
    let mut modifiers = Vec::new();
    let mut has_advanced_mod_info = false;
    let mut adv_prefix_headers: u8 = 0;
    let mut adv_suffix_headers: u8 = 0;

    let mut passed_metadata = false;
    let mut mod_idx = 0usize;

    for section in sections.iter().skip(1) {
        let lines: Vec<&str> = section.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }

        // Flag-only sections
        if lines.len() == 1 {
            match lines[0] {
                "Corrupted" => {
                    flags.corrupted = true;
                    continue;
                }
                "Unidentified" => {
                    flags.unidentified = true;
                    continue;
                }
                "Mirrored" => {
                    flags.mirrored = true;
                    continue;
                }
                "Sanitised" => {
                    flags.sanitised = true;
                    continue;
                }
                "Sanctified" => {
                    flags.sanctified = true;
                    continue;
                }
                "Split" => {
                    flags.split = true;
                    continue;
                }
                _ => {}
            }
        }

        // Metadata / Requirements / Properties sections before modifiers
        if lines[0].starts_with("Requirements:") {
            for line in lines.iter().skip(1) {
                if let Some(v) = line.strip_prefix("Level:") {
                    requirements.level = re_first_uint().find(v).and_then(|m| m.as_str().parse().ok());
                } else if let Some(v) = line.strip_prefix("Str:") {
                    requirements.str = re_first_uint().find(v).and_then(|m| m.as_str().parse().ok());
                } else if let Some(v) = line.strip_prefix("Dex:") {
                    requirements.dex = re_first_uint().find(v).and_then(|m| m.as_str().parse().ok());
                } else if let Some(v) = line.strip_prefix("Int:") {
                    requirements.int = re_first_uint().find(v).and_then(|m| m.as_str().parse().ok());
                }
            }
            continue;
        }

        // PoE 2 single-line requirements format: "Requires: Level 58, 92 Str"
        if let Some(req_body) = lines[0].strip_prefix("Requires:") {
            for part in req_body.split(',') {
                let p = part.trim();
                let lower = p.to_ascii_lowercase();
                if lower.starts_with("level") {
                    requirements.level = re_first_uint().find(p).and_then(|m| m.as_str().parse().ok());
                } else if lower.contains("str") {
                    requirements.str = re_first_uint().find(p).and_then(|m| m.as_str().parse().ok());
                } else if lower.contains("dex") {
                    requirements.dex = re_first_uint().find(p).and_then(|m| m.as_str().parse().ok());
                } else if lower.contains("int") {
                    requirements.int = re_first_uint().find(p).and_then(|m| m.as_str().parse().ok());
                }
            }
            continue;
        }

        if let Some(v) = lines[0].strip_prefix("Sockets:") {
            sockets_count = v.split_whitespace().filter(|t| *t == "S" || *t == "R" || *t == "G" || *t == "B" || *t == "W").count();
            continue;
        }

        if let Some(v) = lines[0].strip_prefix("Item Level:") {
            item_level = re_first_uint().find(v).and_then(|m| m.as_str().parse().ok());
            passed_metadata = true;
            continue;
        }

        if !passed_metadata && !lines[0].starts_with('{') {
            let mut consumed_any_prop = false;
            for line in &lines {
                if let Some((k, v)) = line.split_once(':') {
                    let key = k.trim();
                    let val = v.trim();
                    match key {
                        "Quality" => {
                            quality = re_first_uint().find(val).and_then(|m| m.as_str().parse::<i32>().ok());
                            consumed_any_prop = true;
                        }
                        "Armour" => {
                            defences.armour = re_first_uint().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Evasion Rating" => {
                            defences.evasion = re_first_uint().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Energy Shield" => {
                            defences.energy_shield = re_first_uint().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Ward" => {
                            defences.ward = re_first_uint().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Block chance" => {
                            defences.block_chance = re_first_uint().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Spirit" => {
                            defences.spirit = re_first_uint().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Charm Slots" => {
                            defences.charm_slots = re_first_uint().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Reload Time" | "Weapon Range" | "Area Level" | "Radius"
                        | "Limited to" | "Number of Trials" | "Number of Rounds" | "Level" => {
                            consumed_any_prop = true;
                        }
                        "Physical Damage" | "Elemental Damage" | "Fire Damage" | "Cold Damage"
                        | "Lightning Damage" | "Chaos Damage" => {
                            parse_damage_line(val, &mut weapon, key);
                            consumed_any_prop = true;
                        }
                        "Critical Hit Chance" => {
                            weapon.critical_hit_chance = re_first_float().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Attacks per Second" => {
                            weapon.attacks_per_second = re_first_float().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Waystone Tier" => {
                            waystone_tier = re_first_uint().find(val).and_then(|m| m.as_str().parse().ok());
                            consumed_any_prop = true;
                        }
                        "Stack Size" => {
                            stack_size = Some(val.to_string());
                            consumed_any_prop = true;
                        }
                        _ => {}
                    }
                }
            }
            if consumed_any_prop {
                continue;
            }
        }

        // Skip currency descriptions / helper text / flavor text
        if is_non_mod_section(section) || (passed_metadata && is_flavor_text_section(section, &rarity)) {
            continue;
        }
        if matches!(rarity, ItemRarity::Currency | ItemRarity::Quest | ItemRarity::Gem) {
            continue;
        }

        let is_flask_or_charm = {
            let ic = item_class.to_ascii_lowercase();
            ic.contains("flask") || ic.contains("charm")
        };

        // Parse modifiers (both simple Ctrl+C and advanced Ctrl+Alt+C)
        let mut pending: Option<PendingAdvHeader> = None;
        for line in lines {
            if is_flask_or_charm
                && (line.starts_with("Recovers ")
                    || line.starts_with("Lasts ")
                    || line.starts_with("Consumes ")
                    || line.starts_with("Currently has "))
            {
                continue;
            }

            if let Some(caps) = re_adv_header().captures(line) {
                has_advanced_mod_info = true;
                let kind_word = caps.get(1).map(|m| m.as_str());
                let kind = match kind_word {
                    Some("Prefix") => {
                        adv_prefix_headers = adv_prefix_headers.saturating_add(1);
                        Some(ModifierKind::Prefix)
                    }
                    Some("Suffix") => {
                        adv_suffix_headers = adv_suffix_headers.saturating_add(1);
                        Some(ModifierKind::Suffix)
                    }
                    Some("Implicit") => Some(ModifierKind::Implicit),
                    Some("Enchant") => Some(ModifierKind::Enchant),
                    Some("Rune") | Some("Soul Core") => Some(ModifierKind::Rune),
                    Some("Desecrated") => Some(ModifierKind::Desecrated),
                    Some("Fractured") => Some(ModifierKind::Fractured),
                    Some("Crafted") => Some(ModifierKind::Crafted),
                    _ => Some(ModifierKind::Explicit),
                };
                let mod_name = caps.get(2).map(|m| m.as_str().trim().to_string()).filter(|s| !s.is_empty());
                let tier = caps.get(3).and_then(|m| m.as_str().parse::<u32>().ok());
                let tags = caps
                    .get(4)
                    .map(|m| {
                        m.as_str()
                            .split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("unscalable value"))
                            .map(String::from)
                            .collect()
                    })
                    .unwrap_or_default();
                pending = Some(PendingAdvHeader {
                    kind,
                    mod_name,
                    tier,
                    tags,
                });
                continue;
            }

            // Never allow any `{ ... }` advanced header line to fall through as a modifier.
            if line.starts_with('{') && line.ends_with('}') {
                has_advanced_mod_info = true;
                continue;
            }

            // Detect inline tag overrides using `.contains(...)` so trailing `— Unscalable Value`
            // never breaks classification.
            let is_fractured = line.contains("(fractured)");
            if is_fractured {
                flags.fractured = true;
            }

            let kind = if line.contains("(implicit)") {
                ModifierKind::Implicit
            } else if line.contains("(enchant)") {
                ModifierKind::Enchant
            } else if line.contains("(rune)") {
                ModifierKind::Rune
            } else if line.contains("(crafted)") {
                ModifierKind::Crafted
            } else if line.contains("(desecrated)") {
                ModifierKind::Desecrated
            } else if let Some(ref p) = pending {
                p.kind.clone().unwrap_or(ModifierKind::Explicit)
            } else if is_fractured {
                ModifierKind::Fractured
            } else {
                ModifierKind::Explicit
            };

            let lower_line = line.to_ascii_lowercase();
            let is_unscalable =
                lower_line.contains("(unscalable)") || lower_line.contains("unscalable value");
            let (text, normalized_text, values, roll_min, roll_max) = normalize_mod_text(line);
            if text.is_empty() {
                continue;
            }

            let primary_value = compute_primary_value(&normalized_text, &values);
            let (roll_percentile, is_over_rolled) =
                compute_roll_metrics(primary_value, roll_min, roll_max);
            let (mod_name, tier, mut tags) = if let Some(ref p) = pending {
                (p.mod_name.clone(), p.tier, p.tags.clone())
            } else {
                (None, None, Vec::new())
            };

            // Preserve affix side on `(desecrated)` / `(crafted)` mods when advanced header knows it.
            if matches!(kind, ModifierKind::Desecrated | ModifierKind::Crafted) {
                if let Some(ref p) = pending {
                    let side_tag = match p.kind {
                        Some(ModifierKind::Prefix) => Some("prefix"),
                        Some(ModifierKind::Suffix) => Some("suffix"),
                        _ => None,
                    };
                    if let Some(side) = side_tag {
                        if !tags.iter().any(|t| t.eq_ignore_ascii_case(side)) {
                            tags.push(side.to_string());
                        }
                    }
                }
            }

            mod_idx += 1;
            modifiers.push(ParsedModifier {
                id: format!("mod_{mod_idx}"),
                kind,
                text,
                normalized_text,
                values,
                primary_value,
                roll_min,
                roll_max,
                roll_percentile,
                is_over_rolled,
                is_unscalable,
                tier,
                mod_name,
                tags,
                is_fractured,
                trade_stat_id: None,
                trade_stat_text: None,
            });
        }
    }

    // Strip leading "Exceptional " / "Superior " prefixes from base_type
    // (e.g. "Exceptional Rambler Jacket" -> "Rambler Jacket").
    let cleaned_base = strip_base_type_prefixes(&base_type);
    if cleaned_base != base_type && !cleaned_base.is_empty() {
        base_type = cleaned_base.to_string();
    }

    // For Magic items copied with Ctrl+Alt+C, strip exact Prefix/Suffix mod names from the
    // single-line header so GGG Trade2 receives the real base type (e.g. "Masterwork Trap").
    if rarity == ItemRarity::Magic
        && has_advanced_mod_info
        && single_line_header
        && base_type.eq_ignore_ascii_case(strip_base_type_prefixes(&name))
    {
        if let Some(stripped) = strip_magic_affix_names(&base_type, &modifiers) {
            base_type = stripped;
        }
    }

    // Reconcile over-roll flags once `flags.corrupted` is finalized (Corrupted appears last).
    if !flags.corrupted {
        for m in &mut modifiers {
            m.is_over_rolled = false;
            if let Some(pct) = m.roll_percentile {
                m.roll_percentile = Some(pct.clamp(0.0, 1.0));
            }
        }
    }

    // Fallback: extract Waystone Tier from base_type or name when property line is omitted
    if waystone_tier.is_none() {
        waystone_tier = extract_waystone_tier_from_text(&base_type)
            .or_else(|| extract_waystone_tier_from_text(&name));
    }

    compute_dps(&mut weapon);

    let (max_prefixes, max_suffixes) = max_affix_slots(&item_class, &rarity);
    let (prefix_count, suffix_count, open_prefixes, open_suffixes) = if has_advanced_mod_info {
        (
            Some(adv_prefix_headers),
            Some(adv_suffix_headers),
            max_prefixes.map(|max| max.saturating_sub(adv_prefix_headers)),
            max_suffixes.map(|max| max.saturating_sub(adv_suffix_headers)),
        )
    } else {
        (None, None, None, None)
    };

    Some(ParsedItem {
        id: hash_text(&normalized_nl),
        parsed_at: Utc::now().to_rfc3339(),
        raw_text: normalized_nl,
        item_class,
        rarity,
        name,
        base_type,
        item_level,
        quality,
        waystone_tier,
        stack_size,
        sockets_count,
        weapon,
        defences,
        requirements,
        flags,
        modifiers,
        prefix_count,
        suffix_count,
        max_prefixes,
        max_suffixes,
        open_prefixes,
        open_suffixes,
        has_advanced_mod_info,
        valuation: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_non_poe2_clipboard_text() {
        assert!(!is_poe2_item_text("hello world password123"));
        assert!(!is_poe2_item_text("https://www.pathofexile.com"));
        assert!(parse_poe2_item("just random copied text").is_none());
    }

    #[test]
    fn parses_advanced_rare_quarterstaff_with_dps_and_slots() {
        let sample = r#"Item Class: Quarterstaves
Rarity: Rare
Storm Song
Gothic Quarterstaff
--------
Quality: +20% (augmented)
Physical Damage: 85-142 (augmented)
Elemental Damage: 24-48 (lightning), 12-30 (cold)
Critical Hit Chance: 12.50%
Attacks per Second: 1.50
--------
Requirements:
Level: 65
Dex: 72
Int: 72
--------
Sockets: S S
--------
Item Level: 79
--------
{ Prefix Modifier "Tempered" (Tier: 2) — Damage, Physical }
Adds 22(18-24) to 38(32-44) Physical Damage
{ Prefix Modifier "Shocking" (Tier: 1) — Damage, Elemental, Lightning }
Adds 24(20-26) to 48(42-55) Lightning Damage
{ Suffix Modifier "of Mastery" (Tier: 1) — Attack, Speed }
24(20-25)% increased Attack Speed
{ Suffix Modifier "of the Tempest" (Tier: 3) — Elemental, Lightning, Resistance }
+29(25-32)% to Lightning Resistance
--------
Corrupted"#;

        let item = parse_poe2_item(sample).expect("should parse rare quarterstaff");
        assert_eq!(item.item_class, "Quarterstaves");
        assert_eq!(item.rarity, ItemRarity::Rare);
        assert_eq!(item.name, "Storm Song");
        assert_eq!(item.base_type, "Gothic Quarterstaff");
        assert_eq!(item.item_level, Some(79));
        assert_eq!(item.quality, Some(20));
        assert_eq!(item.sockets_count, 2);
        assert!(item.flags.corrupted);
        assert!(item.has_advanced_mod_info);

        assert_eq!(item.weapon.physical_dps, Some(170.3));
        assert_eq!(item.weapon.elemental_dps, Some(85.5));
        assert_eq!(item.weapon.total_dps, Some(255.8));

        assert_eq!(item.prefix_count, Some(2));
        assert_eq!(item.suffix_count, Some(2));
        assert_eq!(item.open_prefixes, Some(1));
        assert_eq!(item.open_suffixes, Some(1));
        assert_eq!(item.modifiers[0].tier, Some(2));
        assert_eq!(item.modifiers[0].mod_name.as_deref(), Some("Tempered"));
        assert_eq!(item.modifiers[3].normalized_text, "+#% to Lightning Resistance");
        assert_eq!(item.modifiers[3].primary_value, Some(29.0));
        assert_eq!(item.modifiers[3].roll_min, Some(25.0));
        assert_eq!(item.modifiers[3].roll_max, Some(32.0));
    }

    #[test]
    fn parses_simple_ctrl_c_gloves() {
        let sample = r#"Item Class: Gloves
Rarity: Rare
Dragon Vise
Moulded Mitts
--------
Quality: +6% (augmented)
Armour: 148 (augmented)
--------
Requirements:
Level: 33
Str: 53
--------
Item Level: 44
--------
+32 to maximum Life
+29% to Lightning Resistance
+14% to Cold Resistance"#;

        let item = parse_poe2_item(sample).expect("should parse simple gloves");
        assert!(!item.has_advanced_mod_info);
        assert_eq!(item.defences.armour, Some(148));
        assert_eq!(item.modifiers.len(), 3);
        assert_eq!(item.open_prefixes, None);
        assert_eq!(item.modifiers[0].normalized_text, "+# to maximum Life");
        assert_eq!(item.modifiers[0].primary_value, Some(32.0));
    }

    #[test]
    fn skips_single_line_requires_and_counts_hybrid_prefix_as_one_slot() {
        let sample = r#"Item Class: Body Armours
Rarity: Rare
Iron Shell
Expert Plate
--------
Armour: 1312 (augmented)
--------
Requires: Level 58, 92 Str
--------
Item Level: 75
--------
{ Prefix Modifier "Fortified" (Tier: 2) — Defences, Armour }
95(80-100)% increased Armour
{ Prefix Modifier "Reinforced" (Tier: 6) — Defences, Armour }
+6(4-8) to Armour
10(8-12)% increased Armour
{ Prefix Modifier "Lacquered" (Tier: 6) — Defences, Armour }
+152(130-160) to Armour
{ Suffix Modifier "of the Storm" (Tier: 5) — Elemental, Lightning, Resistance }
+21(18-24)% to Lightning Resistance"#;

        let item = parse_poe2_item(sample).expect("should parse rare plate");
        assert_eq!(item.requirements.level, Some(58));
        assert_eq!(item.requirements.str, Some(92));
        // "Requires: Level 58, 92 Str" must NOT appear as a modifier
        assert!(!item.modifiers.iter().any(|m| m.text.starts_with("Requires:")));
        // 3 prefix headers (4 lines because 1 is hybrid) -> 3/3 (0 open), never 4/3!
        assert_eq!(item.prefix_count, Some(3));
        assert_eq!(item.open_prefixes, Some(0));
        assert_eq!(item.suffix_count, Some(1));
        assert_eq!(item.open_suffixes, Some(2));
    }

    #[test]
    fn parses_unique_ring_and_skips_flavor_text() {
        let sample = r#"Item Class: Rings
Rarity: Unique
Thief's Torment
Emerald Ring
--------
Requirements:
Level: 30
--------
Item Level: 68
--------
+24% to Accuracy Rating (implicit)
--------
+18% to all Elemental Resistances
+35% increased Rarity of Items found
--------
The greedy hand always finds the sharpest blade."#;

        let item = parse_poe2_item(sample).expect("should parse unique ring");
        assert_eq!(item.rarity, ItemRarity::Unique);
        assert_eq!(item.modifiers.len(), 3);
        assert_eq!(item.modifiers[0].kind, ModifierKind::Implicit);
    }

    #[test]
    fn parses_waystone_tier() {
        let sample = r#"Item Class: Waystones
Rarity: Rare
Dread Path
Waystone (Tier 15)
--------
Waystone Tier: 15
--------
Item Level: 81
--------
+45% increased Waystone Drop Chance
Monsters deal 24% of Damage as extra Cold"#;

        let item = parse_poe2_item(sample).expect("should parse waystone");
        assert_eq!(item.waystone_tier, Some(15));
        assert_eq!(item.item_level, Some(81));
    }

    #[test]
    fn infers_item_class_when_header_omits_it() {
        let belt_raw = r#"Rarity: Rare
Spirit Bind
Long Belt
--------
Item Level: 78
--------
Has 1 Charm Slot (implicit)
--------
{ Prefix Modifier "Vigorous" (Tier: 1) }
25.5 Life Regeneration per second"#;
        let belt = parse_poe2_item(belt_raw).expect("should parse belt without Item Class");
        assert_eq!(belt.item_class, "Belts");

        let focus_raw = r#"Rarity: Rare
Mind Ward
Leyline Focus
--------
Energy Shield: 120
--------
Item Level: 78
--------
+45 to maximum Energy Shield"#;
        let focus = parse_poe2_item(focus_raw).expect("should parse focus without Item Class");
        assert_eq!(focus.item_class, "Foci");
    }

    #[test]
    fn handles_partial_dual_range_damage_mods_without_false_over_roll() {
        let sample = r#"Item Class: Sceptres
Rarity: Rare
Spirit Rod
Rattling Sceptre
--------
Item Level: 78
--------
{ Prefix Modifier "Commander's" (Tier: 3) — Damage, Attack, Physical }
Allies in your Presence deal 4(2-4) to 8 added Attack Physical Damage
{ Prefix Modifier "Flaming" (Tier: 2) — Damage, Attack, Elemental, Fire }
Allies in your Presence deal 26(25-29) to 42 added Attack Fire Damage"#;

        let item = parse_poe2_item(sample).expect("should parse uncorrupted sceptre");
        assert!(!item.flags.corrupted);

        let phys = &item.modifiers[0];
        assert_eq!(phys.primary_value, Some(6.0));
        assert_eq!(phys.roll_min, Some(5.0));
        assert_eq!(phys.roll_max, Some(6.0));
        assert_eq!(phys.roll_percentile, Some(1.0));
        assert!(!phys.is_over_rolled);

        let fire = &item.modifiers[1];
        assert_eq!(fire.primary_value, Some(34.0));
        assert_eq!(fire.roll_min, Some(33.5));
        assert_eq!(fire.roll_max, Some(35.5));
        assert_eq!(fire.roll_percentile, Some(0.25));
        assert!(!fire.is_over_rolled);
    }

    #[test]
    fn keeps_over_roll_true_when_corrupted_appears_at_bottom() {
        let sample = r#"Item Class: Bows
Rarity: Unique
Widowhail
Crude Bow
--------
Item Level: 70
--------
{ Unique Modifier }
285(150-250)% increased Bonuses gained from Equipped Quiver
--------
Corrupted"#;

        let item = parse_poe2_item(sample).expect("should parse corrupted Widowhail");
        assert!(item.flags.corrupted);
        let m = &item.modifiers[0];
        assert_eq!(m.primary_value, Some(285.0));
        assert_eq!(m.roll_min, Some(150.0));
        assert_eq!(m.roll_max, Some(250.0));
        assert!(m.is_over_rolled);
    }

    #[test]
    fn handles_inverted_ranges_and_under_rolls_without_false_over_roll() {
        // Blackflame with `69(75-60)% reduced Ignite Duration on Enemies` is inside [60, 75] -> NOT over-rolled.
        let sample_normal = r#"Item Class: Rings
Rarity: Unique
Blackflame
Amethyst Ring
--------
Item Level: 61
--------
{ Unique Modifier }
69(75-60)% reduced Ignite Duration on Enemies
--------
Corrupted"#;

        let item_normal = parse_poe2_item(sample_normal).expect("should parse corrupted Blackflame");
        let m_normal = &item_normal.modifiers[0];
        assert_eq!(m_normal.primary_value, Some(69.0));
        assert_eq!(m_normal.roll_min, Some(75.0));
        assert_eq!(m_normal.roll_max, Some(60.0));
        assert_eq!(m_normal.roll_percentile, Some(0.4));
        assert!(!m_normal.is_over_rolled);

        // Inverted range Vaal over-roll: 52 < best normal 60 -> IS over-rolled.
        let sample_over = sample_normal.replace("69(75-60)%", "52(75-60)%");
        let item_over = parse_poe2_item(&sample_over).expect("should parse over-rolled Blackflame");
        assert!(item_over.modifiers[0].is_over_rolled);

        // Inverted range Vaal under-roll (brick): 82 > worst normal 75 -> NOT over-rolled.
        let sample_under_inv = sample_normal.replace("69(75-60)%", "82(75-60)%");
        let item_under_inv =
            parse_poe2_item(&sample_under_inv).expect("should parse under-rolled Blackflame");
        assert!(!item_under_inv.modifiers[0].is_over_rolled);

        // Ascending range Vaal under-roll (brick): 120 < min 150 -> NOT over-rolled.
        let sample_under_asc = r#"Item Class: Bows
Rarity: Unique
Widowhail
Crude Bow
--------
Item Level: 70
--------
{ Unique Modifier }
120(150-250)% increased Bonuses gained from Equipped Quiver
--------
Corrupted"#;
        let item_under_asc =
            parse_poe2_item(sample_under_asc).expect("should parse under-rolled Widowhail");
        assert!(!item_under_asc.modifiers[0].is_over_rolled);
    }

    #[test]
    fn strips_poe2_em_dash_unscalable_value_suffix() {
        let sample = r#"Item Class: Belts
Rarity: Rare
Bramble Buckle
Long Belt
--------
Item Level: 76
--------
{ Suffix Modifier "of Splashing" (Tier: 4) }
Minions' Strikes have Melee Splash — Unscalable Value"#;

        let item = parse_poe2_item(sample).expect("should parse belt with unscalable mod");
        assert_eq!(item.modifiers.len(), 1);
        let m = &item.modifiers[0];
        assert!(m.is_unscalable);
        assert_eq!(m.text, "Minions' Strikes have Melee Splash");
        assert_eq!(m.normalized_text, "Minions' Strikes have Melee Splash");
    }

    #[test]
    fn strips_prefix_and_suffix_names_from_magic_trap_copied_with_ctrl_alt_c() {
        let sample = r#"Item Class: Traps
Rarity: Magic
Humming Masterwork Trap of Pyrotechnics
--------
Physical Damage: 43-71
Lightning Damage: 1-8 (augmented)
Critical Hit Chance: 10.00%
Attacks per Second: 1.70
--------
Requires: Level 78, 86 Dex, 100 Int
--------
Item Level: 81
--------
Grants Skill: Shrapnel Trap (implicit)
+1 to Trap Limit (implicit)
--------
{ Prefix Modifier "Humming" (Tier: 8) — Damage, Elemental, Lightning }
Adds 1 to 8 Lightning Damage
{ Suffix Modifier "of Pyrotechnics" (Tier: 1) — Gem, Trap }
+5 to Level of all Trap Skills"#;

        let item = parse_poe2_item(sample).expect("should parse magic trap");
        assert_eq!(item.item_class, "Traps");
        assert_eq!(item.rarity, ItemRarity::Magic);
        assert_eq!(item.name, "Humming Masterwork Trap of Pyrotechnics");
        assert_eq!(item.base_type, "Masterwork Trap");
        assert_eq!(item.item_level, Some(81));
        assert_eq!(item.prefix_count, Some(1));
        assert_eq!(item.suffix_count, Some(1));
    }

    #[test]
    fn parses_augmented_elemental_damage_into_edps() {
        let sample = r#"Item Class: Quarterstaves
Rarity: Rare
Arc Edge
Gothic Quarterstaff
--------
Physical Damage: 50-100 (augmented)
Elemental Damage: 24-48 (augmented), 12-30 (augmented)
Attacks per Second: 1.50
--------
Item Level: 75
--------
+10% to Fire Resistance"#;

        let item = parse_poe2_item(sample).expect("should parse augmented ele damage");
        // (24+12)=36, (48+30)=78 => avg 57.0 * 1.5 = 85.5
        assert_eq!(item.weapon.extra_elemental_damage.as_ref().map(|d| (d.min, d.max)), Some((36.0, 78.0)));
        assert_eq!(item.weapon.elemental_dps, Some(85.5));
        // pDPS = 75.0 * 1.5 = 112.5; total = 198.0
        assert_eq!(item.weapon.physical_dps, Some(112.5));
        assert_eq!(item.weapon.total_dps, Some(198.0));
    }

    #[test]
    fn strips_poe2_glossary_brackets_before_number_extraction() {
        let (display, normalized, values, _, _) =
            normalize_mod_text("25% increased [Freeze|Freeze Buildup] with [Critical] Hits");
        assert_eq!(display, "25% increased Freeze Buildup with Critical Hits");
        assert_eq!(normalized, "#% increased Freeze Buildup with Critical Hits");
        assert_eq!(values, vec![25.0]);
    }

    #[test]
    fn parses_hyphenated_range_as_two_positive_numbers() {
        let (display, normalized, values, _, _) =
            normalize_mod_text("Adds 15-25 Fire Damage to Attacks");
        assert_eq!(display, "Adds 15-25 Fire Damage to Attacks");
        assert_eq!(normalized, "Adds #-# Fire Damage to Attacks");
        assert_eq!(values, vec![15.0, 25.0]);
    }

    #[test]
    fn strips_superior_prefix_on_normal_and_unidentified_items() {
        let normal_raw = r#"Item Class: Gloves
Rarity: Normal
Superior Moulded Mitts
--------
Quality: +12% (augmented)
--------
Item Level: 70"#;
        let normal = parse_poe2_item(normal_raw).expect("should parse superior normal item");
        assert_eq!(normal.base_type, "Moulded Mitts");

        let unid_raw = r#"Item Class: Gloves
Rarity: Rare
Superior Moulded Mitts
--------
Item Level: 70
--------
Unidentified"#;
        let unid = parse_poe2_item(unid_raw).expect("should parse superior unidentified item");
        assert!(unid.flags.unidentified);
        assert_eq!(unid.base_type, "Moulded Mitts");

        let exceptional_raw = r#"Item Class: Body Armours
Rarity: Normal
Exceptional Rambler Jacket
--------
Evasion Rating: 248
Energy Shield: 76
--------
Sockets: S S S
--------
Item Level: 80"#;
        let exceptional =
            parse_poe2_item(exceptional_raw).expect("should parse exceptional normal item");
        assert_eq!(exceptional.name, "Exceptional Rambler Jacket");
        assert_eq!(exceptional.base_type, "Rambler Jacket");
        assert_eq!(exceptional.sockets_count, 3);
    }

    #[test]
    fn parses_sanctified_and_split_flags_and_rune_unscalable_tag() {
        let sample = r#"Item Class: Body Armours
Rarity: Rare
Iron Ward
Expert Plate
--------
Item Level: 80
--------
Gain 10% of Damage as Extra Lightning (rune) — Unscalable Value
--------
Sanctified
--------
Split"#;
        let item = parse_poe2_item(sample).expect("should parse sanctified split plate");
        assert!(item.flags.sanctified);
        assert!(item.flags.split);
        assert_eq!(item.modifiers.len(), 1);
        assert_eq!(item.modifiers[0].kind, ModifierKind::Rune);
        assert!(item.modifiers[0].is_unscalable);
    }
}
