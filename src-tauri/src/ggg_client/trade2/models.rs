use std::time::Instant;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ggg_client::rate_limiter::RateLimitSnapshot;
use crate::valuation::{LocalScoringProfile, PriceEstimate, StashValuationResponse};

pub(crate) const TRADE2_BASE: &str = "https://www.pathofexile.com/api/trade2";
pub(crate) const TRADE2_WEB_BASE: &str = "https://www.pathofexile.com/trade2/search/poe2";

#[derive(Debug, Error)]
pub enum TradeError {
    #[error("Rate limit active. Please wait {0}s before sending another request.")]
    RateLimited(u64),
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("GGG API returned HTTP {status}: {message}")]
    ApiError { status: u16, message: String },
    #[error("No league selected")]
    MissingLeague,
    #[error("IO/Cache error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeLeague {
    pub id: String,
    pub text: String,
    pub realm: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeStatFilterInput {
    pub stat_id: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeStatWeightedFilter {
    pub stat_id: String,
    pub weight: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeStatGroupInput {
    pub group_type: String, // "and" | "count" | "weight"
    pub min: Option<f64>,
    pub filters: Vec<TradeStatWeightedFilter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeSearchRequest {
    pub league: String,
    pub item_name: Option<String>,
    pub base_type: Option<String>,
    #[serde(default)]
    pub category_filter: Option<String>, // e.g. "armour.boots", "weapon.warstaff"
    pub use_exact_unique: bool,
    #[serde(default)]
    pub rarity_filter: Option<String>, // "normal" | "magic" | "rare" | "nonunique" | "unique"
    pub min_item_level: Option<u32>,
    #[serde(default)]
    pub min_quality: Option<u32>,
    #[serde(default)]
    pub min_rune_sockets: Option<u32>,
    #[serde(default)]
    pub min_spirit: Option<u32>,
    pub min_total_dps: Option<f64>,
    #[serde(default)]
    pub min_physical_dps: Option<f64>,
    #[serde(default)]
    pub min_elemental_dps: Option<f64>,
    pub min_armour: Option<u32>,
    pub min_evasion: Option<u32>,
    pub min_energy_shield: Option<u32>,
    pub corrupted: Option<bool>,
    #[serde(default)]
    pub identified: Option<bool>,
    #[serde(default)]
    pub exclude_seller_account: Option<String>,
    #[serde(default = "default_status_option")]
    pub status_option: String, // "securable" (Instant Buyout) | "online" | "any"
    #[serde(default)]
    pub min_price_divine: Option<f64>,
    #[serde(default)]
    pub sort_price_desc: bool,
    pub filters: Vec<TradeStatFilterInput>,
    #[serde(default)]
    pub extra_stat_groups: Vec<TradeStatGroupInput>,
    #[serde(default)]
    pub fetch_limit: Option<usize>,
    #[serde(default)]
    pub local_scoring: Option<LocalScoringProfile>,
}

fn default_status_option() -> String {
    "securable".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListingProperty {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListingMod {
    pub text: String,
    pub tier: Option<String>,
    pub name: Option<String>,
    pub range: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SocketedRune {
    pub socket_index: usize,
    pub name: String,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeListing {
    pub id: String,
    pub icon: Option<String>,
    pub price_amount: f64,
    pub price_currency: String,
    pub seller_account: String,
    pub indexed_at: String,
    pub item_name: String,
    pub base_type: String,
    pub item_level: Option<u32>,
    pub quality: Option<i32>,
    pub sockets_count: usize,
    pub socketed_runes: Vec<SocketedRune>,
    pub corrupted: bool,
    pub is_instant_buyout: bool,
    pub total_dps: Option<f64>,
    pub physical_dps: Option<f64>,
    pub elemental_dps: Option<f64>,
    pub armour: Option<u32>,
    pub evasion: Option<u32>,
    pub energy_shield: Option<u32>,
    pub spirit: Option<u32>,
    pub properties: Vec<ListingProperty>,
    pub implicit_mods: Vec<ListingMod>,
    pub enchant_mods: Vec<ListingMod>,
    pub rune_mods: Vec<ListingMod>,
    pub fractured_mods: Vec<ListingMod>,
    pub explicit_mods: Vec<ListingMod>,
    pub crafted_mods: Vec<ListingMod>,
    pub desecrated_mods: Vec<ListingMod>,
    #[serde(default)]
    pub exalted_equiv: Option<f64>,
    #[serde(default)]
    pub outlier_tag: Option<String>,
    #[serde(default)]
    pub similarity_score: Option<f64>,
    #[serde(default)]
    pub matched_traits: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeSearchResponse {
    pub query_id: String,
    pub trade_url: String,
    pub status_option: String,
    pub total: u64,
    pub cached: bool,
    pub listings: Vec<TradeListing>,
    pub price_estimate: Option<PriceEstimate>,
    pub rate_limit: RateLimitSnapshot,
    #[serde(default)]
    pub query_complexity_level: u8,
    #[serde(default)]
    pub simplification_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyPriceHint {
    pub unit_exalted: f64,
    pub unit_label: String,
    pub source: String,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataStatus {
    pub leagues_count: usize,
    pub stats_count: usize,
    pub leagues: Vec<TradeLeague>,
    pub cached_at: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct ApiDataWrapper<T> {
    pub(crate) result: Vec<T>,
}

#[derive(Deserialize)]
pub(crate) struct SearchApiResponse {
    pub(crate) id: String,
    pub(crate) total: u64,
    pub(crate) result: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct FetchApiResponse {
    pub(crate) result: Vec<serde_json::Value>,
}

pub(crate) struct CachedSearch {
    pub(crate) created_at: Instant,
    pub(crate) response: TradeSearchResponse,
}

pub(crate) struct CachedStashScan {
    pub(crate) created_at: Instant,
    pub(crate) response: StashValuationResponse,
}
