use serde::{Deserialize, Serialize};

use crate::valuation::CraftPotentialReport;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ModSide {
    Prefix,
    Suffix,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftingModTier {
    pub tier: u32,
    pub name: String,
    pub min_ilvl: u32,
    pub weight: u32,
    pub roll_range: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ModAvailability {
    Available,
    AlreadyOnItem,
    BlockedByIlvl,
    SlotsFull,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftingModGroupView {
    pub id: String,
    pub side: ModSide,
    pub label: String,
    pub stat_template: String,
    pub tags: Vec<String>,
    pub tiers: Vec<CraftingModTier>,
    pub available_tiers_count: usize,
    pub best_available_tier: Option<u32>,
    pub min_ilvl_required: u32,
    pub essence_name: Option<String>,
    pub greater_essence_name: Option<String>,
    pub availability: ModAvailability,
    pub blocked_reason: Option<String>,
    pub existing_mod_id: Option<String>,
    pub existing_mod_text: Option<String>,
    pub existing_tier: Option<u32>,
    pub existing_is_fractured: bool,
    pub any_tier_chance_pct: f64,
    pub top_tier_chance_pct: f64,
    pub desirability_score: u8,
    pub is_desecrated: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RecommendationKind {
    Add,
    Remove,
    Keep,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RecommendationPriority {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftingRecommendation {
    pub kind: RecommendationKind,
    pub priority: RecommendationPriority,
    pub side: Option<ModSide>,
    pub mod_group_id: Option<String>,
    pub existing_mod_id: Option<String>,
    pub mod_label: String,
    pub reason: String,
    pub best_route_summary: Option<String>,
    pub estimated_cost_label: Option<String>,
    pub estimated_chance_pct: Option<f64>,
    pub is_fractured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExistingModAssessment {
    pub mod_id: String,
    pub text: String,
    pub side: Option<ModSide>,
    pub tier: Option<u32>,
    pub matched_group_id: Option<String>,
    pub estimated_ilvl_req: Option<u32>,
    pub is_fractured: bool,
    pub is_desecrated: bool,
    pub is_lowest_ilvl_target: bool,
    pub verdict: String, // "keep" | "neutral" | "remove"
    pub verdict_reason: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum StarterUpgradeVerdict {
    AugmentFirst,
    RegalKeep,
    UpgradedRegalKeep,
    GreaterEssenceKeep,
    AlchemyWipe,
    RareExaltContinue,
    RareCleanThenSlam,
    RareChaosOrFreshBase,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarterModScore {
    pub mod_id: String,
    pub text: String,
    pub side: Option<ModSide>,
    pub tier: Option<u32>,
    pub quality_score: u8,
    pub role: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarterUpgradeOption {
    pub id: String,
    pub label: String,
    pub sim_action_id: Option<String>,
    pub sim_essence_name: Option<String>,
    pub recommended: bool,
    pub cost_exalted: f64,
    pub cost_label: String,
    pub good_outcome_chance_pct: f64,
    pub resulting_state: String,
    pub pros: String,
    pub risk_or_tradeoff: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarterUpgradeReport {
    pub item_stage: String,
    pub verdict: StarterUpgradeVerdict,
    pub badge: String,
    pub headline: String,
    pub rationale: String,
    pub retention_score: u8,
    pub alchemy_match_or_beat_pct: Option<f64>,
    pub slam_good_mod_pct: f64,
    pub four_mod_cost_comparison: Option<String>,
    pub evaluated_mods: Vec<StarterModScore>,
    pub options: Vec<StarterUpgradeOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftingAnalysis {
    pub can_craft: bool,
    pub craft_block_reason: Option<String>,
    pub detected_archetype: String,
    pub item_class_label: String,
    pub defence_profile: String,
    pub effective_ilvl: u32,
    pub open_prefixes: u8,
    pub open_suffixes: u8,
    pub max_prefixes: u8,
    pub max_suffixes: u8,
    pub economy_source: String,
    pub economy_updated_at: Option<String>,
    pub divine_to_exalted: f64,
    pub existing_mods: Vec<ExistingModAssessment>,
    pub recommendations: Vec<CraftingRecommendation>,
    pub mod_pool: Vec<CraftingModGroupView>,
    pub craft_potential: Option<CraftPotentialReport>,
    pub starter_upgrade: Option<StarterUpgradeReport>,
    pub ilvl_report: IlvlBreakpointReport,
    pub polish_report: EndgamePolishReport,
    pub build_focus: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalystSuggestion {
    pub name: String,
    pub scales_tag: String,
    pub matched_mods_count: usize,
    pub matched_mods: Vec<String>,
    pub cost_for_20_exalted: f64,
    pub cost_for_20_label: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SocketableSuggestion {
    pub name: String,
    pub effect: String,
    pub unit_cost_exalted: f64,
    pub unit_cost_label: String,
    pub best_for: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaalOutcome {
    pub label: String,
    pub chance_pct: f64,
    pub sentiment: String, // "positive" | "neutral" | "negative"
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaalRiskReport {
    pub ready_to_vaal: bool,
    pub recommendation: String,
    pub pre_vaal_checklist: Vec<String>,
    pub vaal_cost_exalted: f64,
    pub vaal_cost_label: String,
    pub omen_corruption_cost_exalted: f64,
    pub omen_corruption_cost_label: String,
    pub standard_outcomes: Vec<VaalOutcome>,
    pub omen_outcomes: Vec<VaalOutcome>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndgamePolishReport {
    pub catalysts: Vec<CatalystSuggestion>,
    pub socketables: Vec<SocketableSuggestion>,
    pub vaal_risk: VaalRiskReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissingIlvlBreakpoint {
    pub mod_group_id: String,
    pub mod_label: String,
    pub side: ModSide,
    pub tier_label: String,
    pub roll_range: String,
    pub required_ilvl: u32,
    pub missing_levels: u32,
    pub desirability_score: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IlvlBreakpointReport {
    pub current_ilvl: u32,
    pub recommended_endgame_ilvl: u32,
    pub verdict: String, // "endgame_ready" | "partial_t1" | "low_ilvl_warning"
    pub headline: String,
    pub detail: String,
    pub unlocked_t1_count: usize,
    pub total_t1_count: usize,
    pub missed_t1_mods: Vec<MissingIlvlBreakpoint>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PriceSource {
    LiveMarket,
    CurrencyRate,
    FallbackEstimate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftingMaterial {
    pub name: String,
    pub quantity: f64,
    pub unit_price_exalted: f64,
    pub total_price_exalted: f64,
    pub price_source: PriceSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftingStep {
    pub order: u8,
    pub action: String,
    pub materials: Vec<CraftingMaterial>,
    pub note: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum EaseRating {
    Deterministic,
    Easy,
    Moderate,
    Hard,
    VeryHard,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RiskLevel {
    Safe,
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftingRoute {
    pub id: String,
    pub name: String,
    pub strategy_tag: String,
    pub ease: EaseRating,
    pub risk_level: RiskLevel,
    pub risk_note: String,
    pub success_chance_pct: f64,
    pub expected_attempts: f64,
    pub cost_per_attempt_exalted: f64,
    pub cost_per_attempt_label: String,
    pub expected_cost_exalted: f64,
    pub expected_cost_label: String,
    pub repeatable: bool,
    pub retry_note: Option<String>,
    pub steps: Vec<CraftingStep>,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
    pub badges: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CraftRouteMode {
    Add,
    Remove,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftingRoutePlan {
    pub mode: CraftRouteMode,
    pub target_label: String,
    pub target_side: Option<ModSide>,
    pub target_group_id: Option<String>,
    pub min_tier_filter: Option<u32>,
    pub available_tiers_in_filter: usize,
    pub market_source: String,
    pub warnings: Vec<String>,
    pub routes: Vec<CraftingRoute>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftSimAction {
    /// Action ID:
    /// "transmute" | "augment" | "regal" | "greater_regal" | "perfect_regal"
    /// | "alchemy" | "exalt" | "greater_exalt" | "perfect_exalt"
    /// | "omen_sinistral_exalt" | "omen_dextral_exalt" | "omen_greater_exalt"
    /// | "chaos" | "greater_chaos" | "perfect_chaos"
    /// | "omen_whittling" | "omen_sinistral_erasure" | "omen_dextral_erasure"
    /// | "annul" | "omen_sinistral_annul" | "omen_dextral_annul" | "omen_light_annul"
    /// | "desecrate" | "omen_sinistral_desecrate" | "omen_dextral_desecrate"
    /// | "essence" | "greater_essence"
    pub action_id: String,
    /// Optional Essence / Greater Essence name when action_id is "essence" or "greater_essence"
    pub essence_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftSimStepOutcome {
    pub step_index: usize,
    pub action_label: String,
    pub materials: Vec<CraftingMaterial>,
    pub step_cost_exalted: f64,
    pub step_cost_label: String,
    pub added_mods: Vec<String>,
    pub removed_mods: Vec<String>,
    pub summary: String,
    pub succeeded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftSimResponse {
    pub updated_item: crate::parser::ParsedItem,
    pub outcome: CraftSimStepOutcome,
    pub total_cost_exalted: f64,
    pub total_cost_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonteCarloTarget {
    pub mod_group_id: String,
    /// Optional maximum tier accepted (e.g. Some(1) = T1 only, Some(2) = T1-T2, None = any tier)
    pub max_tier: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonteCarloRequest {
    pub targets: Vec<MonteCarloTarget>,
    /// "standard" | "greater_orbs" | "perfect_orbs" | "omen_assisted" | "essence_starter"
    pub strategy: String,
    pub trials: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CostBucket {
    pub label: String,
    pub count: usize,
    pub pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonteCarloResult {
    pub trials_run: usize,
    pub successes: usize,
    pub success_rate_pct: f64,
    pub strategy_label: String,
    pub target_summaries: Vec<String>,
    pub median_cost_exalted: f64,
    pub median_cost_label: String,
    pub mean_cost_exalted: f64,
    pub mean_cost_label: String,
    pub p25_cost_exalted: f64,
    pub p25_cost_label: String,
    pub p90_cost_exalted: f64,
    pub p90_cost_label: String,
    pub median_steps: f64,
    pub mean_steps: f64,
    pub distribution: Vec<CostBucket>,
    pub warnings: Vec<String>,
}
