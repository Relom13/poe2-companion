/// Maps PoE 2 `Item Class` header values to verified GGG Trade2 `type_filters.category` IDs.
pub fn map_item_class_to_trade_category(item_class: &str) -> Option<&'static str> {
    match item_class.trim().to_ascii_lowercase().as_str() {
        "helmets" => Some("armour.helmet"),
        "body armours" => Some("armour.chest"),
        "gloves" => Some("armour.gloves"),
        "boots" => Some("armour.boots"),
        "shields" => Some("armour.shield"),
        "bucklers" => Some("armour.buckler"),
        "foci" | "focus" => Some("armour.focus"),
        "quivers" => Some("armour.quiver"),
        "rings" => Some("accessory.ring"),
        "amulets" => Some("accessory.amulet"),
        "belts" => Some("accessory.belt"),
        "jewels" => Some("jewel"),
        "bows" => Some("weapon.bow"),
        "crossbows" => Some("weapon.crossbow"),
        "quarterstaves" | "warstaves" => Some("weapon.warstaff"),
        "wands" => Some("weapon.wand"),
        "staves" => Some("weapon.staff"),
        "sceptres" => Some("weapon.sceptre"),
        "one hand maces" => Some("weapon.onemace"),
        "two hand maces" => Some("weapon.twomace"),
        "one hand swords" => Some("weapon.onesword"),
        "two hand swords" => Some("weapon.twosword"),
        "one hand axes" => Some("weapon.oneaxe"),
        "two hand axes" => Some("weapon.twoaxe"),
        "spears" => Some("weapon.spear"),
        "flails" => Some("weapon.flail"),
        "claws" => Some("weapon.claw"),
        "daggers" => Some("weapon.dagger"),
        _ => None,
    }
}

/// Special base types whose inherent implicit makes buyers filter by exact `baseType` even on Rares.
pub(super) fn is_special_implicit_base(base_type: &str) -> bool {
    let b = base_type.trim().to_ascii_lowercase();
    b.contains("breach ring")
        || b.contains("unset ring")
        || b.contains("dualstring bow")
        || b.contains("solar amulet")
        || b.contains("stellar amulet")
        || b.contains("golden ")
}

pub(crate) fn is_caster_weapon_class(item_class: &str) -> bool {
    let cls = item_class.trim().to_ascii_lowercase();
    cls == "wands" || cls == "staves" || cls == "sceptres"
}

pub(crate) fn is_martial_weapon_class(item_class: &str) -> bool {
    if is_caster_weapon_class(item_class) {
        return false;
    }
    let cls = item_class.to_ascii_lowercase();
    cls.contains("bow")
        || cls.contains("sword")
        || cls.contains("axe")
        || cls.contains("mace")
        || cls.contains("quartersta")
        || cls.contains("warsta")
        || cls.contains("spear")
        || cls.contains("flail")
        || cls.contains("claw")
        || cls.contains("dagger")
        || cls.contains("trap")
}

pub(crate) fn is_armour_class(item_class: &str) -> bool {
    let cls = item_class.to_ascii_lowercase();
    cls.contains("helmet")
        || cls.contains("body armour")
        || cls.contains("glove")
        || cls.contains("boot")
        || cls.contains("shield")
        || cls.contains("buckler")
        || cls.contains("foci")
        || cls.contains("focus")
}

pub(crate) fn is_jewel_class(item_class: &str) -> bool {
    item_class.to_ascii_lowercase().contains("jewel")
}

pub(crate) fn is_accessory_class(item_class: &str) -> bool {
    let cls = item_class.to_ascii_lowercase();
    cls.contains("ring") || cls.contains("amulet") || cls.contains("belt") || cls.contains("quiver")
}

/// Returns `true` for non-equipment endgame item classes that should never receive
/// gear crafting alerts, base-chance alerts, or affix prefix/suffix enrichment.
pub fn is_non_gear_endgame_class(item_class: &str) -> bool {
    matches!(
        item_class.trim().to_ascii_lowercase().as_str(),
        "waystones"
            | "tablets"
            | "trial coins"
            | "inscribed ultimatum"
            | "pinnacle keys"
            | "delirium distilled"
            | "soul cores"
            | "catalysts"
    )
}
