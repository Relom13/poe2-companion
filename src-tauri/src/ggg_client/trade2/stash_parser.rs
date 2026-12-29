use super::listing_parser::{mod_array, parse_int_from_str, parse_uint_from_str};
use crate::ggg_client::stat_matcher::StatDictionary;
use crate::parser::{
    normalize_mod_text, DefenceStats, ItemFlags, ItemRarity, ItemRequirements, ModifierKind,
    ParsedItem, ParsedModifier, WeaponStats,
};
use crate::valuation::{analyze_item, RawStashEntry};

fn rarity_from_frame_type(frame: u64) -> ItemRarity {
    match frame {
        0 => ItemRarity::Normal,
        1 => ItemRarity::Magic,
        2 => ItemRarity::Rare,
        3 => ItemRarity::Unique,
        4 => ItemRarity::Gem,
        5 => ItemRarity::Currency,
        _ => ItemRarity::Unknown,
    }
}

fn infer_item_class_from_json(item: &serde_json::Value, rarity: &ItemRarity) -> String {
    if let Some(cat) = item
        .get("extended")
        .and_then(|e| e.get("category"))
        .and_then(|v| v.as_str())
    {
        if let Some(sub) = item
            .get("extended")
            .and_then(|e| e.get("subcategories"))
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
        {
            return match sub.to_ascii_lowercase().as_str() {
                "helmet" => "Helmets".to_string(),
                "chest" | "body" => "Body Armours".to_string(),
                "gloves" => "Gloves".to_string(),
                "boots" => "Boots".to_string(),
                "shield" => "Shields".to_string(),
                "buckler" => "Bucklers".to_string(),
                "focus" => "Foci".to_string(),
                "quiver" => "Quivers".to_string(),
                "ring" => "Rings".to_string(),
                "amulet" => "Amulets".to_string(),
                "belt" => "Belts".to_string(),
                "bow" => "Bows".to_string(),
                "crossbow" => "Crossbows".to_string(),
                "quarterstaff" | "warstaff" => "Quarterstaves".to_string(),
                "wand" => "Wands".to_string(),
                "staff" => "Staves".to_string(),
                "sceptre" => "Sceptres".to_string(),
                "onemace" => "One Hand Maces".to_string(),
                "twomace" => "Two Hand Maces".to_string(),
                "onesword" => "One Hand Swords".to_string(),
                "twosword" => "Two Hand Swords".to_string(),
                "oneaxe" => "One Hand Axes".to_string(),
                "twoaxe" => "Two Hand Axes".to_string(),
                "flail" => "Flails".to_string(),
                "claw" => "Claws".to_string(),
                "dagger" => "Daggers".to_string(),
                "spear" => "Spears".to_string(),
                "tablet" | "tablets" => "Tablets".to_string(),
                "waystone" | "waystones" => "Waystones".to_string(),
                "fragment" | "fragments" => "Pinnacle Keys".to_string(),
                _ => format!("{cat}/{sub}"),
            };
        }
        return match cat.to_ascii_lowercase().as_str() {
            "jewels" => "Jewels".to_string(),
            "currency" => "Stackable Currency".to_string(),
            "maps" => "Waystones".to_string(),
            "tablet" | "tablets" => "Tablets".to_string(),
            "fragment" | "fragments" => "Pinnacle Keys".to_string(),
            _ => cat.to_string(),
        };
    }

    match rarity {
        ItemRarity::Currency => "Stackable Currency".to_string(),
        ItemRarity::Gem => "Skill Gems".to_string(),
        _ => "Unknown".to_string(),
    }
}

pub(crate) fn parse_raw_stash_entry(
    raw: serde_json::Value,
    dict: &StatDictionary,
) -> Option<RawStashEntry> {
    let listing_id = raw.get("id")?.as_str()?.to_string();
    let listing = raw.get("listing")?;
    let item = raw.get("item")?;

    let stash = listing.get("stash");
    let stash_name = stash
        .and_then(|s| s.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("Public Stash")
        .to_string();
    let x = stash
        .and_then(|s| s.get("x"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let y = stash
        .and_then(|s| s.get("y"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let w = item.get("w").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
    let h = item.get("h").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
    let stack_size = item.get("stackSize").and_then(|v| v.as_u64()).unwrap_or(1) as u32;

    let listed_price_label = listing.get("price").and_then(|p| {
        let amt = p.get("amount")?.as_f64()?;
        let cur = p.get("currency")?.as_str()?;
        Some(format!("{amt} {cur}"))
    });

    let icon = item
        .get("icon")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|url| url.starts_with("https://web.poecdn.com/"))
        .map(String::from);

    let frame_type = item.get("frameType").and_then(|v| v.as_u64()).unwrap_or(2);
    let rarity = rarity_from_frame_type(frame_type);
    let mut item_class = infer_item_class_from_json(item, &rarity);

    let raw_name = item
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let base_type = item
        .get("baseType")
        .or_else(|| item.get("typeLine"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if item_class == "Unknown" && !base_type.is_empty() {
        if let Some(inferred) =
            crate::parser::item_parser::infer_item_class_from_base_type(&base_type)
        {
            item_class = inferred.to_string();
        }
    }
    let name = if raw_name.is_empty() {
        base_type.clone()
    } else {
        raw_name
    };

    let item_level = item.get("ilvl").and_then(|v| v.as_u64()).map(|v| v as u32);
    let corrupted = item
        .get("corrupted")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let fractured = item
        .get("fractured")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let sockets_count = item
        .get("sockets")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|s| {
                    s.get("type")
                        .and_then(|t| t.as_str())
                        .map(|t| !t.eq_ignore_ascii_case("gem"))
                        .unwrap_or(true)
                })
                .count()
        })
        .unwrap_or(0);

    let mut quality = None;
    let mut defences = DefenceStats::default();
    if let Some(props) = item.get("properties").and_then(|v| v.as_array()) {
        for prop in props {
            let pname = prop
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let first_val = prop
                .get("values")
                .and_then(|v| v.as_array())
                .and_then(|a| a.first())
                .and_then(|pair| pair.get(0))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            match pname {
                "Quality" => quality = parse_int_from_str(first_val),
                "Armour" => defences.armour = parse_uint_from_str(first_val),
                "Evasion Rating" => defences.evasion = parse_uint_from_str(first_val),
                "Energy Shield" => defences.energy_shield = parse_uint_from_str(first_val),
                "Spirit" => defences.spirit = parse_uint_from_str(first_val),
                _ => {}
            }
        }
    }

    let ext = item.get("extended");
    let weapon = WeaponStats {
        total_dps: ext
            .and_then(|e| e.get("dps"))
            .and_then(|v| v.as_f64())
            .filter(|v| *v > 0.0),
        physical_dps: ext
            .and_then(|e| e.get("pdps"))
            .and_then(|v| v.as_f64())
            .filter(|v| *v > 0.0),
        elemental_dps: ext
            .and_then(|e| e.get("edps"))
            .and_then(|v| v.as_f64())
            .filter(|v| *v > 0.0),
        ..Default::default()
    };
    if defences.armour.is_none() {
        defences.armour = ext
            .and_then(|e| e.get("ar"))
            .and_then(|v| v.as_u64())
            .filter(|v| *v > 0)
            .map(|v| v as u32);
    }
    if defences.evasion.is_none() {
        defences.evasion = ext
            .and_then(|e| e.get("ev"))
            .and_then(|v| v.as_u64())
            .filter(|v| *v > 0)
            .map(|v| v as u32);
    }
    if defences.energy_shield.is_none() {
        defences.energy_shield = ext
            .and_then(|e| e.get("es"))
            .and_then(|v| v.as_u64())
            .filter(|v| *v > 0)
            .map(|v| v as u32);
    }

    let mut modifiers: Vec<ParsedModifier> = Vec::new();
    let mut mod_idx = 0usize;
    let buckets: &[(&str, ModifierKind)] = &[
        ("enchantMods", ModifierKind::Enchant),
        ("runeMods", ModifierKind::Rune),
        ("implicitMods", ModifierKind::Implicit),
        ("fracturedMods", ModifierKind::Fractured),
        ("explicitMods", ModifierKind::Explicit),
        ("craftedMods", ModifierKind::Crafted),
        ("desecratedMods", ModifierKind::Desecrated),
    ];

    for (field, default_kind) in buckets {
        for lm in mod_array(Some(item), field) {
            let (text, normalized_text, values, _, _) = normalize_mod_text(&lm.text);
            if text.is_empty() {
                continue;
            }
            let primary_value = if values.len() == 2
                && normalized_text.to_ascii_lowercase().contains("# to #")
                && normalized_text.to_ascii_lowercase().contains("damage")
            {
                Some(((values[0] + values[1]) / 2.0 * 10.0).round() / 10.0)
            } else {
                values.first().copied()
            };

            let tier_num = lm
                .tier
                .as_deref()
                .and_then(|t| t.trim_start_matches(['P', 'S', 'T']).parse::<u32>().ok());
            let kind = match lm.tier.as_deref() {
                Some(t) if t.starts_with('P') => ModifierKind::Prefix,
                Some(t) if t.starts_with('S') => ModifierKind::Suffix,
                _ => default_kind.clone(),
            };

            let (roll_min, roll_max) = lm
                .range
                .as_deref()
                .and_then(|r| r.split_once('–'))
                .and_then(|(a, b)| {
                    Some((a.trim().parse::<f64>().ok()?, b.trim().parse::<f64>().ok()?))
                })
                .map(|(a, b)| (Some(a), Some(b)))
                .unwrap_or((None, None));

            let (roll_percentile, is_over_rolled) = match (primary_value, roll_min, roll_max) {
                (Some(val), Some(rmin), Some(rmax)) if (rmax - rmin).abs() > 1e-6 => {
                    let raw_pct = ((val - rmin) / (rmax - rmin) * 1000.0).round() / 1000.0;
                    if corrupted {
                        (Some(raw_pct), rmax >= 0.0 && val > rmax + 1e-6)
                    } else {
                        (Some(raw_pct.clamp(0.0, 1.0)), false)
                    }
                }
                _ => (None, false),
            };

            mod_idx += 1;
            modifiers.push(ParsedModifier {
                id: format!("stash_mod_{mod_idx}"),
                kind,
                text,
                normalized_text,
                values,
                primary_value,
                roll_min,
                roll_max,
                roll_percentile,
                is_over_rolled,
                is_unscalable: false,
                tier: tier_num,
                mod_name: lm.name,
                tags: vec![],
                is_fractured: *default_kind == ModifierKind::Fractured,
                trade_stat_id: None,
                trade_stat_text: None,
            });
        }
    }

    let has_adv = modifiers
        .iter()
        .any(|m| matches!(m.kind, ModifierKind::Prefix | ModifierKind::Suffix));
    let (prefix_count, suffix_count, max_prefixes, max_suffixes, open_prefixes, open_suffixes) =
        if has_adv {
            let max_p: u8 = if item_class.eq_ignore_ascii_case("Jewels") {
                2
            } else if rarity == ItemRarity::Magic {
                1
            } else {
                3
            };
            let max_s: u8 = max_p;
            let mut seen_p: std::collections::HashSet<(Option<&str>, Option<u32>)> =
                std::collections::HashSet::new();
            let mut seen_s: std::collections::HashSet<(Option<&str>, Option<u32>)> =
                std::collections::HashSet::new();
            let p_c = modifiers
                .iter()
                .filter(|m| m.kind == ModifierKind::Prefix)
                .filter(|m| {
                    if m.mod_name.is_some() || m.tier.is_some() {
                        seen_p.insert((m.mod_name.as_deref(), m.tier))
                    } else {
                        true
                    }
                })
                .count() as u8;
            let s_c = modifiers
                .iter()
                .filter(|m| m.kind == ModifierKind::Suffix)
                .filter(|m| {
                    if m.mod_name.is_some() || m.tier.is_some() {
                        seen_s.insert((m.mod_name.as_deref(), m.tier))
                    } else {
                        true
                    }
                })
                .count() as u8;
            (
                Some(p_c.min(max_p)),
                Some(s_c.min(max_s)),
                Some(max_p),
                Some(max_s),
                Some(max_p.saturating_sub(p_c)),
                Some(max_s.saturating_sub(s_c)),
            )
        } else {
            (None, None, None, None, None, None)
        };

    let waystone_tier = crate::parser::item_parser::extract_waystone_tier_from_text(&base_type)
        .or_else(|| crate::parser::item_parser::extract_waystone_tier_from_text(&name));

    let mut parsed_item = ParsedItem {
        id: format!("stash_{listing_id}"),
        parsed_at: chrono::Utc::now().to_rfc3339(),
        raw_text: format!("{name}\n{base_type}"),
        item_class,
        rarity,
        name,
        base_type,
        item_level,
        quality,
        waystone_tier,
        stack_size: if stack_size > 1 {
            Some(stack_size.to_string())
        } else {
            None
        },
        sockets_count,
        weapon,
        defences,
        requirements: ItemRequirements::default(),
        flags: ItemFlags {
            corrupted,
            unidentified: item
                .get("identified")
                .and_then(|v| v.as_bool())
                .map(|id| !id)
                .unwrap_or(false),
            mirrored: item
                .get("duplicated")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            fractured,
            sanitised: false,
            sanctified: item
                .get("sanctified")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            split: item
                .get("split")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
        },
        modifiers,
        prefix_count,
        suffix_count,
        max_prefixes,
        max_suffixes,
        open_prefixes,
        open_suffixes,
        has_advanced_mod_info: has_adv,
        valuation: None,
    };

    dict.enrich_item(&mut parsed_item);
    analyze_item(&mut parsed_item, dict);

    Some(RawStashEntry {
        listing_id,
        stash_name,
        x,
        y,
        w,
        h,
        icon,
        stack_size,
        listed_price_label,
        parsed_item,
    })
}
