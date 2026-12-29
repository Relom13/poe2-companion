use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ItemRarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Gem,
    Quest,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ModifierKind {
    Prefix,
    Suffix,
    Implicit,
    Enchant,
    Rune,
    Explicit,
    Crafted,
    Fractured,
    Desecrated,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DamageRange {
    pub min: f64,
    pub max: f64,
}

impl DamageRange {
    pub fn average(&self) -> f64 {
        (self.min + self.max) / 2.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStats {
    pub physical_damage: Option<DamageRange>,
    pub fire_damage: Option<DamageRange>,
    pub cold_damage: Option<DamageRange>,
    pub lightning_damage: Option<DamageRange>,
    #[serde(default)]
    pub extra_elemental_damage: Option<DamageRange>,
    pub chaos_damage: Option<DamageRange>,
    pub critical_hit_chance: Option<f64>,
    pub attacks_per_second: Option<f64>,
    pub physical_dps: Option<f64>,
    pub elemental_dps: Option<f64>,
    pub chaos_dps: Option<f64>,
    pub total_dps: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DefenceStats {
    pub armour: Option<u32>,
    pub evasion: Option<u32>,
    pub energy_shield: Option<u32>,
    pub ward: Option<u32>,
    pub block_chance: Option<u32>,
    pub spirit: Option<u32>,
    #[serde(default)]
    pub charm_slots: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ItemRequirements {
    pub level: Option<u32>,
    pub str: Option<u32>,
    pub dex: Option<u32>,
    pub int: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ItemFlags {
    pub corrupted: bool,
    pub unidentified: bool,
    pub mirrored: bool,
    pub fractured: bool,
    pub sanitised: bool,
    #[serde(default)]
    pub sanctified: bool,
    #[serde(default)]
    pub split: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedModifier {
    pub id: String,
    pub kind: ModifierKind,
    pub text: String,
    pub normalized_text: String,
    pub values: Vec<f64>,
    pub primary_value: Option<f64>,
    pub roll_min: Option<f64>,
    pub roll_max: Option<f64>,
    pub roll_percentile: Option<f64>,
    pub is_over_rolled: bool,
    pub is_unscalable: bool,
    pub tier: Option<u32>,
    pub mod_name: Option<String>,
    pub tags: Vec<String>,
    pub is_fractured: bool,
    pub trade_stat_id: Option<String>,
    pub trade_stat_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedItem {
    pub id: String,
    pub parsed_at: String,
    pub raw_text: String,
    pub item_class: String,
    pub rarity: ItemRarity,
    pub name: String,
    pub base_type: String,
    pub item_level: Option<u32>,
    pub quality: Option<i32>,
    pub waystone_tier: Option<u32>,
    pub stack_size: Option<String>,
    pub sockets_count: usize,
    pub weapon: WeaponStats,
    pub defences: DefenceStats,
    pub requirements: ItemRequirements,
    pub flags: ItemFlags,
    pub modifiers: Vec<ParsedModifier>,
    pub prefix_count: Option<u8>,
    pub suffix_count: Option<u8>,
    pub max_prefixes: Option<u8>,
    pub max_suffixes: Option<u8>,
    pub open_prefixes: Option<u8>,
    pub open_suffixes: Option<u8>,
    pub has_advanced_mod_info: bool,
    pub valuation: Option<crate::valuation::ItemValuationPlan>,
}
