mod filter_planner;
mod mod_scoring;
mod taxonomy;

use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
pub(crate) use mod_scoring::{
    auto_price_unit_weight, is_attribute_mod, is_boss_variant_unique,
    is_caster_increased_damage_mod, is_chaos_res_mod, is_damage_as_extra_mod,
    is_elemental_res_mod, is_exact_breakpoint_mod, is_flat_attack_damage_mod,
    is_variant_defining_mod, rare_mod_priority_score, score_tablet_mod, score_waystone_mod,
};
#[allow(unused_imports)]
pub(crate) use taxonomy::{
    is_accessory_class, is_armour_class, is_caster_weapon_class, is_jewel_class,
    is_martial_weapon_class,
};
pub use filter_planner::build_smart_filter_plan;
pub use mod_scoring::is_dead_or_filler_mod;
pub use taxonomy::{is_non_gear_endgame_class, map_item_class_to_trade_category};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ItemArchetype {
    NormalChanceBase,
    NormalCraftingBase,
    MagicCraftingBase,
    RareWeapon,
    RareCasterWeapon,
    RareArmour,
    RareAccessory,
    RareJewel,
    UniqueClean,
    UniqueCorrupted,
    UniqueVariant,
    EndgameWaystone,
    EndgameTablet,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModifierFilterPlan {
    pub mod_id: String,
    pub enabled: bool,
    pub recommended_min: Option<f64>,
    pub is_breakpoint: bool,
    #[serde(default)]
    pub priority: u8,
    pub reason: Option<String>,
    pub excluded_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightedResistanceStat {
    pub stat_id: String,
    pub weight: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoPriceWeightEntry {
    pub stat_id: String,
    pub weight: f64,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoPriceMandatoryFilter {
    pub stat_id: String,
    pub min: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoPricePlan {
    pub enabled: bool,
    pub target_score: f64,
    pub min_score: f64,
    pub mandatory_filters: Vec<AutoPriceMandatoryFilter>,
    pub weights: Vec<AutoPriceWeightEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartFilterPlan {
    pub category_filter: Option<String>,
    pub prefer_category_over_base: bool,
    pub rarity_filter: Option<String>,
    pub corrupted_filter: Option<bool>,
    pub use_exact_unique: bool,
    pub min_item_level: Option<u32>,
    pub min_quality: Option<u32>,
    pub min_rune_sockets: Option<u32>,
    pub min_total_dps: Option<f64>,
    pub min_physical_dps: Option<f64>,
    pub projected_20q_dps: Option<f64>,
    pub min_armour: Option<u32>,
    pub min_evasion: Option<u32>,
    pub min_energy_shield: Option<u32>,
    pub min_spirit: Option<u32>,
    pub use_pseudo_resistances: bool,
    pub pseudo_resistance_stat_id: Option<String>,
    pub pseudo_resistance_min: Option<f64>,
    #[serde(default)]
    pub use_pseudo_flat_attack_damage: bool,
    #[serde(default)]
    pub pseudo_flat_attack_damage_stat_id: Option<String>,
    #[serde(default)]
    pub pseudo_flat_attack_damage_min: Option<f64>,
    #[serde(default)]
    pub use_pseudo_attributes: bool,
    #[serde(default)]
    pub pseudo_attributes_stat_id: Option<String>,
    #[serde(default)]
    pub pseudo_attributes_min: Option<f64>,
    pub total_elemental_res: f64,
    pub total_chaos_res: f64,
    pub total_attributes: f64,
    #[serde(default)]
    pub total_flat_attack_damage: f64,
    #[serde(default)]
    pub total_damage_as_extra: f64,
    #[serde(default)]
    pub total_caster_increased_damage: f64,
    pub fallback_res_weights: Vec<WeightedResistanceStat>,
    pub modifier_plans: Vec<ModifierFilterPlan>,
    pub auto_price: AutoPricePlan,
}
