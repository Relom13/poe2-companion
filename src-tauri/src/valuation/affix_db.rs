use crate::parser::{ItemRarity, ModifierKind, ParsedItem};

fn is_jewel_class(item_class: &str) -> bool {
    item_class.to_ascii_lowercase().contains("jewel")
}

fn is_body_armour(item_class: &str) -> bool {
    item_class.to_ascii_lowercase().contains("body armour")
}

fn is_belt(item_class: &str) -> bool {
    item_class.to_ascii_lowercase().contains("belt")
}

fn is_boots(item_class: &str) -> bool {
    item_class.to_ascii_lowercase().contains("boot")
}

fn is_two_hand_weapon(item_class: &str) -> bool {
    let cls = item_class.to_ascii_lowercase();
    cls.contains("two hand")
        || cls.contains("bow")
        || cls.contains("crossbow")
        || cls.contains("staff")
        || cls.contains("staves")
        || cls.contains("quartersta")
        || cls.contains("warsta")
}

fn is_weapon_or_gloves(item_class: &str) -> bool {
    let cls = item_class.to_ascii_lowercase();
    cls.contains("glove")
        || cls.contains("bow")
        || cls.contains("crossbow")
        || cls.contains("sword")
        || cls.contains("axe")
        || cls.contains("mace")
        || cls.contains("wand")
        || cls.contains("staff")
        || cls.contains("staves")
        || cls.contains("sceptre")
        || cls.contains("quartersta")
        || cls.contains("warsta")
        || cls.contains("spear")
        || cls.contains("flail")
        || cls.contains("claw")
        || cls.contains("dagger")
}

fn is_caster_weapon(item_class: &str) -> bool {
    let cls = item_class.to_ascii_lowercase();
    cls.contains("wand") || cls.contains("staff") || cls.contains("staves") || cls.contains("sceptre")
}

fn is_caster_weapon_or_focus(item_class: &str) -> bool {
    let cls = item_class.to_ascii_lowercase();
    is_caster_weapon(item_class) || cls.contains("focus") || cls.contains("foci")
}

fn is_quiver(item_class: &str) -> bool {
    item_class.to_ascii_lowercase().contains("quiver")
}

fn is_jewellery_or_gloves_or_quiver(item_class: &str) -> bool {
    let cls = item_class.to_ascii_lowercase();
    cls.contains("ring")
        || cls.contains("amulet")
        || cls.contains("glove")
        || cls.contains("quiver")
}

fn is_armour_or_offhand(item_class: &str) -> bool {
    let cls = item_class.to_ascii_lowercase();
    cls.contains("body armour")
        || cls.contains("helmet")
        || cls.contains("glove")
        || cls.contains("boot")
        || cls.contains("shield")
        || cls.contains("buckler")
        || cls.contains("focus")
        || cls.contains("foci")
}

fn is_ambiguous_slot_mod(norm_lower: &str) -> bool {
    norm_lower.contains("increased rarity of items found")
        || norm_lower.contains("light radius")
        || norm_lower.contains("to stun threshold")
}

/// Classifies a normalized PoE 2 explicit/fractured modifier template into Prefix or Suffix.
/// Returns `None` for unrecognized mods so callers can safely leave them unclassified.
pub fn infer_affix_slot(normalized_text: &str, item_class: &str) -> Option<ModifierKind> {
    let n = normalized_text.trim().to_ascii_lowercase();
    if n.is_empty() {
        return None;
    }

    // Boots movement speed and reduced slowing potency are Prefixes in PoE 2.
    if is_boots(item_class)
        && (n.contains("increased movement speed") || n.contains("reduced slowing potency"))
    {
        return Some(ModifierKind::Prefix);
    }

    // Quiver projectile speed is a Prefix in PoE 2.
    if is_quiver(item_class) && n.contains("increased projectile speed") {
        return Some(ModifierKind::Prefix);
    }

    // +Level of ... Skills is a Prefix on caster weapons and foci, Suffix elsewhere.
    if n.contains("to level of all") || n.contains("to level of ") {
        if is_caster_weapon_or_focus(item_class) {
            return Some(ModifierKind::Prefix);
        }
        return Some(ModifierKind::Suffix);
    }

    // Clear Suffixes
    if n.contains("to fire resistance")
        || n.contains("to cold resistance")
        || n.contains("to lightning resistance")
        || n.contains("to chaos resistance")
        || n.contains("to all elemental resistances")
        || (n.contains("maximum") && n.contains("resistance"))
    {
        return Some(ModifierKind::Suffix);
    }
    if n.contains("to strength")
        || n.contains("to dexterity")
        || n.contains("to intelligence")
        || n.contains("to all attributes")
        || n.contains("attribute requirements")
    {
        return Some(ModifierKind::Suffix);
    }
    if n.contains("increased attack speed")
        || n.contains("increased cast speed")
        || n.contains("increased skill speed")
        || n.contains("increased projectile speed")
    {
        return Some(ModifierKind::Suffix);
    }
    if n.contains("critical hit chance") || n.contains("critical damage bonus") {
        return Some(ModifierKind::Suffix);
    }
    if n.contains("life regeneration per second")
        || n.contains("increased mana regeneration rate")
        || n.contains("on kill")
        || n.contains("per enemy killed")
        || n.contains("per enemy hit")
        || n.contains("leech")
        || n.contains("flask")
        || n.contains("charm charges")
        || n.contains("charm effect")
        || n.contains("charm slot")
        || n.contains("stun recovery")
        || n.contains("block recovery")
        || n.contains("light radius")
        || n.contains("reduced slowing potency")
        || n.contains("to stun threshold")
    {
        return Some(ModifierKind::Suffix);
    }

    // Clear Prefixes
    if n.contains("increased movement speed") {
        return Some(ModifierKind::Prefix);
    }
    if n.contains("to maximum life")
        || n.contains("to maximum mana")
        || n.contains("to spirit")
    {
        return Some(ModifierKind::Prefix);
    }
    if n.contains("to armour")
        || n.contains("to evasion rating")
        || n.contains("to maximum energy shield")
        || n.contains("increased armour")
        || n.contains("increased evasion")
        || n.contains("increased energy shield")
        || n.contains("increased maximum energy shield")
    {
        return Some(ModifierKind::Prefix);
    }
    if n.contains("adds # to # physical damage")
        || n.contains("adds # to # fire damage")
        || n.contains("adds # to # cold damage")
        || n.contains("adds # to # lightning damage")
        || n.contains("adds # to # chaos damage")
    {
        return Some(ModifierKind::Prefix);
    }
    if n.contains("increased physical damage")
        || n.contains("increased spell damage")
        || n.contains("increased elemental damage with attacks")
        || n.contains("increased fire damage")
        || n.contains("increased cold damage")
        || n.contains("increased lightning damage")
        || n.contains("increased chaos damage")
        || n.contains("damage as extra")
        || n.contains("minions deal #% increased damage")
    {
        return Some(ModifierKind::Prefix);
    }
    if n.contains("to accuracy rating") || n.contains("increased rarity of items found") {
        return Some(ModifierKind::Prefix);
    }

    None
}

/// Estimates PoE 2 modifier tier (`1` = best .. `6` = weak) from roll value and item slot.
/// Returns `None` for Jewels (which do not use numbered tiers in PoE 2) or unknown mods.
pub fn infer_affix_tier(
    normalized_text: &str,
    primary_value: Option<f64>,
    item_class: &str,
) -> Option<u32> {
    if is_jewel_class(item_class) {
        return None;
    }
    let val = primary_value?;
    let n = normalized_text.trim().to_ascii_lowercase();
    if n.is_empty() {
        return None;
    }

    // Dead filler mods
    if (n.contains("life regeneration") && val < 12.0)
        || n.contains("light radius")
        || (n.contains("thorns") && val < 25.0)
        || (n.contains("stun threshold") && val < 60.0)
    {
        return Some(6);
    }

    // Movement Speed
    if n.contains("increased movement speed") {
        return Some(if val >= 35.0 {
            1
        } else if val >= 30.0 {
            2
        } else if val >= 25.0 {
            3
        } else if val >= 20.0 {
            4
        } else {
            5
        });
    }

    // +Level of all ... Skills
    if n.contains("to level of all") || n.contains("to level of ") {
        let cls = item_class.to_ascii_lowercase();
        let is_2h_or_staff_or_wand = is_two_hand_weapon(item_class) || is_caster_weapon(item_class);
        let is_amulet = cls.contains("amulet");
        let is_helmet_gloves_focus =
            cls.contains("helmet") || cls.contains("glove") || cls.contains("focus") || cls.contains("foci");
        if is_2h_or_staff_or_wand {
            return Some(if val >= 4.0 {
                1
            } else if val >= 3.0 {
                2
            } else if val >= 2.0 {
                3
            } else {
                4
            });
        } else if is_helmet_gloves_focus {
            return Some(if val >= 2.0 { 1 } else { 2 });
        } else if is_amulet {
            return Some(if val >= 3.0 { 1 } else { 2 });
        } else {
            return Some(if val >= 3.0 {
                1
            } else if val >= 2.0 {
                2
            } else {
                3
            });
        }
    }

    // Resistances
    if n.contains("to all elemental resistances") {
        return Some(if val >= 14.0 {
            1
        } else if val >= 11.0 {
            2
        } else if val >= 8.0 {
            3
        } else {
            5
        });
    }
    if n.contains("to chaos resistance") {
        return Some(if val >= 23.0 {
            1
        } else if val >= 19.0 {
            2
        } else if val >= 15.0 {
            3
        } else if val >= 11.0 {
            4
        } else {
            5
        });
    }
    if n.contains("to fire resistance")
        || n.contains("to cold resistance")
        || n.contains("to lightning resistance")
    {
        return Some(if val >= 41.0 {
            1
        } else if val >= 35.0 {
            2
        } else if val >= 29.0 {
            3
        } else if val >= 21.0 {
            4
        } else if val >= 13.0 {
            5
        } else {
            6
        });
    }

    // Maximum Life
    if n.contains("to maximum life") {
        let is_big = is_body_armour(item_class) || is_belt(item_class);
        return Some(if is_big && val >= 135.0 || (!is_big && val >= 115.0) {
            1
        } else if val >= 90.0 {
            2
        } else if val >= 65.0 {
            3
        } else if val >= 40.0 {
            4
        } else if val < 25.0 {
            6
        } else {
            5
        });
    }

    // Maximum Mana
    if n.contains("to maximum mana") {
        return Some(if val >= 135.0 {
            1
        } else if val >= 100.0 {
            2
        } else if val >= 70.0 {
            3
        } else if val < 35.0 {
            6
        } else {
            4
        });
    }

    // Spirit
    if n.contains("to spirit") {
        return Some(if val >= 48.0 {
            1
        } else if val >= 38.0 {
            2
        } else if val >= 28.0 {
            3
        } else {
            4
        });
    }

    // Attributes (detect dual-attribute rolls before single-attribute rolls)
    let has_str = n.contains("strength");
    let has_dex = n.contains("dexterity");
    let has_int = n.contains("intelligence");
    let attr_count = usize::from(has_str) + usize::from(has_dex) + usize::from(has_int);
    if n.contains("to all attributes") {
        return Some(if val >= 14.0 {
            1
        } else if val >= 11.0 {
            2
        } else if val >= 8.0 {
            3
        } else {
            4
        });
    }
    if attr_count >= 2 {
        return Some(if val >= 16.0 {
            1
        } else if val >= 13.0 {
            2
        } else if val >= 10.0 {
            3
        } else if val < 6.0 {
            6
        } else {
            4
        });
    }
    if n.contains("to strength") || n.contains("to dexterity") || n.contains("to intelligence") {
        return Some(if val >= 31.0 {
            1
        } else if val >= 26.0 {
            2
        } else if val >= 20.0 {
            3
        } else if val < 12.0 {
            6
        } else {
            4
        });
    }

    // Rarity
    if n.contains("increased rarity of items found") {
        return Some(if val >= 26.0 {
            1
        } else if val >= 20.0 {
            2
        } else if val >= 14.0 {
            3
        } else if val < 9.0 {
            6
        } else {
            4
        });
    }

    // Attack / Cast Speed
    if n.contains("increased attack speed") || n.contains("increased cast speed") {
        let is_wg = is_weapon_or_gloves(item_class);
        return Some(if is_wg {
            if val >= 22.0 {
                1
            } else if val >= 16.0 {
                2
            } else if val >= 11.0 {
                3
            } else {
                4
            }
        } else if val >= 15.0 {
            1
        } else if val >= 11.0 {
            2
        } else if val >= 8.0 {
            3
        } else {
            4
        });
    }

    // Local % increased Physical Damage
    if n.contains("increased physical damage") {
        return Some(if val >= 155.0 {
            1
        } else if val >= 125.0 {
            2
        } else if val >= 95.0 {
            3
        } else if val < 40.0 {
            6
        } else {
            4
        });
    }

    // Local % increased Armour / Evasion / Energy Shield
    if (n.contains("increased armour")
        || n.contains("increased evasion")
        || n.contains("increased energy shield"))
        && !n.contains("maximum energy shield")
    {
        return Some(if val >= 95.0 {
            1
        } else if val >= 75.0 {
            2
        } else if val >= 55.0 {
            3
        } else if val < 25.0 {
            6
        } else {
            4
        });
    }

    // Flat Energy Shield
    if n.contains("to maximum energy shield") {
        let is_body = is_body_armour(item_class);
        return Some(if (is_body && val >= 95.0) || (!is_body && val >= 48.0) {
            1
        } else if (is_body && val >= 72.0) || (!is_body && val >= 34.0) {
            2
        } else if val < 15.0 {
            6
        } else {
            3
        });
    }

    // Spell Damage
    if n.contains("increased spell damage") {
        return Some(if val >= 95.0 {
            1
        } else if val >= 72.0 {
            2
        } else if val >= 50.0 {
            3
        } else if val < 22.0 {
            6
        } else {
            4
        });
    }

    // Damage as Extra
    if n.contains("damage as extra") {
        return Some(if val >= 25.0 {
            1
        } else if val >= 19.0 {
            2
        } else if val >= 14.0 {
            3
        } else {
            4
        });
    }

    // Flat Attack Damage / Local Weapon Flat Damage
    if n.contains("adds # to #") && n.contains("damage") {
        let is_lightning = n.contains("lightning damage");
        if is_jewellery_or_gloves_or_quiver(item_class) {
            return Some(if is_lightning {
                if val >= 18.0 {
                    1
                } else if val >= 13.0 {
                    2
                } else if val >= 8.0 {
                    3
                } else if val < 4.0 {
                    6
                } else {
                    4
                }
            } else if val >= 11.0 {
                1
            } else if val >= 8.0 {
                2
            } else if val >= 5.0 {
                3
            } else if val < 3.0 {
                6
            } else {
                4
            });
        }
        if is_two_hand_weapon(item_class) {
            return Some(if is_lightning {
                if val >= 90.0 {
                    1
                } else if val >= 65.0 {
                    2
                } else if val >= 42.0 {
                    3
                } else if val < 16.0 {
                    6
                } else {
                    4
                }
            } else if val >= 55.0 {
                1
            } else if val >= 38.0 {
                2
            } else if val >= 24.0 {
                3
            } else if val < 10.0 {
                6
            } else {
                4
            });
        }
        // 1H Weapons
        return Some(if is_lightning {
            if val >= 52.0 {
                1
            } else if val >= 36.0 {
                2
            } else if val >= 22.0 {
                3
            } else if val < 10.0 {
                6
            } else {
                4
            }
        } else if val >= 32.0 {
            1
        } else if val >= 22.0 {
            2
        } else if val >= 14.0 {
            3
        } else if val < 6.0 {
            6
        } else {
            4
        });
    }

    None
}

/// Models PoE 2 affix spawn-weight scarcity (`1.0` baseline for common weight-1000 rolls).
pub fn spawn_weight_multiplier(normalized_text: &str, primary_value: Option<f64>) -> f64 {
    let n = normalized_text.trim().to_ascii_lowercase();
    let val = primary_value.unwrap_or(0.0);

    if n.contains("additional arrow") || n.contains("additional projectile") {
        return 1.80;
    }
    if n.contains("to level of all") || n.contains("to level of ") {
        return 1.70;
    }
    if n.contains("increased movement speed") {
        if val >= 35.0 {
            return 1.75;
        }
        if val >= 30.0 {
            return 1.45;
        }
    }
    if n.contains("charm slot") && val >= 2.0 {
        return 1.65;
    }
    if n.contains("to spirit") {
        if val >= 35.0 {
            return 1.55;
        }
        return 1.35;
    }
    if n.contains("to all attributes") {
        return 1.45;
    }
    if n.contains("damage as extra") {
        return 1.40;
    }
    if n.contains("critical hit chance") && n.contains("#%") {
        return 1.45;
    }
    if n.contains("to chaos resistance") {
        if val >= 19.0 {
            return 1.35;
        }
        if val >= 13.0 {
            return 1.20;
        }
    }
    if n.contains("increased rarity of items found") && val >= 22.0 {
        return 1.30;
    }
    if n.contains("to all elemental resistances") {
        return 1.25;
    }

    1.0
}

/// Enriches a parsed Magic/Rare item with offline PoE 2 affix tier estimates,
/// and for plain `Ctrl+C` items (`!has_advanced_mod_info`), infers Prefix/Suffix slots,
/// hybrid 2-line prefix groupings, and open prefix/suffix counts.
pub fn enrich_item_affixes_offline(item: &mut ParsedItem) {
    if !matches!(item.rarity, ItemRarity::Magic | ItemRarity::Rare)
        || super::archetypes::is_non_gear_endgame_class(&item.item_class)
    {
        return;
    }

    let item_class = item.item_class.clone();

    // 1. Fill missing tier estimates on any Rare/Magic explicit/prefix/suffix/fractured mod.
    for m in &mut item.modifiers {
        if matches!(
            m.kind,
            ModifierKind::Explicit
                | ModifierKind::Prefix
                | ModifierKind::Suffix
                | ModifierKind::Fractured
        ) && m.tier.is_none()
        {
            m.tier = infer_affix_tier(&m.normalized_text, m.primary_value, &item_class);
        }
    }

    // 2. Only infer slots & open counts when Ctrl+Alt+C advanced mod headers were NOT present.
    if item.has_advanced_mod_info {
        return;
    }

    let max_p: u8 = if is_jewel_class(&item_class) {
        2
    } else if item.rarity == ItemRarity::Magic {
        1
    } else {
        3
    };
    let max_s: u8 = max_p;

    let mut has_inc_phys = false;
    let mut has_inc_defence = false;
    let mut has_inc_spell = false;
    let mut has_max_mana = false;
    let mut ambiguous_prefix_count = 0usize;
    let mut ambiguous_suffix_count = 0usize;

    for m in &mut item.modifiers {
        if matches!(m.kind, ModifierKind::Explicit | ModifierKind::Fractured) {
            if let Some(inferred_kind) = infer_affix_slot(&m.normalized_text, &item_class) {
                // Keep m.is_fractured untouched!
                m.kind = inferred_kind;
            }
        }
        let n = m.normalized_text.to_ascii_lowercase();
        if m.kind == ModifierKind::Prefix {
            if n.contains("increased physical damage") {
                has_inc_phys = true;
            }
            if n.contains("increased armour")
                || n.contains("increased evasion")
                || n.contains("increased energy shield")
            {
                has_inc_defence = true;
            }
            if n.contains("increased spell damage") {
                has_inc_spell = true;
            }
            if n.contains("to maximum mana") {
                has_max_mana = true;
            }
            if is_ambiguous_slot_mod(&n) {
                ambiguous_prefix_count += 1;
            }
        } else if m.kind == ModifierKind::Suffix && is_ambiguous_slot_mod(&n) {
            ambiguous_suffix_count += 1;
        }
    }

    let raw_p = item
        .modifiers
        .iter()
        .filter(|m| m.kind == ModifierKind::Prefix)
        .count();
    let raw_s = item
        .modifiers
        .iter()
        .filter(|m| m.kind == ModifierKind::Suffix)
        .count();

    let mut p_count = raw_p;
    let mut s_count = raw_s;

    // Hybrid 2-line prefix detection (prevent over-counting slots on plain Ctrl+C).
    // (a) Weapon % increased Physical Damage + +# to Accuracy Rating
    if has_inc_phys && !is_armour_or_offhand(&item_class) {
        let has_hybrid_acc = item.modifiers.iter().any(|m| {
            m.kind == ModifierKind::Prefix
                && m.normalized_text.to_ascii_lowercase().contains("to accuracy rating")
                && (m.primary_value.unwrap_or(999.0) <= 150.0 || p_count + s_count > (max_p + max_s) as usize)
        });
        if has_hybrid_acc && p_count > 1 {
            p_count = p_count.saturating_sub(1);
        }
    }

    // (b) Armour / Off-hand % increased Armour/Evasion/Energy Shield + +# to Stun Threshold
    if has_inc_defence && is_armour_or_offhand(&item_class) {
        let stun_mod_kind = item.modifiers.iter().find_map(|m| {
            if m.normalized_text
                .to_ascii_lowercase()
                .contains("to stun threshold")
                && matches!(m.kind, ModifierKind::Prefix | ModifierKind::Suffix)
            {
                Some(m.kind.clone())
            } else {
                None
            }
        });
        match stun_mod_kind {
            Some(ModifierKind::Prefix) if p_count > 1 => {
                p_count = p_count.saturating_sub(1);
            }
            Some(ModifierKind::Suffix) if s_count > 0 => {
                s_count = s_count.saturating_sub(1);
            }
            _ => {}
        }
    }

    // (c) Caster % increased Spell Damage + +# to maximum Mana when prefixes overflow
    if has_inc_spell && has_max_mana && p_count > max_p as usize {
        p_count = p_count.saturating_sub(1);
    }

    // Rebalance 1 ambiguous mod if one side overflows while the other has open capacity.
    if p_count > max_p as usize && s_count < max_s as usize && ambiguous_prefix_count > 0 {
        p_count -= 1;
        s_count += 1;
    } else if s_count > max_s as usize && p_count < max_p as usize && ambiguous_suffix_count > 0 {
        s_count -= 1;
        p_count += 1;
    }

    let final_p = p_count.min(max_p as usize) as u8;
    let final_s = s_count.min(max_s as usize) as u8;

    item.prefix_count = Some(final_p);
    item.suffix_count = Some(final_s);
    item.max_prefixes = Some(max_p);
    item.max_suffixes = Some(max_s);
    item.open_prefixes = Some(max_p.saturating_sub(final_p));
    item.open_suffixes = Some(max_s.saturating_sub(final_s));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_poe2_item;

    #[test]
    fn enriches_plain_ctrl_c_rare_boots_with_slots_tiers_and_fractured() {
        let raw = r#"Item Class: Boots
Rarity: Rare
Tempest Tread
Expert Greaves
--------
Armour: 240 (augmented)
--------
Item Level: 82
--------
+14 to Armour
+18 to maximum Life
35% increased Movement Speed (fractured)
+43% to Cold Resistance
+38% to Fire Resistance"#;

        let mut item = parse_poe2_item(raw).expect("valid boots");
        assert!(!item.has_advanced_mod_info);
        enrich_item_affixes_offline(&mut item);

        let ms = item
            .modifiers
            .iter()
            .find(|m| m.normalized_text.to_ascii_lowercase().contains("movement speed"))
            .unwrap();
        assert_eq!(ms.kind, ModifierKind::Prefix);
        assert!(ms.is_fractured);
        assert_eq!(ms.tier, Some(1));

        let cold = item
            .modifiers
            .iter()
            .find(|m| m.normalized_text.to_ascii_lowercase().contains("cold resistance"))
            .unwrap();
        assert_eq!(cold.kind, ModifierKind::Suffix);
        assert_eq!(cold.tier, Some(1));

        let fire = item
            .modifiers
            .iter()
            .find(|m| m.normalized_text.to_ascii_lowercase().contains("fire resistance"))
            .unwrap();
        assert_eq!(fire.kind, ModifierKind::Suffix);
        assert_eq!(fire.tier, Some(2));

        let life = item
            .modifiers
            .iter()
            .find(|m| m.normalized_text.to_ascii_lowercase().contains("maximum life"))
            .unwrap();
        assert_eq!(life.kind, ModifierKind::Prefix);
        assert_eq!(life.tier, Some(6));

        assert_eq!(item.prefix_count, Some(3));
        assert_eq!(item.suffix_count, Some(2));
        assert_eq!(item.open_prefixes, Some(0));
        assert_eq!(item.open_suffixes, Some(1));
    }

    #[test]
    fn detects_hybrid_es_stun_threshold_prefix_on_plain_ctrl_c_body_armour() {
        let raw = r#"Item Class: Body Armours
Rarity: Rare
Astral Shroud
Expert Robe
--------
Energy Shield: 340 (augmented)
--------
Item Level: 82
--------
+112 to maximum Energy Shield
100% increased Energy Shield
+42 to Stun Threshold
+42% to Cold Resistance
+39% to Fire Resistance"#;

        let mut item = parse_poe2_item(raw).expect("valid chest");
        enrich_item_affixes_offline(&mut item);

        assert_eq!(item.prefix_count, Some(2));
        assert_eq!(item.open_prefixes, Some(1));
        assert_eq!(item.suffix_count, Some(2));
        assert_eq!(item.open_suffixes, Some(1));
    }

    #[test]
    fn detects_weapon_hybrid_phys_accuracy_and_scarcity_weights() {
        let raw = r#"Item Class: Bows
Rarity: Rare
Gale String
Expert Dualstring Bow
--------
Physical Damage: 120-210 (augmented)
Attacks per Second: 1.35
--------
Item Level: 82
--------
165% increased Physical Damage
+95 to Accuracy Rating
+3 to Level of all Projectile Skills
+41% to Fire Resistance"#;

        let mut item = parse_poe2_item(raw).expect("valid bow");
        enrich_item_affixes_offline(&mut item);

        assert_eq!(item.prefix_count, Some(1));
        assert_eq!(item.open_prefixes, Some(2));
        assert_eq!(item.suffix_count, Some(2));
        assert_eq!(item.open_suffixes, Some(1));

        assert!(spawn_weight_multiplier("+# to Level of all Projectile Skills", Some(3.0)) >= 1.65);
        assert!(spawn_weight_multiplier("#% increased Movement Speed", Some(35.0)) >= 1.70);
        assert_eq!(spawn_weight_multiplier("+#% to Fire Resistance", Some(40.0)), 1.0);
    }

    #[test]
    fn does_not_overwrite_advanced_mod_info_headers() {
        let raw = r#"Item Class: Boots
Rarity: Rare
Tempest Tread
Expert Greaves
--------
Armour: 240 (augmented)
--------
Item Level: 82
--------
{ Suffix Modifier "of the Cheetah" (Tier: 1) }
35% increased Movement Speed (fractured)"#;

        let mut item = parse_poe2_item(raw).expect("valid boots");
        assert!(item.has_advanced_mod_info);
        enrich_item_affixes_offline(&mut item);
        // Existing Ctrl+Alt+C header MUST remain untouched!
        assert_eq!(item.modifiers[0].kind, ModifierKind::Suffix);
        assert_eq!(item.modifiers[0].tier, Some(1));
    }
}
