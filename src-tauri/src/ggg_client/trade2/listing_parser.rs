use super::models::{ListingMod, ListingProperty, SocketedRune, TradeListing};

/// Strips PoE 2 inline tooltip link markup such as `[Resistances|Cold Resistance]` -> `Cold Resistance`.
pub(crate) fn strip_poe2_links(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('[') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(end) = after.find(']') {
            let inner = &after[..end];
            if let Some((_, display)) = inner.rsplit_once('|') {
                out.push_str(display);
            } else {
                out.push_str(inner);
            }
            rest = &after[end + 1..];
        } else {
            out.push('[');
            rest = after;
        }
    }
    out.push_str(rest);
    out.trim().to_string()
}

/// Parses PoE 2 trade fetch modifier arrays, supporting both rich objects
/// (`{ description, mods: [{ name, tier, magnitudes }] }`) and plain strings.
pub(crate) fn mod_array(item: Option<&serde_json::Value>, field: &str) -> Vec<ListingMod> {
    let Some(arr) = item.and_then(|i| i.get(field)).and_then(|v| v.as_array()) else {
        return Vec::new();
    };

    arr.iter()
        .filter_map(|entry| {
            if let Some(s) = entry.as_str() {
                let text = strip_poe2_links(s);
                if text.is_empty() {
                    return None;
                }
                return Some(ListingMod {
                    text,
                    tier: None,
                    name: None,
                    range: None,
                });
            }

            if let Some(obj) = entry.as_object() {
                let raw_desc = obj.get("description")?.as_str()?;
                let text = strip_poe2_links(raw_desc);
                if text.is_empty() {
                    return None;
                }
                let first_mod = obj
                    .get("mods")
                    .and_then(|v| v.as_array())
                    .and_then(|a| a.first());
                let tier = first_mod
                    .and_then(|m| m.get("tier"))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(String::from);
                let name = first_mod
                    .and_then(|m| m.get("name"))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(String::from);
                let range = first_mod
                    .and_then(|m| m.get("magnitudes"))
                    .and_then(|v| v.as_array())
                    .and_then(|a| {
                        let lower_text = text.to_ascii_lowercase();
                        if a.len() == 2
                            && lower_text.contains(" to ")
                            && lower_text.contains("damage")
                        {
                            let parse_mag = |mag: &serde_json::Value| -> Option<(f64, f64)> {
                                let parse_num = |v: &serde_json::Value| -> Option<f64> {
                                    v.as_f64()
                                        .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
                                };
                                Some((parse_num(mag.get("min")?)?, parse_num(mag.get("max")?)?))
                            };
                            if let (Some((min0, max0)), Some((min1, max1))) =
                                (parse_mag(&a[0]), parse_mag(&a[1]))
                            {
                                let avg_min = ((min0 + min1) / 2.0 * 10.0).round() / 10.0;
                                let avg_max = ((max0 + max1) / 2.0 * 10.0).round() / 10.0;
                                return if (avg_min - avg_max).abs() > 1e-6 {
                                    Some(format!("{avg_min}–{avg_max}"))
                                } else {
                                    None
                                };
                            }
                        }
                        a.first().and_then(|mag| {
                            let min = mag.get("min").and_then(|v| {
                                v.as_str()
                                    .map(String::from)
                                    .or_else(|| v.as_f64().map(|n| n.to_string()))
                            })?;
                            let max = mag.get("max").and_then(|v| {
                                v.as_str()
                                    .map(String::from)
                                    .or_else(|| v.as_f64().map(|n| n.to_string()))
                            })?;
                            if min == max {
                                None
                            } else {
                                Some(format!("{min}–{max}"))
                            }
                        })
                    });
                return Some(ListingMod {
                    text,
                    tier,
                    name,
                    range,
                });
            }

            None
        })
        .collect()
}

pub(crate) fn parse_uint_from_str(s: &str) -> Option<u32> {
    let mut digits = String::new();
    let mut started = false;
    for c in s.trim().chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            started = true;
        } else if started {
            break;
        } else if c == '+' {
            continue;
        } else {
            break;
        }
    }
    digits.parse().ok()
}

pub(crate) fn parse_int_from_str(s: &str) -> Option<i32> {
    let trimmed = s.trim();
    let (neg, rest) = if let Some(r) = trimmed.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = trimmed.strip_prefix('+') {
        (false, r)
    } else {
        (false, trimmed)
    };
    let abs = parse_uint_from_str(rest)? as i32;
    Some(if neg { -abs } else { abs })
}

pub(crate) fn parse_listing(raw: serde_json::Value) -> Option<TradeListing> {
    let id = raw.get("id")?.as_str()?.to_string();
    let listing = raw.get("listing")?;
    let price = listing.get("price")?;
    let price_amount = price.get("amount")?.as_f64()?;
    let price_currency = price.get("currency")?.as_str()?.to_string();
    let seller_account = listing
        .get("account")
        .and_then(|a| a.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or("Unknown")
        .to_string();
    let indexed_at = listing
        .get("indexed")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let is_instant_buyout = listing.get("fee").is_some()
        || listing
            .get("method")
            .and_then(|m| m.as_str())
            .map(|m| m.eq_ignore_ascii_case("securable") || m.eq_ignore_ascii_case("instant"))
            .unwrap_or(false);

    let item = raw.get("item");
    let icon = item
        .and_then(|i| i.get("icon"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|url| url.starts_with("https://web.poecdn.com/"))
        .map(String::from);
    let item_name = item
        .and_then(|i| i.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let base_type = item
        .and_then(|i| i.get("typeLine"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let item_level = item
        .and_then(|i| i.get("ilvl"))
        .and_then(|v| v.as_u64())
        .map(|v| v as u32);
    let corrupted = item
        .and_then(|i| i.get("corrupted"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let sockets_count = item
        .and_then(|i| i.get("sockets"))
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

    let socketed_runes: Vec<SocketedRune> = item
        .and_then(|i| i.get("socketedItems"))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(fallback_idx, si)| {
                    // Skip built-in skill gems granted by uniques (e.g. Herald of the Royal Queen)
                    let is_gem = si
                        .get("frameTypeId")
                        .and_then(|v| v.as_str())
                        .map(|s| s.eq_ignore_ascii_case("gem"))
                        .unwrap_or(false)
                        || si.get("frameType").and_then(|v| v.as_u64()) == Some(4);
                    if is_gem {
                        return None;
                    }
                    let socket_index = si
                        .get("socket")
                        .and_then(|v| v.as_u64())
                        .map(|v| v as usize)
                        .unwrap_or(fallback_idx);
                    let name = si
                        .get("typeLine")
                        .or_else(|| si.get("baseType"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("Rune")
                        .trim()
                        .to_string();
                    let icon = si
                        .get("icon")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|url| url.starts_with("https://web.poecdn.com/"))
                        .map(String::from);
                    Some(SocketedRune {
                        socket_index,
                        name,
                        icon,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let mut properties = Vec::new();
    let mut quality = None;
    let mut armour = None;
    let mut evasion = None;
    let mut energy_shield = None;
    let mut spirit = None;

    if let Some(props) = item.and_then(|i| i.get("properties")).and_then(|v| v.as_array()) {
        for prop in props {
            let name = prop
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if name.is_empty() {
                continue;
            }
            let values: Vec<String> = prop
                .get("values")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|pair| pair.get(0).and_then(|x| x.as_str()).map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            if values.is_empty() {
                continue;
            }
            let joined = values.join(", ");
            match name {
                "Quality" => quality = parse_int_from_str(&joined),
                "Armour" => armour = parse_uint_from_str(&joined),
                "Evasion Rating" => evasion = parse_uint_from_str(&joined),
                "Energy Shield" => energy_shield = parse_uint_from_str(&joined),
                "Spirit" => spirit = parse_uint_from_str(&joined),
                _ => {}
            }
            properties.push(ListingProperty {
                label: name.to_string(),
                value: joined,
            });
        }
    }

    // Prefer GGG's server-computed extended stats when present
    let ext = item.and_then(|i| i.get("extended"));
    let total_dps = ext.and_then(|e| e.get("dps")).and_then(|v| v.as_f64());
    let physical_dps = ext.and_then(|e| e.get("pdps")).and_then(|v| v.as_f64());
    let elemental_dps = ext.and_then(|e| e.get("edps")).and_then(|v| v.as_f64());
    if armour.is_none() {
        armour = ext
            .and_then(|e| e.get("ar"))
            .and_then(|v| v.as_u64())
            .map(|v| v as u32);
    }
    if evasion.is_none() {
        evasion = ext
            .and_then(|e| e.get("ev"))
            .and_then(|v| v.as_u64())
            .map(|v| v as u32);
    }
    if energy_shield.is_none() {
        energy_shield = ext
            .and_then(|e| e.get("es"))
            .and_then(|v| v.as_u64())
            .map(|v| v as u32);
    }

    let implicit_mods = mod_array(item, "implicitMods");
    let enchant_mods = mod_array(item, "enchantMods");
    let rune_mods = mod_array(item, "runeMods");
    let fractured_mods = mod_array(item, "fracturedMods");
    let explicit_mods = mod_array(item, "explicitMods");
    let crafted_mods = mod_array(item, "craftedMods");
    let desecrated_mods = mod_array(item, "desecratedMods");

    Some(TradeListing {
        id,
        icon,
        price_amount,
        price_currency,
        seller_account,
        indexed_at,
        item_name,
        base_type,
        item_level,
        quality,
        sockets_count,
        socketed_runes,
        corrupted,
        is_instant_buyout,
        total_dps,
        physical_dps,
        elemental_dps,
        armour,
        evasion,
        energy_shield,
        spirit,
        properties,
        implicit_mods,
        enchant_mods,
        rune_mods,
        fractured_mods,
        explicit_mods,
        crafted_mods,
        desecrated_mods,
        exalted_equiv: None,
        outlier_tag: None,
        similarity_score: None,
        matched_traits: vec![],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_listing_properties_and_mods() {
        let raw = serde_json::json!({
            "id": "abc123",
            "listing": {
                "price": { "amount": 10, "currency": "exalted" },
                "fee": 4500,
                "account": { "name": "TestSeller" },
                "indexed": "2026-12-27T00:00:00Z"
            },
            "item": {
                "icon": "https://web.poecdn.com/gen/image/test.png",
                "name": "Brimstone Shell",
                "typeLine": "Expert Robe",
                "ilvl": 82,
                "corrupted": false,
                "sockets": [{ "group": 0, "type": "rune" }, { "group": 1, "type": "rune" }],
                "socketedItems": [
                    {
                        "socket": 0,
                        "frameTypeId": "Currency",
                        "typeLine": "Desert Rune",
                        "icon": "https://web.poecdn.com/gen/image/desert-rune.png"
                    },
                    {
                        "socket": 1,
                        "frameTypeId": "Gem",
                        "frameType": 4,
                        "typeLine": "Herald of the Royal Queen"
                    }
                ],
                "properties": [
                    { "name": "Quality", "values": [["+20%", 1]] },
                    { "name": "Energy Shield", "values": [["548", 1]] },
                    { "name": "Spirit", "values": [["54", 0]] }
                ],
                "extended": { "es": 548, "dps": 0.0 },
                "implicitMods": ["+20 to [Spirit]"],
                "runeMods": ["+24% to [Resistances|Fire Resistance]"],
                "explicitMods": [
                    {
                        "description": "+21% to [Resistances|Cold Resistance]",
                        "domain": "explicit",
                        "mods": [{ "name": "of the Yeti", "tier": "S5", "magnitudes": [{ "min": "21", "max": "25" }] }]
                    },
                    {
                        "description": "+19 to maximum Mana",
                        "domain": "explicit",
                        "mods": [{ "name": "Cobalt", "tier": "P8", "magnitudes": [{ "min": "15", "max": "24" }] }]
                    }
                ]
            }
        });

        let parsed = parse_listing(raw).expect("should parse listing");
        assert_eq!(
            parsed.icon.as_deref(),
            Some("https://web.poecdn.com/gen/image/test.png")
        );
        assert!(parsed.is_instant_buyout);
        assert_eq!(parsed.quality, Some(20));
        assert_eq!(parsed.sockets_count, 2);
        assert_eq!(parsed.socketed_runes.len(), 1);
        assert_eq!(parsed.socketed_runes[0].name, "Desert Rune");
        assert_eq!(parsed.socketed_runes[0].socket_index, 0);
        assert_eq!(parsed.energy_shield, Some(548));
        assert_eq!(parsed.spirit, Some(54));
        assert_eq!(parsed.implicit_mods[0].text, "+20 to Spirit");
        assert_eq!(parsed.rune_mods[0].text, "+24% to Fire Resistance");
        assert_eq!(parsed.explicit_mods.len(), 2);
        assert_eq!(parsed.explicit_mods[0].text, "+21% to Cold Resistance");
        assert_eq!(parsed.explicit_mods[0].tier.as_deref(), Some("S5"));
        assert_eq!(parsed.explicit_mods[0].range.as_deref(), Some("21–25"));
        assert_eq!(parsed.explicit_mods[1].name.as_deref(), Some("Cobalt"));
    }

    #[test]
    fn parses_uint_stopping_at_first_non_digit_and_preserves_negative_quality() {
        assert_eq!(parse_uint_from_str("+20%"), Some(20));
        assert_eq!(parse_uint_from_str("12-34"), Some(12));
        assert_eq!(parse_uint_from_str("548(augmented)"), Some(548));
        assert_eq!(parse_int_from_str("-12%"), Some(-12));
        assert_eq!(parse_int_from_str("+20%"), Some(20));
    }
}
