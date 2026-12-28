use crate::parser::{ParsedItem, ParsedModifier};

use super::models::{CraftingModTier, ModSide};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemPoolClass {
    BodyArmour,
    Helmet,
    Gloves,
    Boots,
    Shield,
    Focus,
    Bow,
    Crossbow,
    Trap,
    MartialMelee,
    Wand,
    Staff,
    Sceptre,
    Ring,
    Amulet,
    Belt,
    Quiver,
    Jewel,
    Unknown,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DefenceProfile {
    pub has_armour: bool,
    pub has_evasion: bool,
    pub has_es: bool,
}

impl DefenceProfile {
    pub fn from_item(item: &ParsedItem) -> Self {
        let mut p = Self {
            has_armour: item.defences.armour.unwrap_or(0) > 0,
            has_evasion: item.defences.evasion.unwrap_or(0) > 0,
            has_es: item.defences.energy_shield.unwrap_or(0) > 0,
        };
        if !p.has_armour && !p.has_evasion && !p.has_es {
            let base = item.base_type.to_ascii_lowercase();
            if base.contains("robe")
                || base.contains("vestment")
                || base.contains("mantle")
                || base.contains("circlet")
                || base.contains("tiara")
                || base.contains("slippers")
                || base.contains("sandals")
                || base.contains("wraps")
                || base.contains("focus")
            {
                p.has_es = true;
            }
            if base.contains("plate")
                || base.contains("cuirass")
                || base.contains("greaves")
                || base.contains("gauntlets")
                || base.contains("helm")
                || base.contains("tower shield")
            {
                p.has_armour = true;
            }
            if base.contains("jacket")
                || base.contains("coat")
                || base.contains("garb")
                || base.contains("boots")
                || base.contains("bracers")
                || base.contains("hood")
                || base.contains("buckler")
            {
                p.has_evasion = true;
            }
        }
        p
    }

    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        if self.has_armour {
            parts.push("Armour");
        }
        if self.has_evasion {
            parts.push("Evasion");
        }
        if self.has_es {
            parts.push("Energy Shield");
        }
        if parts.is_empty() {
            "Non-Defence".to_string()
        } else {
            parts.join(" / ")
        }
    }
}

#[derive(Debug, Clone)]
pub struct ModGroupDef {
    pub id: String,
    pub side: ModSide,
    pub label: String,
    pub stat_template: String,
    pub match_needles: Vec<String>,
    pub exclude_needles: Vec<String>,
    pub tags: Vec<String>,
    pub essence_name: Option<String>,
    pub greater_essence_name: Option<String>,
    pub tiers: Vec<CraftingModTier>,
    pub base_desirability: u8,
    pub is_desecrated: bool,
}

pub fn classify_item_pool(item: &ParsedItem) -> ItemPoolClass {
    let cls = item.item_class.trim().to_ascii_lowercase();
    match cls.as_str() {
        "body armours" => ItemPoolClass::BodyArmour,
        "helmets" => ItemPoolClass::Helmet,
        "gloves" => ItemPoolClass::Gloves,
        "boots" => ItemPoolClass::Boots,
        "shields" | "bucklers" => ItemPoolClass::Shield,
        "foci" | "focus" => ItemPoolClass::Focus,
        "bows" => ItemPoolClass::Bow,
        "crossbows" => ItemPoolClass::Crossbow,
        "traps" | "trap" => ItemPoolClass::Trap,
        "wands" => ItemPoolClass::Wand,
        "staves" => ItemPoolClass::Staff,
        "sceptres" => ItemPoolClass::Sceptre,
        "rings" => ItemPoolClass::Ring,
        "amulets" => ItemPoolClass::Amulet,
        "belts" => ItemPoolClass::Belt,
        "quivers" => ItemPoolClass::Quiver,
        "jewels" => ItemPoolClass::Jewel,
        _ if cls.contains("mace")
            || cls.contains("sword")
            || cls.contains("axe")
            || cls.contains("quartersta")
            || cls.contains("warsta")
            || cls.contains("spear")
            || cls.contains("flail")
            || cls.contains("claw")
            || cls.contains("dagger") =>
        {
            ItemPoolClass::MartialMelee
        }
        _ => ItemPoolClass::Unknown,
    }
}

pub fn item_pool_class_label(c: ItemPoolClass) -> &'static str {
    match c {
        ItemPoolClass::BodyArmour => "Body Armour",
        ItemPoolClass::Helmet => "Helmet",
        ItemPoolClass::Gloves => "Gloves",
        ItemPoolClass::Boots => "Boots",
        ItemPoolClass::Shield => "Shield",
        ItemPoolClass::Focus => "Focus",
        ItemPoolClass::Bow => "Bow",
        ItemPoolClass::Crossbow => "Crossbow",
        ItemPoolClass::Trap => "Trap",
        ItemPoolClass::MartialMelee => "Martial Weapon",
        ItemPoolClass::Wand => "Wand",
        ItemPoolClass::Staff => "Staff",
        ItemPoolClass::Sceptre => "Sceptre",
        ItemPoolClass::Ring => "Ring",
        ItemPoolClass::Amulet => "Amulet",
        ItemPoolClass::Belt => "Belt",
        ItemPoolClass::Quiver => "Quiver",
        ItemPoolClass::Jewel => "Jewel",
        ItemPoolClass::Unknown => "Equipment",
    }
}

fn t(tier: u32, name: &str, min_ilvl: u32, weight: u32, roll_range: &str) -> CraftingModTier {
    CraftingModTier {
        tier,
        name: name.to_string(),
        min_ilvl,
        weight,
        roll_range: roll_range.to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
fn mg(
    id: &str,
    side: ModSide,
    label: &str,
    stat_template: &str,
    match_needles: &[&str],
    exclude_needles: &[&str],
    tags: &[&str],
    essence: Option<(&str, &str)>,
    base_desirability: u8,
    tiers: Vec<CraftingModTier>,
) -> ModGroupDef {
    ModGroupDef {
        id: id.to_string(),
        side,
        label: label.to_string(),
        stat_template: stat_template.to_string(),
        match_needles: match_needles.iter().map(|s| s.to_string()).collect(),
        exclude_needles: exclude_needles.iter().map(|s| s.to_string()).collect(),
        tags: tags.iter().map(|s| s.to_string()).collect(),
        essence_name: essence.map(|(e, _)| e.to_string()),
        greater_essence_name: essence.map(|(_, g)| g.to_string()),
        tiers,
        base_desirability,
        is_desecrated: false,
    }
}

fn mg_desecrated(
    id: &str,
    side: ModSide,
    label: &str,
    stat_template: &str,
    match_needles: &[&str],
    tags: &[&str],
    base_desirability: u8,
    tiers: Vec<CraftingModTier>,
) -> ModGroupDef {
    ModGroupDef {
        id: id.to_string(),
        side,
        label: label.to_string(),
        stat_template: stat_template.to_string(),
        match_needles: match_needles.iter().map(|s| s.to_string()).collect(),
        exclude_needles: Vec::new(),
        tags: tags.iter().map(|s| s.to_string()).collect(),
        essence_name: None,
        greater_essence_name: None,
        tiers,
        base_desirability,
        is_desecrated: true,
    }
}

pub fn desecrated_bone_for_class(class: ItemPoolClass) -> &'static str {
    match class {
        ItemPoolClass::Bow
        | ItemPoolClass::Crossbow
        | ItemPoolClass::Trap
        | ItemPoolClass::MartialMelee
        | ItemPoolClass::Wand
        | ItemPoolClass::Staff
        | ItemPoolClass::Sceptre => "Preserved Jawbone",
        ItemPoolClass::BodyArmour
        | ItemPoolClass::Helmet
        | ItemPoolClass::Gloves
        | ItemPoolClass::Boots
        | ItemPoolClass::Shield
        | ItemPoolClass::Focus => "Preserved Rib",
        ItemPoolClass::Ring
        | ItemPoolClass::Amulet
        | ItemPoolClass::Belt
        | ItemPoolClass::Quiver => "Preserved Collarbone",
        ItemPoolClass::Jewel => "Preserved Cranium",
        ItemPoolClass::Unknown => "Preserved Rib",
    }
}

const ESS_LIFE: Option<(&str, &str)> = Some(("Essence of the Body", "Greater Essence of the Body"));
const ESS_MANA: Option<(&str, &str)> = Some(("Essence of the Mind", "Greater Essence of the Mind"));
const ESS_DEF: Option<(&str, &str)> = Some(("Essence of Enhancement", "Greater Essence of Enhancement"));
const ESS_PHYS: Option<(&str, &str)> = Some(("Essence of Torment", "Greater Essence of Torment"));
const ESS_FIRE: Option<(&str, &str)> = Some(("Essence of Flames", "Greater Essence of Flames"));
const ESS_COLD: Option<(&str, &str)> = Some(("Essence of Ice", "Greater Essence of Ice"));
const ESS_LIGHT: Option<(&str, &str)> = Some(("Essence of Electricity", "Greater Essence of Electricity"));
const ESS_CHAOS: Option<(&str, &str)> = Some(("Essence of Ruin", "Greater Essence of Ruin"));
const ESS_SPEED: Option<(&str, &str)> = Some(("Essence of Speed", "Greater Essence of Speed"));
const ESS_ATTR: Option<(&str, &str)> = Some(("Essence of the Infinite", "Greater Essence of the Infinite"));
const ESS_CASTER: Option<(&str, &str)> = Some(("Essence of Sorcery", "Greater Essence of Sorcery"));
const ESS_ATTACK: Option<(&str, &str)> = Some(("Essence of Battle", "Greater Essence of Battle"));
const ESS_CRIT: Option<(&str, &str)> = Some(("Essence of Seeking", "Greater Essence of Seeking"));

fn common_res_suffixes(out: &mut Vec<ModGroupDef>) {
    out.push(mg(
        "fire_res",
        ModSide::Suffix,
        "Fire Resistance",
        "+#% to Fire Resistance",
        &["to fire resistance"],
        &[],
        &["elemental", "fire", "resistance"],
        ESS_FIRE,
        82,
        vec![
            t(1, "of the Inferno", 82, 500, "41-45%"),
            t(2, "of the Volcano", 72, 1000, "36-40%"),
            t(3, "of the Magma", 60, 1000, "31-35%"),
            t(4, "of the Furnace", 48, 1000, "26-30%"),
            t(5, "of the Kiln", 36, 1000, "21-25%"),
            t(6, "of the Hearth", 24, 1000, "16-20%"),
            t(7, "of the Ember", 12, 1000, "11-15%"),
            t(8, "of the Whelp", 1, 1000, "6-10%"),
        ],
    ));
    out.push(mg(
        "cold_res",
        ModSide::Suffix,
        "Cold Resistance",
        "+#% to Cold Resistance",
        &["to cold resistance"],
        &[],
        &["elemental", "cold", "resistance"],
        ESS_COLD,
        82,
        vec![
            t(1, "of the Glacier", 82, 500, "41-45%"),
            t(2, "of the Polar", 72, 1000, "36-40%"),
            t(3, "of the Ice", 60, 1000, "31-35%"),
            t(4, "of the Yeti", 48, 1000, "26-30%"),
            t(5, "of the Penguin", 36, 1000, "21-25%"),
            t(6, "of the Walrus", 24, 1000, "16-20%"),
            t(7, "of the Seal", 12, 1000, "11-15%"),
            t(8, "of the Inuit", 1, 1000, "6-10%"),
        ],
    ));
    out.push(mg(
        "lightning_res",
        ModSide::Suffix,
        "Lightning Resistance",
        "+#% to Lightning Resistance",
        &["to lightning resistance"],
        &[],
        &["elemental", "lightning", "resistance"],
        ESS_LIGHT,
        82,
        vec![
            t(1, "of the Tempest", 82, 500, "41-45%"),
            t(2, "of the Maelstrom", 72, 1000, "36-40%"),
            t(3, "of the Discharge", 60, 1000, "31-35%"),
            t(4, "of the Storm", 48, 1000, "26-30%"),
            t(5, "of the Thunderhead", 36, 1000, "21-25%"),
            t(6, "of the Squall", 24, 1000, "16-20%"),
            t(7, "of the Cloud", 12, 1000, "11-15%"),
            t(8, "of the Spark", 1, 1000, "6-10%"),
        ],
    ));
    out.push(mg(
        "chaos_res",
        ModSide::Suffix,
        "Chaos Resistance",
        "+#% to Chaos Resistance",
        &["to chaos resistance"],
        &[],
        &["chaos", "resistance"],
        ESS_CHAOS,
        90,
        vec![
            t(1, "of Bameth", 81, 250, "23-27%"),
            t(2, "of Exile", 68, 400, "18-22%"),
            t(3, "of Expulsion", 52, 500, "14-17%"),
            t(4, "of Eviction", 36, 500, "10-13%"),
            t(5, "of the Lost", 16, 500, "7-9%"),
        ],
    ));
}

fn common_attr_suffixes(out: &mut Vec<ModGroupDef>) {
    out.push(mg(
        "strength",
        ModSide::Suffix,
        "Strength",
        "+# to Strength",
        &["+# to strength"],
        &["and"],
        &["attribute"],
        ESS_ATTR,
        74,
        vec![
            t(1, "of the Gods", 82, 500, "30-33"),
            t(2, "of the Titan", 70, 800, "26-29"),
            t(3, "of the Leviathan", 56, 1000, "21-25"),
            t(4, "of the Goliath", 42, 1000, "17-20"),
            t(5, "of the Gorilla", 28, 1000, "13-16"),
            t(6, "of the Bear", 14, 1000, "9-12"),
            t(7, "of the Brute", 1, 1000, "5-8"),
        ],
    ));
    out.push(mg(
        "dexterity",
        ModSide::Suffix,
        "Dexterity",
        "+# to Dexterity",
        &["+# to dexterity"],
        &["and"],
        &["attribute"],
        ESS_ATTR,
        74,
        vec![
            t(1, "of the Wind", 82, 500, "30-33"),
            t(2, "of the Phantom", 70, 800, "26-29"),
            t(3, "of the Jaguar", 56, 1000, "21-25"),
            t(4, "of the Panther", 42, 1000, "17-20"),
            t(5, "of the Falcon", 28, 1000, "13-16"),
            t(6, "of the Fox", 14, 1000, "9-12"),
            t(7, "of the Mongoose", 1, 1000, "5-8"),
        ],
    ));
    out.push(mg(
        "intelligence",
        ModSide::Suffix,
        "Intelligence",
        "+# to Intelligence",
        &["+# to intelligence"],
        &["and"],
        &["attribute"],
        ESS_ATTR,
        74,
        vec![
            t(1, "of the Genius", 82, 500, "30-33"),
            t(2, "of the Virtuoso", 70, 800, "26-29"),
            t(3, "of the Savant", 56, 1000, "21-25"),
            t(4, "of the Sage", 42, 1000, "17-20"),
            t(5, "of the Philosopher", 28, 1000, "13-16"),
            t(6, "of the Prodigy", 14, 1000, "9-12"),
            t(7, "of the Pupil", 1, 1000, "5-8"),
        ],
    ));
}

fn add_defence_prefixes(out: &mut Vec<ModGroupDef>, def: DefenceProfile, is_chest: bool) {
    if def.has_es {
        out.push(mg(
            "flat_es",
            ModSide::Prefix,
            "Flat Energy Shield",
            "+# to maximum Energy Shield",
            &["to maximum energy shield"],
            &["increased"],
            &["defence", "energy_shield"],
            ESS_DEF,
            92,
            vec![
                t(1, "Resplendent", 81, 400, if is_chest { "95-120" } else { "58-72" }),
                t(2, "Incandescent", 69, 700, if is_chest { "75-94" } else { "45-57" }),
                t(3, "Scintillating", 56, 1000, if is_chest { "58-74" } else { "34-44" }),
                t(4, "Blazing", 42, 1000, if is_chest { "42-57" } else { "24-33" }),
                t(5, "Dazzling", 26, 1000, if is_chest { "27-41" } else { "15-23" }),
                t(6, "Glittering", 1, 1000, if is_chest { "12-26" } else { "7-14" }),
            ],
        ));
        out.push(mg(
            "inc_es",
            ModSide::Prefix,
            "% Energy Shield",
            "#% increased Energy Shield",
            &["increased energy shield"],
            &["stun", "recharge", "maximum life"],
            &["defence", "energy_shield"],
            ESS_DEF,
            94,
            vec![
                t(1, "Unfaltering", 82, 400, "101-110%"),
                t(2, "Unassailable", 72, 700, "83-100%"),
                t(3, "Indomitable", 60, 1000, "68-82%"),
                t(4, "Dauntless", 46, 1000, "51-67%"),
                t(5, "Fearless", 30, 1000, "34-50%"),
                t(6, "Stout", 1, 1000, "15-33%"),
            ],
        ));
        out.push(mg(
            "hybrid_es_life",
            ModSide::Prefix,
            "Hybrid % ES & Life",
            "#% increased Energy Shield / +# to maximum Life",
            &["increased energy shield"],
            &[],
            &["defence", "energy_shield", "life"],
            ESS_DEF,
            80,
            vec![
                t(1, "Seraphim's", 78, 500, "39-44% ES / +28-35 Life"),
                t(2, "Djinn's", 64, 800, "31-38% ES / +22-27 Life"),
                t(3, "Naga's", 48, 1000, "23-30% ES / +16-21 Life"),
                t(4, "Pixie's", 24, 1000, "14-22% ES / +10-15 Life"),
            ],
        ));
    }
    if def.has_evasion {
        out.push(mg(
            "flat_evasion",
            ModSide::Prefix,
            "Flat Evasion Rating",
            "+# to Evasion Rating",
            &["to evasion rating"],
            &["increased"],
            &["defence", "evasion"],
            ESS_DEF,
            84,
            vec![
                t(1, "Vaporous", 81, 450, if is_chest { "280-350" } else { "120-160" }),
                t(2, "Phantasmal", 68, 750, if is_chest { "210-279" } else { "90-119" }),
                t(3, "Mist-born", 54, 1000, if is_chest { "150-209" } else { "65-89" }),
                t(4, "Fleet", 36, 1000, if is_chest { "95-149" } else { "40-64" }),
                t(5, "Agile", 1, 1000, if is_chest { "35-94" } else { "15-39" }),
            ],
        ));
        out.push(mg(
            "inc_evasion",
            ModSide::Prefix,
            "% Evasion Rating",
            "#% increased Evasion Rating",
            &["increased evasion rating"],
            &["stun"],
            &["defence", "evasion"],
            ESS_DEF,
            86,
            vec![
                t(1, "Mirage's", 82, 400, "101-110%"),
                t(2, "Nightmare's", 70, 700, "83-100%"),
                t(3, "Spectre's", 56, 1000, "65-82%"),
                t(4, "Wraith's", 40, 1000, "46-64%"),
                t(5, "Ghost's", 1, 1000, "20-45%"),
            ],
        ));
    }
    if def.has_armour {
        out.push(mg(
            "flat_armour",
            ModSide::Prefix,
            "Flat Armour",
            "+# to Armour",
            &["to armour"],
            &["increased"],
            &["defence", "armour"],
            ESS_DEF,
            80,
            vec![
                t(1, "Carapaced", 81, 450, if is_chest { "280-350" } else { "120-160" }),
                t(2, "Plated", 68, 750, if is_chest { "210-279" } else { "90-119" }),
                t(3, "Fortified", 54, 1000, if is_chest { "150-209" } else { "65-89" }),
                t(4, "Ribbed", 36, 1000, if is_chest { "95-149" } else { "40-64" }),
                t(5, "Lacquered", 1, 1000, if is_chest { "35-94" } else { "15-39" }),
            ],
        ));
        out.push(mg(
            "inc_armour",
            ModSide::Prefix,
            "% Armour",
            "#% increased Armour",
            &["increased armour"],
            &["stun"],
            &["defence", "armour"],
            ESS_DEF,
            82,
            vec![
                t(1, "Impenetrable", 82, 400, "101-110%"),
                t(2, "Impervious", 70, 700, "83-100%"),
                t(3, "Impregnable", 56, 1000, "65-82%"),
                t(4, "Reinforced", 40, 1000, "46-64%"),
                t(5, "Thickened", 1, 1000, "20-45%"),
            ],
        ));
    }
}

fn add_life_prefix(out: &mut Vec<ModGroupDef>, is_chest: bool, is_jewellery: bool) {
    out.push(mg(
        "max_life",
        ModSide::Prefix,
        "Maximum Life",
        "+# to maximum Life",
        &["to maximum life"],
        &["increased", "energy shield"],
        &["life"],
        ESS_LIFE,
        90,
        vec![
            t(1, "Prime", 82, 500, if is_chest { "160-179" } else if is_jewellery { "100-119" } else { "120-139" }),
            t(2, "Rapturous", 72, 800, if is_chest { "140-159" } else if is_jewellery { "85-99" } else { "100-119" }),
            t(3, "Vigorous", 60, 1000, if is_chest { "120-139" } else if is_jewellery { "70-84" } else { "85-99" }),
            t(4, "Fecund", 46, 1000, if is_chest { "100-119" } else if is_jewellery { "55-69" } else { "65-84" }),
            t(5, "Athlete's", 32, 1000, if is_chest { "75-99" } else if is_jewellery { "40-54" } else { "45-64" }),
            t(6, "Virile", 18, 1000, if is_chest { "50-74" } else if is_jewellery { "25-39" } else { "28-44" }),
            t(7, "Hale", 1, 1000, if is_chest { "25-49" } else { "10-27" }),
        ],
    ));
}

fn add_mana_prefix(out: &mut Vec<ModGroupDef>) {
    out.push(mg(
        "max_mana",
        ModSide::Prefix,
        "Maximum Mana",
        "+# to maximum Mana",
        &["to maximum mana"],
        &["increased"],
        &["mana"],
        ESS_MANA,
        70,
        vec![
            t(1, "Zaffre", 81, 500, "140-169"),
            t(2, "Blue", 68, 800, "115-139"),
            t(3, "Cobalt", 54, 1000, "90-114"),
            t(4, "Cerulean", 40, 1000, "65-89"),
            t(5, "Sapphire", 22, 1000, "40-64"),
            t(6, "Beryl", 1, 1000, "15-39"),
        ],
    ));
}

fn add_armour_filler_suffixes(out: &mut Vec<ModGroupDef>) {
    out.push(mg(
        "life_regen",
        ModSide::Suffix,
        "Life Regeneration",
        "# Life Regeneration per second",
        &["life regeneration per second"],
        &[],
        &["life"],
        ESS_LIFE,
        25,
        vec![
            t(1, "of the Phoenix", 78, 500, "24-32"),
            t(2, "of the Troll", 60, 800, "16-23"),
            t(3, "of the Lizard", 36, 1000, "9-15"),
            t(4, "of the Newt", 1, 1000, "2-8"),
        ],
    ));
    out.push(mg(
        "stun_threshold",
        ModSide::Suffix,
        "Stun Threshold",
        "+# to Stun Threshold",
        &["stun threshold"],
        &[],
        &["defence"],
        ESS_DEF,
        22,
        vec![
            t(1, "of Steadiness", 72, 600, "140-180"),
            t(2, "of Balance", 45, 900, "80-139"),
            t(3, "of Poise", 1, 1000, "30-79"),
        ],
    ));
    out.push(mg(
        "thorns",
        ModSide::Prefix,
        "Physical Thorns Damage",
        "# to # Physical Thorns damage",
        &["thorns damage"],
        &[],
        &["physical"],
        ESS_PHYS,
        15,
        vec![
            t(1, "Barbed", 74, 500, "35-55"),
            t(2, "Spiked", 45, 800, "18-34"),
            t(3, "Thorny", 1, 1000, "4-17"),
        ],
    ));
    out.push(mg(
        "reduced_attr_req",
        ModSide::Suffix,
        "Reduced Attribute Requirements",
        "#% reduced Attribute Requirements",
        &["attribute requirements"],
        &[],
        &["attribute"],
        None,
        15,
        vec![
            t(1, "of Ease", 60, 500, "25-32%"),
            t(2, "of the Worthy", 1, 700, "12-24%"),
        ],
    ));
}

fn build_martial_weapon_pool(class: ItemPoolClass) -> Vec<ModGroupDef> {
    let mut out = Vec::new();
    let is_bow = class == ItemPoolClass::Bow;
    let is_xbow = class == ItemPoolClass::Crossbow;
    let is_trap = class == ItemPoolClass::Trap;

    out.push(mg(
        "inc_phys_dmg",
        ModSide::Prefix,
        "% Increased Physical Damage",
        "#% increased Physical Damage",
        &["#% increased physical damage"],
        &["accuracy"],
        &["physical", "damage", "attack"],
        ESS_PHYS,
        96,
        vec![
            t(1, "Merciless", 82, 150, "170-179%"),
            t(2, "Tyrannical", 73, 300, "155-169%"),
            t(3, "Cruel", 60, 600, "135-154%"),
            t(4, "Bloodthirsty", 46, 900, "110-134%"),
            t(5, "Vicious", 32, 1000, "85-109%"),
            t(6, "Wicked", 18, 1000, "65-84%"),
            t(7, "Heavy", 1, 1000, "40-64%"),
        ],
    ));
    out.push(mg(
        "flat_phys_dmg",
        ModSide::Prefix,
        "Flat Physical Damage",
        "Adds # to # Physical Damage",
        &["adds # to # physical damage"],
        &["attacks"],
        &["physical", "damage", "attack"],
        ESS_PHYS,
        95,
        vec![
            t(1, "Flaring", 81, 250, "34-47 to 68-86"),
            t(2, "Tempered", 70, 500, "27-37 to 55-70"),
            t(3, "Razor-sharp", 56, 800, "21-29 to 43-56"),
            t(4, "Annealed", 42, 1000, "16-22 to 32-42"),
            t(5, "Gleaming", 26, 1000, "11-15 to 22-29"),
            t(6, "Glinting", 1, 1000, "4-9 to 10-18"),
        ],
    ));
    out.push(mg(
        "hybrid_phys_acc",
        ModSide::Prefix,
        "Hybrid % Physical & Accuracy",
        "#% increased Physical Damage / +# to Accuracy Rating",
        &["increased physical damage", "accuracy"],
        &[],
        &["physical", "damage", "attack"],
        ESS_PHYS,
        88,
        vec![
            t(1, "Dictator's", 82, 150, "75-79% Phys / +175-200 Acc"),
            t(2, "Emperor's", 73, 300, "65-74% Phys / +135-174 Acc"),
            t(3, "Conqueror's", 60, 600, "55-64% Phys / +100-134 Acc"),
            t(4, "Champion's", 44, 900, "45-54% Phys / +70-99 Acc"),
            t(5, "Hero's", 22, 1000, "30-44% Phys / +40-69 Acc"),
        ],
    ));
    out.push(mg(
        "flat_light_dmg",
        ModSide::Prefix,
        "Flat Lightning Damage",
        "Adds # to # Lightning Damage",
        &["adds # to # lightning damage"],
        &[],
        &["elemental", "lightning", "damage", "attack"],
        ESS_LIGHT,
        85,
        vec![
            t(1, "Vapourising", 81, 300, "10-18 to 165-225"),
            t(2, "Electrocuting", 70, 600, "8-14 to 130-175"),
            t(3, "Discharging", 56, 900, "6-10 to 95-130"),
            t(4, "Shocking", 38, 1000, "4-8 to 60-90"),
            t(5, "Crackling", 1, 1000, "1-4 to 20-45"),
        ],
    ));
    out.push(mg(
        "flat_cold_dmg",
        ModSide::Prefix,
        "Flat Cold Damage",
        "Adds # to # Cold Damage",
        &["adds # to # cold damage"],
        &[],
        &["elemental", "cold", "damage", "attack"],
        ESS_COLD,
        84,
        vec![
            t(1, "Carbonising", 81, 300, "52-74 to 92-125"),
            t(2, "Cryogenic", 70, 600, "40-58 to 72-96"),
            t(3, "Glaciated", 56, 900, "29-42 to 52-70"),
            t(4, "Polar", 38, 1000, "18-28 to 34-48"),
            t(5, "Frosted", 1, 1000, "6-14 to 14-26"),
        ],
    ));
    out.push(mg(
        "flat_fire_dmg",
        ModSide::Prefix,
        "Flat Fire Damage",
        "Adds # to # Fire Damage",
        &["adds # to # fire damage"],
        &[],
        &["elemental", "fire", "damage", "attack"],
        ESS_FIRE,
        84,
        vec![
            t(1, "Incinerating", 81, 300, "60-85 to 105-145"),
            t(2, "Cremating", 70, 600, "46-65 to 82-110"),
            t(3, "Blasting", 56, 900, "34-48 to 60-80"),
            t(4, "Flaming", 38, 1000, "20-32 to 38-55"),
            t(5, "Heated", 1, 1000, "7-15 to 15-28"),
        ],
    ));
    out.push(mg(
        "inc_ele_attacks",
        ModSide::Prefix,
        "% Elemental Damage with Attacks",
        "#% increased Elemental Damage with Attacks",
        &["elemental damage with attacks"],
        &[],
        &["elemental", "damage", "attack"],
        ESS_ATTACK,
        86,
        vec![
            t(1, "Unleashed", 82, 300, "85-100%"),
            t(2, "Overpowering", 70, 600, "65-84%"),
            t(3, "Devastating", 54, 900, "45-64%"),
            t(4, "Fierce", 30, 1000, "25-44%"),
        ],
    ));
    out.push(mg(
        "attack_speed",
        ModSide::Suffix,
        "Attack Speed",
        "#% increased Attack Speed",
        &["increased attack speed"],
        &[],
        &["speed", "attack"],
        ESS_SPEED,
        94,
        vec![
            t(1, "of Celebration", 82, 400, "23-25%"),
            t(2, "of Infamy", 70, 700, "19-22%"),
            t(3, "of Fame", 56, 1000, "15-18%"),
            t(4, "of Acclaim", 40, 1000, "11-14%"),
            t(5, "of Renown", 18, 1000, "7-10%"),
        ],
    ));
    out.push(mg(
        "weapon_crit_chance",
        ModSide::Suffix,
        "Critical Hit Chance",
        "+#% to Critical Hit Chance",
        &["critical hit chance"],
        &["spell"],
        &["critical", "attack"],
        ESS_CRIT,
        92,
        vec![
            t(1, "of Incision", 81, 400, "+4.2-5.0%"),
            t(2, "of Penetrating", 68, 700, "+3.3-4.1%"),
            t(3, "of Piercing", 52, 1000, "+2.4-3.2%"),
            t(4, "of Puncturing", 32, 1000, "+1.5-2.3%"),
            t(5, "of Needling", 1, 1000, "+0.7-1.4%"),
        ],
    ));
    out.push(mg(
        "weapon_crit_dmg",
        ModSide::Suffix,
        "Critical Damage Bonus",
        "+#% to Critical Damage Bonus",
        &["critical damage bonus"],
        &["spell"],
        &["critical", "damage"],
        ESS_CRIT,
        90,
        vec![
            t(1, "of Destruction", 81, 400, "+35-42%"),
            t(2, "of Ferocity", 68, 700, "+27-34%"),
            t(3, "of Fury", 52, 1000, "+20-26%"),
            t(4, "of Rage", 32, 1000, "+13-19%"),
        ],
    ));
    if is_trap {
        out.push(mg(
            "plus_skill_levels_trap",
            ModSide::Suffix,
            "+Level of Trap Skills",
            "+# to Level of all Trap Skills",
            &["to level of all trap skills"],
            &[],
            &["gem", "trap"],
            ESS_ATTACK,
            96,
            vec![
                t(1, "of Pyrotechnics", 81, 200, "+5"),
                t(2, "of Detonation", 55, 450, "+4"),
                t(3, "of Sabotage", 36, 750, "+3"),
                t(4, "of Shrapnel", 18, 900, "+2"),
            ],
        ));
    } else {
        out.push(mg(
            "plus_skill_levels_martial",
            ModSide::Suffix,
            if is_bow || is_xbow {
                "+Level of Projectile Skills"
            } else {
                "+Level of Melee Skills"
            },
            if is_bow || is_xbow {
                "+# to Level of all Projectile Skills"
            } else {
                "+# to Level of all Melee Skills"
            },
            &["to level of all projectile skills", "to level of all melee skills", "to level of all attack skills"],
            &[],
            &["gem", "attack"],
            ESS_ATTACK,
            95,
            vec![
                t(1, "of the Grandmaster", 81, 200, "+4-5"),
                t(2, "of the Master", 68, 450, "+3"),
                t(3, "of the Adept", 48, 750, "+2"),
                t(4, "of the Initiate", 18, 900, "+1"),
            ],
        ));
    }
    if is_bow {
        out.push(mg(
            "additional_arrows",
            ModSide::Suffix,
            "Additional Arrows",
            "Bow Attacks fire # additional Arrows",
            &["additional arrow"],
            &[],
            &["attack"],
            None,
            98,
            vec![
                t(1, "of the Many", 82, 100, "+2 Arrows"),
                t(2, "of Splintering", 65, 250, "+1 Arrow"),
            ],
        ));
    }
    out.push(mg(
        "life_leech",
        ModSide::Suffix,
        "Physical Damage Leeched as Life",
        "Leeches #% of Physical Damage as Life",
        &["leeches #% of physical damage as life"],
        &[],
        &["physical", "life", "attack"],
        ESS_PHYS,
        52,
        vec![
            t(1, "of the Vampire", 72, 600, "6-8%"),
            t(2, "of the Lamprey", 44, 900, "4-5%"),
            t(3, "of the Leech", 1, 1000, "2-3%"),
        ],
    ));
    out.push(mg(
        "life_on_kill",
        ModSide::Suffix,
        "Life Gained on Kill",
        "Gain # Life per Enemy Killed",
        &["per enemy killed"],
        &[],
        &["life"],
        ESS_LIFE,
        24,
        vec![
            t(1, "of Triumph", 70, 600, "30-45"),
            t(2, "of Victory", 40, 900, "15-29"),
            t(3, "of Success", 1, 1000, "4-14"),
        ],
    ));
    out.push(mg(
        "reduced_attr_req",
        ModSide::Suffix,
        "Reduced Attribute Requirements",
        "#% reduced Attribute Requirements",
        &["attribute requirements"],
        &[],
        &["attribute"],
        None,
        15,
        vec![
            t(1, "of Ease", 60, 500, "25-32%"),
            t(2, "of the Worthy", 1, 700, "12-24%"),
        ],
    ));

    out.push(mg_desecrated(
        "desecrated_extra_chaos",
        ModSide::Prefix,
        "Desecrated: Gain % Damage as Extra Chaos",
        "Gain #% of Damage as Extra Chaos Damage",
        &["as extra chaos damage"],
        &["desecrated", "chaos", "damage"],
        96,
        vec![
            t(1, "Abyssal", 80, 300, "18-24%"),
            t(2, "Kurgal's", 64, 600, "12-17%"),
            t(3, "Amanamu's", 40, 900, "7-11%"),
        ],
    ));
    out.push(mg_desecrated(
        "desecrated_onslaught_kill",
        ModSide::Suffix,
        "Desecrated: Onslaught & Attack/Crit Scaling",
        "#% chance to gain Onslaught on Kill / +#% Critical Damage Bonus",
        &["onslaught on kill"],
        &["desecrated", "speed", "attack"],
        93,
        vec![
            t(1, "of the Abyss", 80, 350, "20% Onslaught / +25% Crit"),
            t(2, "of Ulaman", 60, 700, "12% Onslaught / +16% Crit"),
        ],
    ));

    out
}

fn build_caster_weapon_pool(class: ItemPoolClass) -> Vec<ModGroupDef> {
    let mut out = Vec::new();
    let is_sceptre = class == ItemPoolClass::Sceptre;

    if is_sceptre {
        // Sceptres in PoE 2 are Spirit / Minion / Presence aura weapons — they cannot roll
        // direct self Spell Damage, Gain % Extra Elemental, self Cast Speed, or self Spell Crit.
        out.push(mg(
            "spirit_pct",
            ModSide::Prefix,
            "% Increased Spirit",
            "#% increased Spirit",
            &["increased spirit"],
            &[],
            &["spirit"],
            None,
            98,
            vec![
                t(1, "Ascendant", 80, 300, "51-60%"),
                t(2, "Transcendent", 64, 600, "38-50%"),
                t(3, "Elevated", 42, 900, "25-37%"),
                t(4, "Inspired", 1, 1000, "12-24%"),
            ],
        ));
        out.push(mg(
            "plus_spell_skills",
            ModSide::Prefix,
            "+Level of Minion Skills",
            "+# to Level of all Minion Skills",
            &["to level of all minion skills"],
            &[],
            &["gem", "minion"],
            None,
            99,
            vec![
                t(1, "Slavedriver's", 78, 180, "+4"),
                t(2, "Overseer's", 55, 400, "+3"),
                t(3, "Despot's", 25, 700, "+2"),
                t(4, "Taskmaster's", 2, 900, "+1"),
            ],
        ));
        out.push(mg(
            "allies_damage",
            ModSide::Prefix,
            "Allies Deal Increased Damage",
            "Allies in your Presence deal #% increased Damage",
            &["allies in your presence deal"],
            &[],
            &["minion", "damage"],
            None,
            94,
            vec![
                t(1, "Commander's", 80, 350, "55-68%"),
                t(2, "Captain's", 62, 700, "40-54%"),
                t(3, "Sergeant's", 36, 1000, "24-39%"),
            ],
        ));
        add_mana_prefix(&mut out);

        out.push(mg(
            "allies_attack_cast_speed",
            ModSide::Suffix,
            "Allies Attack / Cast Speed",
            "Allies in your Presence have #% increased Attack and Cast Speed",
            &[
                "allies in your presence have #% increased attack speed",
                "allies in your presence have #% increased cast speed",
                "allies in your presence have #% increased attack and cast speed",
            ],
            &[],
            &["minion", "speed"],
            ESS_SPEED,
            93,
            vec![
                t(1, "of Sortilege", 56, 450, "17-20%"),
                t(2, "of Expertise", 36, 750, "13-16%"),
                t(3, "of Nimbleness", 21, 1000, "9-12%"),
                t(4, "of Talent", 6, 1000, "5-8%"),
            ],
        ));
        out.push(mg(
            "allies_crit_chance",
            ModSide::Suffix,
            "Allies Critical Hit Chance",
            "Allies in your Presence have #% increased Critical Hit Chance",
            &["allies in your presence have #% increased critical"],
            &[],
            &["minion", "critical"],
            ESS_CRIT,
            88,
            vec![
                t(1, "of Precision", 78, 450, "35-45%"),
                t(2, "of Accuracy", 56, 750, "24-34%"),
                t(3, "of Focus", 30, 1000, "14-23%"),
            ],
        ));
        out.push(mg(
            "allies_crit_dmg",
            ModSide::Suffix,
            "Allies Critical Damage Bonus",
            "Allies in your Presence have +#% to Critical Damage Bonus",
            &["allies in your presence have +#% to critical damage bonus"],
            &[],
            &["minion", "critical"],
            ESS_CRIT,
            86,
            vec![
                t(1, "of Destruction", 78, 450, "+30-38%"),
                t(2, "of Ferocity", 56, 750, "+20-29%"),
                t(3, "of Fury", 30, 1000, "+12-19%"),
            ],
        ));
        common_attr_suffixes(&mut out);
        return out;
    }

    out.push(mg(
        "spell_damage",
        ModSide::Prefix,
        "% Increased Spell Damage",
        "#% increased Spell Damage",
        &["increased spell damage"],
        &["mana"],
        &["caster", "damage"],
        ESS_CASTER,
        94,
        vec![
            t(1, "Runic", 82, 250, "95-109%"),
            t(2, "Glyphic", 70, 500, "78-94%"),
            t(3, "Incanter's", 56, 800, "60-77%"),
            t(4, "Occultist's", 40, 1000, "42-59%"),
            t(5, "Mage's", 1, 1000, "20-41%"),
        ],
    ));
    out.push(mg(
        "extra_ele_dmg",
        ModSide::Prefix,
        "Gain % Damage as Extra Elemental",
        "Gain #% of Damage as Extra Lightning/Cold/Fire Damage",
        &["gain #% of damage as extra"],
        &[],
        &["elemental", "caster", "damage"],
        ESS_LIGHT,
        92,
        vec![
            t(1, "Stormcaller's", 81, 300, "25-32%"),
            t(2, "Tempest's", 66, 600, "18-24%"),
            t(3, "Arcing", 46, 900, "12-17%"),
            t(4, "Sparking", 18, 1000, "6-11%"),
        ],
    ));
    out.push(mg(
        "ele_spell_dmg",
        ModSide::Prefix,
        "% Elemental Spell Damage",
        "#% increased Lightning/Cold/Fire Damage",
        &["increased lightning damage", "increased cold damage", "increased fire damage"],
        &[],
        &["elemental", "caster", "damage"],
        ESS_CASTER,
        88,
        vec![
            t(1, "Smiting", 81, 350, "85-99%"),
            t(2, "Fulminating", 68, 650, "66-84%"),
            t(3, "Crackling", 50, 900, "46-65%"),
            t(4, "Charging", 20, 1000, "22-45%"),
        ],
    ));
    add_mana_prefix(&mut out);

    out.push(mg(
        "plus_spell_skills",
        ModSide::Prefix,
        "+Level of Spell Skills",
        "+# to Level of all Spell / Elemental Spell Skills",
        &[
            "to level of all spell skills",
            "to level of all lightning spell skills",
            "to level of all cold spell skills",
            "to level of all fire spell skills",
            "to level of all chaos spell skills",
            "to level of all physical spell skills",
        ],
        &[],
        &["gem", "caster"],
        ESS_CASTER,
        99,
        vec![
            t(1, "Archmage's", 81, 180, "+4-5"),
            t(2, "Magus's", 68, 400, "+3"),
            t(3, "Wizard's", 46, 700, "+2"),
            t(4, "Apprentice's", 15, 900, "+1"),
        ],
    ));
    out.push(mg(
        "cast_speed",
        ModSide::Suffix,
        "Cast Speed",
        "#% increased Cast Speed",
        &["increased cast speed"],
        &[],
        &["speed", "caster"],
        ESS_SPEED,
        94,
        vec![
            t(1, "of Finesse", 82, 400, "26-30%"),
            t(2, "of Sortilege", 70, 700, "21-25%"),
            t(3, "of Prestidigitation", 54, 1000, "16-20%"),
            t(4, "of Legerdemain", 34, 1000, "11-15%"),
            t(5, "of Talent", 1, 1000, "6-10%"),
        ],
    ));
    out.push(mg(
        "spell_crit_chance",
        ModSide::Suffix,
        "Critical Hit Chance for Spells",
        "#% increased Critical Hit Chance for Spells",
        &["critical hit chance for spells"],
        &[],
        &["critical", "caster"],
        ESS_CRIT,
        88,
        vec![
            t(1, "of Ruin", 81, 450, "85-100%"),
            t(2, "of Unmaking", 66, 750, "65-84%"),
            t(3, "of Ravaging", 46, 1000, "45-64%"),
            t(4, "of Harm", 20, 1000, "25-44%"),
        ],
    ));
    out.push(mg(
        "spell_crit_dmg",
        ModSide::Suffix,
        "Critical Spell Damage Bonus",
        "#% increased Critical Damage Bonus for Spells",
        &["critical damage bonus for spells", "critical damage bonus"],
        &[],
        &["critical", "caster"],
        ESS_CRIT,
        88,
        vec![
            t(1, "of Destruction", 81, 450, "38-45%"),
            t(2, "of Ferocity", 66, 750, "29-37%"),
            t(3, "of Fury", 46, 1000, "20-28%"),
            t(4, "of Rage", 20, 1000, "12-19%"),
        ],
    ));
    out.push(mg(
        "mana_regen",
        ModSide::Suffix,
        "Mana Regeneration Rate",
        "#% increased Mana Regeneration Rate",
        &["mana regeneration rate"],
        &[],
        &["mana", "caster"],
        ESS_MANA,
        74,
        vec![
            t(1, "of the Wellspring", 78, 500, "55-68%"),
            t(2, "of the Fountain", 60, 800, "40-54%"),
            t(3, "of the Stream", 36, 1000, "25-39%"),
        ],
    ));
    common_attr_suffixes(&mut out);
    out.push(mg_desecrated(
        "desecrated_extra_chaos_spell",
        ModSide::Prefix,
        "Desecrated: Gain % Spell Damage as Extra Chaos",
        "Gain #% of Damage as Extra Chaos Damage",
        &["as extra chaos damage"],
        &["desecrated", "chaos", "caster", "damage"],
        96,
        vec![
            t(1, "Abyssal", 80, 300, "18-24%"),
            t(2, "Kurgal's", 64, 600, "12-17%"),
        ],
    ));
    out.push(mg_desecrated(
        "desecrated_unholy_might",
        ModSide::Suffix,
        "Desecrated: Cast Speed & Mana Cost Efficiency",
        "#% increased Cast Speed / #% reduced Mana Cost of Skills",
        &["reduced mana cost of skills"],
        &["desecrated", "caster", "speed"],
        94,
        vec![
            t(1, "of the Lich", 80, 350, "16-20% Cast / 10-14% Cost"),
            t(2, "of Amanamu", 60, 700, "11-15% Cast / 6-9% Cost"),
        ],
    ));

    out
}

pub fn build_mod_pool_for_item(item: &ParsedItem) -> Vec<ModGroupDef> {
    let class = classify_item_pool(item);
    let def = DefenceProfile::from_item(item);
    let mut out = Vec::new();

    match class {
        ItemPoolClass::BodyArmour => {
            add_life_prefix(&mut out, true, false);
            add_defence_prefixes(&mut out, def, true);
            out.push(mg(
                "spirit_flat",
                ModSide::Prefix,
                "Flat Spirit",
                "+# to Spirit",
                &["to spirit"],
                &["increased"],
                &["spirit"],
                None,
                95,
                vec![
                    t(1, "Soulful", 81, 300, "51-60"),
                    t(2, "Spiritual", 68, 550, "41-50"),
                    t(3, "Ethereal", 52, 800, "31-40"),
                    t(4, "Wisp's", 30, 1000, "20-30"),
                ],
            ));
            common_res_suffixes(&mut out);
            common_attr_suffixes(&mut out);
            add_armour_filler_suffixes(&mut out);
            out.push(mg_desecrated(
                "desecrated_life_as_es",
                ModSide::Prefix,
                "Desecrated: Gain % Maximum Life as Extra ES",
                "Gain #% of Maximum Life as Extra Maximum Energy Shield",
                &["maximum life as extra maximum energy shield"],
                &["desecrated", "life", "energy_shield", "defence"],
                97,
                vec![
                    t(1, "Abyssal", 80, 300, "11-15%"),
                    t(2, "Kurgal's", 64, 650, "7-10%"),
                ],
            ));
            out.push(mg_desecrated(
                "desecrated_max_res",
                ModSide::Suffix,
                "Desecrated: +Maximum Elemental Resistances",
                "+#% to all Maximum Elemental Resistances",
                &["to all maximum elemental resistances"],
                &["desecrated", "resistance", "defence"],
                98,
                vec![
                    t(1, "of the Abyss", 81, 250, "+2%"),
                    t(2, "of Ulaman", 65, 600, "+1%"),
                ],
            ));
        }
        ItemPoolClass::Boots => {
            out.push(mg(
                "movement_speed",
                ModSide::Prefix,
                "Movement Speed",
                "#% increased Movement Speed",
                &["increased movement speed"],
                &[],
                &["speed"],
                ESS_SPEED,
                99,
                vec![
                    t(1, "Hellion's", 82, 400, "35%"),
                    t(2, "Cheetah's", 65, 800, "30%"),
                    t(3, "Gazelle's", 50, 1000, "25%"),
                    t(4, "Stallion's", 30, 1000, "20%"),
                    t(5, "Runner's", 15, 1000, "15%"),
                    t(6, "Sprinter's", 1, 1000, "10%"),
                ],
            ));
            add_life_prefix(&mut out, false, false);
            add_mana_prefix(&mut out);
            add_defence_prefixes(&mut out, def, false);
            common_res_suffixes(&mut out);
            common_attr_suffixes(&mut out);
            add_armour_filler_suffixes(&mut out);
            out.push(mg_desecrated(
                "desecrated_ms_onslaught",
                ModSide::Prefix,
                "Desecrated: Movement Speed & Slow Potency Reduction",
                "#% increased Movement Speed / #% reduced Slowing Potency of Debuffs",
                &["reduced slowing potency"],
                &["desecrated", "speed"],
                95,
                vec![
                    t(1, "Abyssal", 80, 300, "25-30% MS / 25% Slow Red."),
                    t(2, "Ulaman's", 62, 650, "20-24% MS / 15% Slow Red."),
                ],
            ));
            out.push(mg_desecrated(
                "desecrated_socket_effect",
                ModSide::Suffix,
                "Desecrated: Increased Effect of Socketed Runes",
                "#% increased Effect of Socketed Items",
                &["increased effect of socketed"],
                &["desecrated", "utility"],
                94,
                vec![
                    t(1, "of the Abyss", 81, 300, "25-35%"),
                    t(2, "of Kurgal", 64, 650, "15-24%"),
                ],
            ));
        }
        ItemPoolClass::Gloves => {
            add_life_prefix(&mut out, false, false);
            add_mana_prefix(&mut out);
            add_defence_prefixes(&mut out, def, false);
            out.push(mg(
                "flat_phys_attacks",
                ModSide::Prefix,
                "Flat Physical Damage to Attacks",
                "Adds # to # Physical Damage to Attacks",
                &["adds # to # physical damage to attacks"],
                &[],
                &["physical", "damage", "attack"],
                ESS_PHYS,
                86,
                vec![
                    t(1, "Flaring", 80, 400, "14-19 to 25-32"),
                    t(2, "Tempered", 64, 700, "10-14 to 18-24"),
                    t(3, "Razor-sharp", 42, 1000, "6-9 to 12-17"),
                ],
            ));
            out.push(mg(
                "flat_ele_attacks",
                ModSide::Prefix,
                "Flat Elemental Damage to Attacks",
                "Adds # to # Fire/Cold/Lightning Damage to Attacks",
                &[
                    "adds # to # fire damage to attacks",
                    "adds # to # cold damage to attacks",
                    "adds # to # lightning damage to attacks",
                ],
                &[],
                &["elemental", "damage", "attack"],
                ESS_LIGHT,
                84,
                vec![
                    t(1, "Vapourising", 80, 450, "High Flat Elemental"),
                    t(2, "Shocking", 62, 750, "Mid-High Flat Elemental"),
                    t(3, "Crackling", 38, 1000, "Mid Flat Elemental"),
                ],
            ));
            out.push(mg(
                "attack_speed",
                ModSide::Suffix,
                "Attack Speed",
                "#% increased Attack Speed",
                &["increased attack speed"],
                &[],
                &["speed", "attack"],
                ESS_SPEED,
                92,
                vec![
                    t(1, "of Grandmastery", 81, 450, "14-16%"),
                    t(2, "of Mastery", 66, 750, "11-13%"),
                    t(3, "of Grandeur", 46, 1000, "8-10%"),
                    t(4, "of Skill", 20, 1000, "5-7%"),
                ],
            ));
            out.push(mg(
                "plus_melee_skills",
                ModSide::Suffix,
                "+Level of Melee Skills",
                "+# to Level of all Melee Skills",
                &["to level of all melee skills"],
                &[],
                &["gem", "attack"],
                ESS_ATTACK,
                94,
                vec![
                    t(1, "of the Warlord", 81, 250, "+2"),
                    t(2, "of the Duelist", 50, 600, "+1"),
                ],
            ));
            common_res_suffixes(&mut out);
            common_attr_suffixes(&mut out);
            add_armour_filler_suffixes(&mut out);
        }
        ItemPoolClass::Helmet => {
            add_life_prefix(&mut out, false, false);
            add_mana_prefix(&mut out);
            add_defence_prefixes(&mut out, def, false);
            out.push(mg(
                "rarity_prefix",
                ModSide::Prefix,
                "Item Rarity",
                "#% increased Rarity of Items found",
                &["increased rarity of items found"],
                &[],
                &["rarity"],
                None,
                82,
                vec![
                    t(1, "Dragon's", 80, 400, "24-28%"),
                    t(2, "Pirate's", 60, 700, "18-23%"),
                    t(3, "Magpie's", 35, 1000, "11-17%"),
                ],
            ));
            out.push(mg(
                "plus_minion_skills",
                ModSide::Suffix,
                "+Level of Minion Skills",
                "+# to Level of all Minion Skills",
                &["to level of all minion skills"],
                &[],
                &["gem", "minion"],
                None,
                93,
                vec![
                    t(1, "of the Necromancer", 80, 300, "+2"),
                    t(2, "of the Summoner", 48, 700, "+1"),
                ],
            ));
            out.push(mg(
                "crit_chance_helm",
                ModSide::Suffix,
                "Critical Hit Chance",
                "#% increased Critical Hit Chance",
                &["increased critical hit chance"],
                &[],
                &["critical"],
                ESS_CRIT,
                86,
                vec![
                    t(1, "of Precision", 80, 450, "25-32%"),
                    t(2, "of Accuracy", 60, 800, "18-24%"),
                    t(3, "of Focus", 35, 1000, "11-17%"),
                ],
            ));
            common_res_suffixes(&mut out);
            common_attr_suffixes(&mut out);
            add_armour_filler_suffixes(&mut out);
        }
        ItemPoolClass::Shield => {
            add_life_prefix(&mut out, false, false);
            add_defence_prefixes(&mut out, def, false);
            out.push(mg(
                "block_chance",
                ModSide::Prefix,
                "% Increased Block Chance",
                "#% increased Block chance",
                &["increased block chance"],
                &[],
                &["defence"],
                ESS_DEF,
                90,
                vec![
                    t(1, "Aegis's", 80, 400, "38-45%"),
                    t(2, "Bulwark's", 62, 700, "28-37%"),
                    t(3, "Warding", 38, 1000, "18-27%"),
                ],
            ));
            out.push(mg(
                "pdr",
                ModSide::Suffix,
                "Additional Physical Damage Reduction",
                "#% additional Physical Damage Reduction",
                &["additional physical damage reduction"],
                &[],
                &["physical", "defence"],
                ESS_PHYS,
                86,
                vec![
                    t(1, "of the Juggernaut", 81, 400, "7-8%"),
                    t(2, "of the Bastion", 64, 700, "5-6%"),
                    t(3, "of the Fortress", 40, 1000, "3-4%"),
                ],
            ));
            common_res_suffixes(&mut out);
            common_attr_suffixes(&mut out);
        }
        ItemPoolClass::Focus => {
            add_defence_prefixes(&mut out, DefenceProfile { has_armour: false, has_evasion: false, has_es: true }, false);
            out.push(mg(
                "spell_damage",
                ModSide::Prefix,
                "% Increased Spell Damage",
                "#% increased Spell Damage",
                &["increased spell damage"],
                &[],
                &["caster", "damage"],
                ESS_CASTER,
                94,
                vec![
                    t(1, "Runic", 81, 300, "65-79%"),
                    t(2, "Glyphic", 66, 600, "50-64%"),
                    t(3, "Incanter's", 46, 900, "34-49%"),
                ],
            ));
            out.push(mg(
                "plus_spell_skills",
                ModSide::Prefix,
                "+Level of all Spell Skills",
                "+# to Level of all Spell Skills",
                &["to level of all spell skills"],
                &[],
                &["gem", "caster"],
                ESS_CASTER,
                98,
                vec![
                    t(1, "Archmage's", 81, 200, "+2"),
                    t(2, "Magus's", 52, 550, "+1"),
                ],
            ));
            out.push(mg(
                "cast_speed",
                ModSide::Suffix,
                "Cast Speed",
                "#% increased Cast Speed",
                &["increased cast speed"],
                &[],
                &["speed", "caster"],
                ESS_SPEED,
                92,
                vec![
                    t(1, "of Finesse", 81, 450, "20-25%"),
                    t(2, "of Sortilege", 64, 750, "14-19%"),
                    t(3, "of Talent", 38, 1000, "8-13%"),
                ],
            ));
            common_res_suffixes(&mut out);
            common_attr_suffixes(&mut out);
        }
        ItemPoolClass::Bow
        | ItemPoolClass::Crossbow
        | ItemPoolClass::Trap
        | ItemPoolClass::MartialMelee => {
            return build_martial_weapon_pool(class);
        }
        ItemPoolClass::Wand | ItemPoolClass::Staff | ItemPoolClass::Sceptre => {
            return build_caster_weapon_pool(class);
        }
        ItemPoolClass::Ring => {
            add_life_prefix(&mut out, false, true);
            add_mana_prefix(&mut out);
            out.push(mg(
                "flat_es",
                ModSide::Prefix,
                "Maximum Energy Shield",
                "+# to maximum Energy Shield",
                &["to maximum energy shield"],
                &[],
                &["defence", "energy_shield"],
                ESS_DEF,
                84,
                vec![
                    t(1, "Resplendent", 80, 450, "45-55"),
                    t(2, "Incandescent", 64, 750, "34-44"),
                    t(3, "Blazing", 42, 1000, "22-33"),
                ],
            ));
            out.push(mg(
                "flat_ele_attacks",
                ModSide::Prefix,
                "Flat Elemental Damage to Attacks",
                "Adds # to # Fire/Cold/Lightning Damage to Attacks",
                &[
                    "adds # to # fire damage to attacks",
                    "adds # to # cold damage to attacks",
                    "adds # to # lightning damage to attacks",
                ],
                &[],
                &["elemental", "damage", "attack"],
                ESS_LIGHT,
                88,
                vec![
                    t(1, "Vapourising", 80, 400, "High Flat Ele to Attacks"),
                    t(2, "Shocking", 62, 700, "Mid-High Flat Ele to Attacks"),
                    t(3, "Crackling", 38, 1000, "Mid Flat Ele to Attacks"),
                ],
            ));
            out.push(mg(
                "flat_phys_attacks",
                ModSide::Prefix,
                "Flat Physical Damage to Attacks",
                "Adds # to # Physical Damage to Attacks",
                &["adds # to # physical damage to attacks"],
                &[],
                &["physical", "damage", "attack"],
                ESS_PHYS,
                88,
                vec![
                    t(1, "Flaring", 80, 400, "14-19 to 26-34"),
                    t(2, "Tempered", 62, 700, "10-13 to 18-25"),
                    t(3, "Razor-sharp", 40, 1000, "6-9 to 12-17"),
                ],
            ));
            out.push(mg(
                "rarity_prefix",
                ModSide::Prefix,
                "Item Rarity",
                "#% increased Rarity of Items found",
                &["increased rarity of items found"],
                &[],
                &["rarity"],
                None,
                86,
                vec![
                    t(1, "Dragon's", 80, 400, "22-26%"),
                    t(2, "Pirate's", 60, 700, "16-21%"),
                    t(3, "Magpie's", 35, 1000, "10-15%"),
                ],
            ));
            out.push(mg(
                "all_res",
                ModSide::Suffix,
                "All Elemental Resistances",
                "+#% to all Elemental Resistances",
                &["to all elemental resistances"],
                &[],
                &["elemental", "resistance"],
                None,
                92,
                vec![
                    t(1, "of the Rainbow", 81, 350, "15-16%"),
                    t(2, "of Variegation", 64, 650, "12-14%"),
                    t(3, "of the Prism", 40, 900, "8-11%"),
                ],
            ));
            out.push(mg(
                "all_attr",
                ModSide::Suffix,
                "All Attributes",
                "+# to all Attributes",
                &["to all attributes"],
                &[],
                &["attribute"],
                ESS_ATTR,
                90,
                vec![
                    t(1, "of the Heavens", 81, 350, "14-16"),
                    t(2, "of the Sky", 64, 650, "10-13"),
                    t(3, "of the Clouds", 40, 900, "6-9"),
                ],
            ));
            out.push(mg(
                "cast_speed",
                ModSide::Suffix,
                "Cast Speed",
                "#% increased Cast Speed",
                &["increased cast speed"],
                &[],
                &["speed", "caster"],
                ESS_SPEED,
                84,
                vec![
                    t(1, "of Finesse", 80, 450, "11-14%"),
                    t(2, "of Talent", 54, 800, "7-10%"),
                ],
            ));
            common_res_suffixes(&mut out);
            common_attr_suffixes(&mut out);
            out.push(mg_desecrated(
                "desecrated_ring_ele_pen",
                ModSide::Prefix,
                "Desecrated: Elemental & Chaos Damage",
                "#% increased Elemental Damage / Gain #% as Extra Chaos",
                &["as extra chaos"],
                &["desecrated", "damage", "chaos"],
                94,
                vec![
                    t(1, "Abyssal", 80, 350, "24-30% Ele / 5-7% Chaos"),
                    t(2, "Amanamu's", 62, 700, "16-23% Ele / 3-4% Chaos"),
                ],
            ));
            out.push(mg_desecrated(
                "desecrated_ring_chaos_res_attr",
                ModSide::Suffix,
                "Desecrated: Chaos Res & All Attributes",
                "+#% to Chaos Resistance / +# to all Attributes",
                &["to chaos resistance"],
                &["desecrated", "chaos", "attribute", "resistance"],
                95,
                vec![
                    t(1, "of the Abyss", 80, 350, "+18-22% Chaos / +10-14 All"),
                    t(2, "of Ulaman", 62, 700, "+12-17% Chaos / +6-9 All"),
                ],
            ));
        }
        ItemPoolClass::Amulet => {
            add_life_prefix(&mut out, false, true);
            add_mana_prefix(&mut out);
            out.push(mg(
                "spirit_flat",
                ModSide::Prefix,
                "Flat Spirit",
                "+# to Spirit",
                &["to spirit"],
                &["increased"],
                &["spirit"],
                None,
                96,
                vec![
                    t(1, "Soulful", 80, 300, "46-50"),
                    t(2, "Spiritual", 64, 600, "36-45"),
                    t(3, "Ethereal", 44, 900, "25-35"),
                ],
            ));
            out.push(mg(
                "inc_max_es",
                ModSide::Prefix,
                "% Maximum Energy Shield",
                "#% increased maximum Energy Shield",
                &["increased maximum energy shield"],
                &[],
                &["defence", "energy_shield"],
                ESS_DEF,
                92,
                vec![
                    t(1, "Unfaltering", 81, 350, "40-48%"),
                    t(2, "Unassailable", 64, 650, "30-39%"),
                    t(3, "Dauntless", 42, 950, "20-29%"),
                ],
            ));
            out.push(mg(
                "spell_damage",
                ModSide::Prefix,
                "% Increased Spell Damage",
                "#% increased Spell Damage",
                &["increased spell damage"],
                &[],
                &["caster", "damage"],
                ESS_CASTER,
                86,
                vec![
                    t(1, "Runic", 80, 400, "32-38%"),
                    t(2, "Glyphic", 60, 750, "22-31%"),
                ],
            ));
            out.push(mg(
                "plus_all_skills_amulet",
                ModSide::Suffix,
                "+Level of Skill Gems",
                "+# to Level of all Projectile / Melee / Spell / Minion Skills",
                &[
                    "to level of all projectile skills",
                    "to level of all melee skills",
                    "to level of all spell skills",
                    "to level of all minion skills",
                ],
                &[],
                &["gem"],
                None,
                99,
                vec![
                    t(1, "of the Paragon", 81, 150, "+3"),
                    t(2, "of the Master", 64, 350, "+2"),
                    t(3, "of the Adept", 38, 650, "+1"),
                ],
            ));
            out.push(mg(
                "crit_chance_global",
                ModSide::Suffix,
                "Critical Hit Chance",
                "#% increased Critical Hit Chance",
                &["increased critical hit chance"],
                &[],
                &["critical"],
                ESS_CRIT,
                86,
                vec![
                    t(1, "of Destruction", 80, 450, "32-38%"),
                    t(2, "of Fury", 60, 800, "22-31%"),
                ],
            ));
            out.push(mg(
                "crit_dmg_global",
                ModSide::Suffix,
                "Critical Damage Bonus",
                "+#% to Critical Damage Bonus",
                &["critical damage bonus"],
                &[],
                &["critical"],
                ESS_CRIT,
                88,
                vec![
                    t(1, "of Ferocity", 80, 450, "+32-38%"),
                    t(2, "of Rage", 60, 800, "+22-31%"),
                ],
            ));
            out.push(mg(
                "all_attr",
                ModSide::Suffix,
                "All Attributes",
                "+# to all Attributes",
                &["to all attributes"],
                &[],
                &["attribute"],
                ESS_ATTR,
                90,
                vec![
                    t(1, "of the Heavens", 81, 350, "14-16"),
                    t(2, "of the Sky", 64, 650, "10-13"),
                ],
            ));
            common_res_suffixes(&mut out);
            common_attr_suffixes(&mut out);
            out.push(mg_desecrated(
                "desecrated_amulet_spirit_es",
                ModSide::Prefix,
                "Desecrated: Spirit & % Maximum ES",
                "+# to Spirit / #% increased maximum Energy Shield",
                &["to spirit"],
                &["desecrated", "spirit", "energy_shield"],
                97,
                vec![
                    t(1, "Abyssal", 81, 300, "+30-40 Spirit / 22-28% ES"),
                    t(2, "Kurgal's", 64, 600, "+20-29 Spirit / 14-21% ES"),
                ],
            ));
            out.push(mg_desecrated(
                "desecrated_amulet_all_skills",
                ModSide::Suffix,
                "Desecrated: +Level of all Skills",
                "+# to Level of all Skills",
                &["to level of all skills"],
                &["desecrated", "gem"],
                99,
                vec![
                    t(1, "of the Abyss", 82, 150, "+2"),
                    t(2, "of Amanamu", 64, 400, "+1"),
                ],
            ));
        }
        ItemPoolClass::Belt => {
            add_life_prefix(&mut out, false, true);
            add_mana_prefix(&mut out);
            out.push(mg(
                "flat_armour",
                ModSide::Prefix,
                "Flat Armour",
                "+# to Armour",
                &["to armour"],
                &[],
                &["defence", "armour"],
                ESS_DEF,
                68,
                vec![
                    t(1, "Carapaced", 78, 500, "140-180"),
                    t(2, "Plated", 54, 800, "90-139"),
                ],
            ));
            out.push(mg(
                "charm_slots",
                ModSide::Suffix,
                "Additional Charm Slots",
                "Has # Charm Slots",
                &["charm slot"],
                &[],
                &["utility"],
                None,
                96,
                vec![
                    t(1, "of the Collector", 82, 120, "+2 Charm Slots (3 total)"),
                    t(2, "of the Keeper", 62, 400, "+1 Charm Slot (2 total)"),
                ],
            ));
            common_res_suffixes(&mut out);
            common_attr_suffixes(&mut out);
            add_armour_filler_suffixes(&mut out);
        }
        ItemPoolClass::Quiver => {
            out.push(mg(
                "bow_damage",
                ModSide::Prefix,
                "% Increased Damage with Bow Skills",
                "#% increased Damage with Bow Skills",
                &["damage with bow skills"],
                &[],
                &["damage", "attack"],
                ESS_ATTACK,
                94,
                vec![
                    t(1, "Fletcher's", 81, 400, "38-45%"),
                    t(2, "Archer's", 64, 700, "28-37%"),
                    t(3, "Hunter's", 40, 1000, "18-27%"),
                ],
            ));
            out.push(mg(
                "flat_phys_attacks",
                ModSide::Prefix,
                "Flat Physical Damage to Attacks",
                "Adds # to # Physical Damage to Attacks",
                &["adds # to # physical damage to attacks"],
                &[],
                &["physical", "damage", "attack"],
                ESS_PHYS,
                92,
                vec![
                    t(1, "Flaring", 80, 400, "14-19 to 25-32"),
                    t(2, "Tempered", 62, 700, "10-13 to 18-24"),
                ],
            ));
            out.push(mg(
                "flat_ele_attacks",
                ModSide::Prefix,
                "Flat Elemental Damage to Attacks",
                "Adds # to # Fire/Cold/Lightning Damage to Attacks",
                &[
                    "adds # to # fire damage to attacks",
                    "adds # to # cold damage to attacks",
                    "adds # to # lightning damage to attacks",
                ],
                &[],
                &["elemental", "damage", "attack"],
                ESS_LIGHT,
                88,
                vec![
                    t(1, "Vapourising", 80, 450, "High Flat Ele"),
                    t(2, "Shocking", 60, 750, "Mid Flat Ele"),
                ],
            ));
            out.push(mg(
                "proj_speed",
                ModSide::Prefix,
                "Projectile Speed",
                "#% increased Projectile Speed",
                &["projectile speed"],
                &[],
                &["speed", "attack"],
                ESS_SPEED,
                86,
                vec![
                    t(1, "Aerodynamic", 78, 500, "34-42%"),
                    t(2, "Streamlined", 54, 850, "24-33%"),
                ],
            ));
            out.push(mg(
                "plus_proj_skills",
                ModSide::Suffix,
                "+Level of Projectile Skills",
                "+# to Level of all Projectile Skills",
                &["to level of all projectile skills"],
                &[],
                &["gem", "attack"],
                ESS_ATTACK,
                98,
                vec![
                    t(1, "of the Sharpshooter", 81, 200, "+2"),
                    t(2, "of the Marksman", 54, 500, "+1"),
                ],
            ));
            out.push(mg(
                "attack_speed",
                ModSide::Suffix,
                "Attack Speed",
                "#% increased Attack Speed",
                &["increased attack speed"],
                &[],
                &["speed", "attack"],
                ESS_SPEED,
                94,
                vec![
                    t(1, "of Celebration", 80, 450, "13-16%"),
                    t(2, "of Fame", 58, 800, "9-12%"),
                ],
            ));
            out.push(mg(
                "crit_chance_global",
                ModSide::Suffix,
                "Critical Hit Chance",
                "#% increased Critical Hit Chance",
                &["increased critical hit chance"],
                &[],
                &["critical"],
                ESS_CRIT,
                90,
                vec![
                    t(1, "of Incision", 80, 450, "32-38%"),
                    t(2, "of Piercing", 56, 800, "20-31%"),
                ],
            ));
            out.push(mg(
                "crit_dmg_global",
                ModSide::Suffix,
                "Critical Damage Bonus",
                "+#% to Critical Damage Bonus",
                &["critical damage bonus"],
                &[],
                &["critical"],
                ESS_CRIT,
                90,
                vec![
                    t(1, "of Destruction", 80, 450, "+32-38%"),
                    t(2, "of Fury", 56, 800, "+20-31%"),
                ],
            ));
            common_attr_suffixes(&mut out);
        }
        ItemPoolClass::Jewel => {
            out.push(mg(
                "jewel_max_es",
                ModSide::Prefix,
                "% Maximum Energy Shield",
                "#% increased maximum Energy Shield",
                &["increased maximum energy shield"],
                &[],
                &["defence", "energy_shield"],
                None,
                95,
                vec![t(1, "Resplendent", 1, 500, "15-20%")],
            ));
            out.push(mg(
                "jewel_damage",
                ModSide::Prefix,
                "% Increased Damage (Spell / Attack / Ele)",
                "#% increased Spell / Attack / Elemental Damage",
                &["increased spell damage", "increased attack damage", "increased elemental damage"],
                &[],
                &["damage"],
                None,
                92,
                vec![t(1, "Potent", 1, 700, "12-16%")],
            ));
            out.push(mg(
                "jewel_crit_chance",
                ModSide::Suffix,
                "Critical Hit Chance",
                "#% increased Critical Hit Chance",
                &["critical hit chance"],
                &[],
                &["critical"],
                None,
                90,
                vec![t(1, "of Precision", 1, 600, "12-16%")],
            ));
            out.push(mg(
                "jewel_crit_dmg",
                ModSide::Suffix,
                "Critical Damage Bonus",
                "+#% to Critical Damage Bonus",
                &["critical damage bonus"],
                &[],
                &["critical"],
                None,
                92,
                vec![t(1, "of Destruction", 1, 600, "+12-16%")],
            ));
            out.push(mg(
                "jewel_speed",
                ModSide::Suffix,
                "Attack / Cast Speed",
                "#% increased Attack / Cast Speed",
                &["increased attack speed", "increased cast speed"],
                &[],
                &["speed"],
                None,
                90,
                vec![t(1, "of Celerity", 1, 600, "4-6%")],
            ));
        }
        ItemPoolClass::Unknown => {
            // Do NOT fall back to armour/jewellery Life, Mana, Resistance, or Attribute mods
            // for unmapped item classes (e.g. Traps), because those stats cannot roll on them.
        }
    }

    out
}

/// Attempts to match an existing parsed modifier on the item to a mod group in the pool.
pub fn match_modifier_to_group<'a>(
    m: &ParsedModifier,
    pool: &'a [ModGroupDef],
) -> Option<&'a ModGroupDef> {
    let norm = m.normalized_text.to_ascii_lowercase();
    for group in pool {
        // Respect side when advanced mod info is present
        match (m.kind.clone(), group.side) {
            (crate::parser::ModifierKind::Prefix, ModSide::Suffix) => continue,
            (crate::parser::ModifierKind::Suffix, ModSide::Prefix) => continue,
            _ => {}
        }
        if group
            .exclude_needles
            .iter()
            .any(|ex| norm.contains(ex.as_str()))
        {
            continue;
        }
        if group
            .match_needles
            .iter()
            .any(|needle| norm.contains(needle.as_str()))
        {
            return Some(group);
        }
    }
    None
}

/// Estimates the required item level of an existing modifier on the item (used for Omen of Whittling).
pub fn estimate_existing_mod_ilvl(
    m: &ParsedModifier,
    group: Option<&ModGroupDef>,
    item_ilvl: u32,
) -> Option<u32> {
    if let Some(g) = group {
        if let Some(tier) = m.tier {
            if let Some(found) = g.tiers.iter().find(|t| t.tier == tier) {
                return Some(found.min_ilvl);
            }
            // If tier is lower than our listed table, extrapolate a low ilvl
            if let Some(last) = g.tiers.last() {
                return Some(last.min_ilvl.saturating_sub((tier.saturating_sub(last.tier)) * 8).max(1));
            }
        }
        // Fallback by mid-tier
        if !g.tiers.is_empty() {
            return Some(g.tiers[g.tiers.len() / 2].min_ilvl.min(item_ilvl));
        }
    }
    // Generic fallback by tier number when mod isn't in curated pool
    m.tier.map(|tier| match tier {
        1 => item_ilvl.min(82),
        2 => item_ilvl.min(72),
        3 => item_ilvl.min(60),
        4 => item_ilvl.min(46),
        5 => item_ilvl.min(34),
        6 => item_ilvl.min(22),
        7 => item_ilvl.min(12),
        _ => 1,
    })
}
