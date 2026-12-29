use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

use serde::{Deserialize, Serialize};

use crate::core::config::AppConfig;
use crate::parser::{ModifierKind, ParsedItem, ParsedModifier};

use super::models::{CraftingModTier, ModSide};

pub const MOD_POOL_SCHEMA_VERSION: u32 = 1;
const EMBEDDED_MOD_POOL_JSON: &str = include_str!("../../data/mod_pool_v1.json");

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModGroupDef {
    pub id: String,
    pub side: ModSide,
    pub label: String,
    pub stat_template: String,
    pub match_needles: Vec<String>,
    #[serde(default)]
    pub exclude_needles: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub essence_name: Option<String>,
    #[serde(default)]
    pub greater_essence_name: Option<String>,
    pub tiers: Vec<CraftingModTier>,
    pub base_desirability: u8,
    #[serde(default)]
    pub is_desecrated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModPoolDataset {
    pub schema_version: u32,
    pub patch_label: String,
    pub pools: HashMap<String, Vec<ModGroupDef>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModPoolStatus {
    pub schema_version: u32,
    pub patch_label: String,
    pub source: String,
    pub override_path: String,
    pub total_groups: usize,
}

struct LoadedModPool {
    dataset: ModPoolDataset,
    source: String,
    override_path: PathBuf,
}

impl LoadedModPool {
    fn status(&self) -> ModPoolStatus {
        let total_groups = self.dataset.pools.values().map(|v| v.len()).sum();
        ModPoolStatus {
            schema_version: self.dataset.schema_version,
            patch_label: self.dataset.patch_label.clone(),
            source: self.source.clone(),
            override_path: self.override_path.to_string_lossy().to_string(),
            total_groups,
        }
    }
}

static MOD_POOL_STORE: OnceLock<RwLock<LoadedModPool>> = OnceLock::new();

fn override_file_path() -> PathBuf {
    AppConfig::cache_dir().join("mod_pool_override.json")
}

fn load_dataset_from_disk_or_embedded() -> LoadedModPool {
    let override_path = override_file_path();

    if override_path.exists() {
        if let Ok(raw) = std::fs::read_to_string(&override_path) {
            if let Ok(ds) = serde_json::from_str::<ModPoolDataset>(&raw) {
                if ds.schema_version == MOD_POOL_SCHEMA_VERSION && !ds.pools.is_empty() {
                    return LoadedModPool {
                        dataset: ds,
                        source: "local_override".to_string(),
                        override_path,
                    };
                }
            }
        }
    }

    let dataset: ModPoolDataset = serde_json::from_str(EMBEDDED_MOD_POOL_JSON)
        .expect("embedded src-tauri/data/mod_pool_v1.json must be valid ModPoolDataset JSON");

    LoadedModPool {
        dataset,
        source: "embedded".to_string(),
        override_path,
    }
}

fn store() -> &'static RwLock<LoadedModPool> {
    MOD_POOL_STORE.get_or_init(|| RwLock::new(load_dataset_from_disk_or_embedded()))
}

/// Reloads the mod pool dataset from `AppConfig::cache_dir()/mod_pool_override.json`
/// (if present and valid with `schema_version == 1`), otherwise falls back to the
/// embedded `mod_pool_v1.json`.
pub fn reload_mod_pool() -> ModPoolStatus {
    let loaded = load_dataset_from_disk_or_embedded();
    let status = loaded.status();
    if let Ok(mut guard) = store().write() {
        *guard = loaded;
    }
    status
}

/// Returns metadata describing the currently active mod pool dataset.
pub fn get_mod_pool_status() -> ModPoolStatus {
    match store().read() {
        Ok(guard) => guard.status(),
        Err(_) => load_dataset_from_disk_or_embedded().status(),
    }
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

pub fn item_pool_key(class: ItemPoolClass) -> Option<&'static str> {
    match class {
        ItemPoolClass::BodyArmour => Some("body_armour"),
        ItemPoolClass::Helmet => Some("helmet"),
        ItemPoolClass::Gloves => Some("gloves"),
        ItemPoolClass::Boots => Some("boots"),
        ItemPoolClass::Shield => Some("shield"),
        ItemPoolClass::Focus => Some("focus"),
        ItemPoolClass::Bow => Some("bow"),
        ItemPoolClass::Crossbow => Some("crossbow"),
        ItemPoolClass::Trap => Some("trap"),
        ItemPoolClass::MartialMelee => Some("martial_melee"),
        ItemPoolClass::Wand => Some("wand"),
        ItemPoolClass::Staff => Some("staff"),
        ItemPoolClass::Sceptre => Some("sceptre"),
        ItemPoolClass::Ring => Some("ring"),
        ItemPoolClass::Amulet => Some("amulet"),
        ItemPoolClass::Belt => Some("belt"),
        ItemPoolClass::Quiver => Some("quiver"),
        ItemPoolClass::Jewel => Some("jewel"),
        ItemPoolClass::Unknown => None,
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

fn passes_defence_filter(group: &ModGroupDef, def: DefenceProfile) -> bool {
    match group.id.as_str() {
        "flat_es" | "inc_es" | "hybrid_es_life" => def.has_es,
        "flat_evasion" | "inc_evasion" => def.has_evasion,
        "flat_armour" | "inc_armour" => def.has_armour,
        _ => true,
    }
}

pub fn build_mod_pool_for_item(item: &ParsedItem) -> Vec<ModGroupDef> {
    let class = classify_item_pool(item);
    let Some(key) = item_pool_key(class) else {
        // Do NOT fall back to armour/jewellery Life, Mana, Resistance, or Attribute mods
        // for unmapped item classes, because those stats cannot roll on them.
        return Vec::new();
    };

    let raw_pool = match store().read() {
        Ok(guard) => guard.dataset.pools.get(key).cloned().unwrap_or_default(),
        Err(_) => {
            let fallback = load_dataset_from_disk_or_embedded();
            fallback.dataset.pools.get(key).cloned().unwrap_or_default()
        }
    };

    let needs_defence_filter = matches!(
        class,
        ItemPoolClass::BodyArmour
            | ItemPoolClass::Helmet
            | ItemPoolClass::Gloves
            | ItemPoolClass::Boots
            | ItemPoolClass::Shield
    );

    if needs_defence_filter {
        let def = DefenceProfile::from_item(item);
        raw_pool
            .into_iter()
            .filter(|g| passes_defence_filter(g, def))
            .collect()
    } else {
        raw_pool
    }
}

/// Attempts to match an existing parsed modifier on the item to a mod group in the pool.
pub fn match_modifier_to_group<'a>(
    m: &ParsedModifier,
    pool: &'a [ModGroupDef],
) -> Option<&'a ModGroupDef> {
    let norm = m.normalized_text.to_ascii_lowercase();
    let is_des = m.kind == ModifierKind::Desecrated;

    // Helper closure for matching within a filtered pass
    let try_match = |require_desecrated: bool| -> Option<&'a ModGroupDef> {
        for group in pool {
            if group.is_desecrated != require_desecrated {
                continue;
            }
            // Respect side when advanced mod info is present
            match (m.kind.clone(), group.side) {
                (ModifierKind::Prefix, ModSide::Suffix) => continue,
                (ModifierKind::Suffix, ModSide::Prefix) => continue,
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
    };

    if is_des {
        try_match(true).or_else(|| try_match(false))
    } else {
        try_match(false)
    }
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
                return Some(
                    last.min_ilvl
                        .saturating_sub((tier.saturating_sub(last.tier)) * 8)
                        .max(1),
                );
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_poe2_item;

    #[test]
    fn embedded_mod_pool_dataset_parses_with_all_item_classes() {
        let dataset: ModPoolDataset =
            serde_json::from_str(EMBEDDED_MOD_POOL_JSON).expect("valid embedded mod pool JSON");
        assert_eq!(dataset.schema_version, MOD_POOL_SCHEMA_VERSION);
        assert_eq!(dataset.patch_label, "0.2.0-baseline");

        let all_classes = [
            ItemPoolClass::BodyArmour,
            ItemPoolClass::Helmet,
            ItemPoolClass::Gloves,
            ItemPoolClass::Boots,
            ItemPoolClass::Shield,
            ItemPoolClass::Focus,
            ItemPoolClass::Bow,
            ItemPoolClass::Crossbow,
            ItemPoolClass::Trap,
            ItemPoolClass::MartialMelee,
            ItemPoolClass::Wand,
            ItemPoolClass::Staff,
            ItemPoolClass::Sceptre,
            ItemPoolClass::Ring,
            ItemPoolClass::Amulet,
            ItemPoolClass::Belt,
            ItemPoolClass::Quiver,
            ItemPoolClass::Jewel,
        ];

        for class in all_classes {
            let key = item_pool_key(class).expect("mapped class must have pool key");
            let groups = dataset
                .pools
                .get(key)
                .unwrap_or_else(|| panic!("missing pool key '{key}' in mod_pool_v1.json"));
            assert!(
                !groups.is_empty(),
                "pool '{key}' must contain at least one modifier group"
            );
            for g in groups {
                assert!(!g.id.is_empty(), "empty group id in '{key}'");
                assert!(!g.tiers.is_empty(), "empty tiers for '{}' in '{key}'", g.id);
                assert!(
                    !g.match_needles.is_empty(),
                    "empty match_needles for '{}' in '{key}'",
                    g.id
                );
            }
        }

        let status = get_mod_pool_status();
        assert_eq!(status.schema_version, MOD_POOL_SCHEMA_VERSION);
        assert!(status.total_groups > 0);
    }

    #[test]
    fn defence_profile_filters_body_armour_pool_accurately() {
        let es_raw = r#"Item Class: Body Armours
Rarity: Rare
Astral Shroud
Expert Robe
--------
Energy Shield: 340
--------
Item Level: 82
--------
{ Prefix Modifier "Resplendent" (Tier: 1) }
+112 to maximum Energy Shield"#;
        let es_chest = parse_poe2_item(es_raw).expect("valid ES chest");
        let pool = build_mod_pool_for_item(&es_chest);
        assert!(pool.iter().any(|g| g.id == "flat_es"));
        assert!(pool.iter().any(|g| g.id == "inc_es"));
        assert!(!pool.iter().any(|g| g.id == "flat_armour"));
        assert!(!pool.iter().any(|g| g.id == "flat_evasion"));
    }
}
