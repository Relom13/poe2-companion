use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BuildStatEntry {
    pub stat: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BuildSummary {
    pub class_name: String,
    pub ascend_class_name: String,
    pub level: u32,
    pub main_socket_group: Option<usize>,
    pub life: Option<f64>,
    pub energy_shield: Option<f64>,
    pub mana: Option<f64>,
    pub spirit: Option<f64>,
    pub total_dps: Option<f64>,
    pub fire_res: Option<f64>,
    pub cold_res: Option<f64>,
    pub lightning_res: Option<f64>,
    pub chaos_res: Option<f64>,
    pub armour: Option<f64>,
    pub evasion: Option<f64>,
    pub movement_speed: Option<f64>,
    pub raw_stats: Vec<BuildStatEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GemEntry {
    pub name: String,
    pub gem_id: String,
    pub level: u32,
    pub quality: u32,
    pub enabled: bool,
    pub is_support: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillGroup {
    pub index: usize,
    pub label: String,
    pub slot: Option<String>,
    pub enabled: bool,
    pub main_active_skill: Option<usize>,
    pub gems: Vec<GemEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillSet {
    pub id: String,
    pub title: String,
    pub groups: Vec<SkillGroup>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassiveStep {
    pub step: usize,
    pub node_id: String,
    pub label: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeSpec {
    pub index: usize,
    pub title: String,
    pub tree_version: String,
    pub class_id: Option<u32>,
    pub ascend_class_id: Option<u32>,
    pub node_ids: Vec<u32>,
    pub node_count: usize,
    pub added_since_previous: usize,
    pub removed_since_previous: usize,
    pub mastery_count: usize,
    pub socket_count: usize,
    pub url: Option<String>,
    #[serde(default)]
    pub passive_steps: Vec<PassiveStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildItemSlot {
    pub slot: String,
    pub item_id: String,
    pub name: String,
    pub base_type: String,
    pub rarity: String,
    pub key_mods: Vec<String>,
    pub raw_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildItemSet {
    pub id: String,
    pub title: String,
    pub slots: Vec<BuildItemSlot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pob2Build {
    pub summary: BuildSummary,
    pub skill_sets: Vec<SkillSet>,
    pub active_skill_set_id: Option<String>,
    pub tree_specs: Vec<TreeSpec>,
    pub active_tree_spec: usize,
    pub item_sets: Vec<BuildItemSet>,
    pub active_item_set_id: Option<String>,
    pub notes: String,
    #[serde(default)]
    pub source_format: String,
    #[serde(default)]
    pub source_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedBuildEntry {
    pub id: String,
    pub title: String,
    pub imported_at: String,
    pub build: Pob2Build,
    #[serde(default)]
    pub completed_milestones: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BuildLibraryState {
    pub active_build_id: Option<String>,
    pub builds: Vec<SavedBuildEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CampaignMilestone {
    pub id: String,
    pub act: u8,
    pub act_label: String,
    pub zone: String,
    pub objective: String,
    pub reward: String,
    pub reward_type: String,
    pub optional: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TradeWhisperEvent {
    pub id: String,
    pub received_at: String,
    pub buyer: String,
    pub item_name: String,
    pub price_amount: String,
    pub price_currency: String,
    pub league: String,
    pub stash_tab: String,
    pub left: u32,
    pub top: u32,
    pub is_quad_hint: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ZoneTrackerState {
    pub watching: bool,
    pub log_path: Option<String>,
    pub current_zone: Option<String>,
    pub current_act: Option<u8>,
    pub current_act_label: Option<String>,
    pub character_name: Option<String>,
    pub character_level: Option<u32>,
    pub matching_milestones: Vec<CampaignMilestone>,
    pub last_event_at: Option<String>,
    pub error: Option<String>,
    #[serde(default)]
    pub recent_whispers: Vec<TradeWhisperEvent>,
}
